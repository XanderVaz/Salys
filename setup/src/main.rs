//! Salys's installer and uninstaller. One exe that draws its own interface with the built-in Fire theme. The lava
//! in the background follows the progress: it lights up while installing and goes out while removing.
#![windows_subsystem = "windows"]
#![allow(dead_code)]

#[path = "../../src/gfx.rs"]
mod gfx;
#[path = "../../src/lang.rs"]
mod lang;
mod work;

use gfx::*;
use lang::tr;
use std::cell::RefCell;
use std::cmp::Ordering::{Equal, Greater, Less};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const W: i32 = 460;
const H: i32 = 320;
const BLUE: u32 = 0x1a73e8;
const INK: u32 = 0x1f1f1f;
const GREY: u32 = 0x5f6368;
const LINE: u32 = 0xdadce0;

#[derive(Clone, Copy, PartialEq)]
enum Hit { Close, Lang(usize), Opt(usize), Go, Cancel, Open }

#[derive(Clone, Copy, PartialEq)]
enum Mode { Install, Update, Remove }

#[derive(PartialEq)]
enum Page { Ready, Working, Done, Failed(String) }

enum Note { Step(f32), End(Result<PathBuf, String>) }

struct Setup {
    hwnd: HWND,
    dpi: i32,
    mode: Mode,
    page: Page,
    target: Option<PathBuf>,
    lang: usize,
    opts: [bool; 2],
    /// The real progress, and the value being shown (which catches up smoothly).
    goal: f32,
    shown: f32,
    end: Option<Result<PathBuf, String>>,
    exe: Option<PathBuf>,
    /// The installed version, and how it compares to the one in this installer.
    old: Option<(String, std::cmp::Ordering)>,
    rx: Receiver<Note>,
    tx: std::sync::mpsc::Sender<Note>,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    head: Font,
    bold: Font,
    ui: Font,
    icon: Font,
}

thread_local!(static S: RefCell<Option<Setup>> = const { RefCell::new(None) });

impl Setup {
    fn s(&self, v: i32) -> i32 {
        v * self.dpi / 96
    }

    fn start(&mut self) {
        self.page = Page::Working;
        (self.goal, self.shown) = (0.0, 0.0);
        let (tx, mode, o, lang, target) = (self.tx.clone(), self.mode, self.opts, self.lang, self.target.clone());
        std::thread::spawn(move || {
            let step = |v: f32| {
                let _ = tx.send(Note::Step(v));
            };
            let r = match (mode, target) {
                (Mode::Update, Some(exe)) => work::update(&exe, step),
                (Mode::Remove, _) => work::uninstall(o[0], step),
                _ => work::install(o[0], o[1], lang, step),
            };
            let _ = tx.send(Note::End(r));
        });
    }

    fn open_app(&mut self) {
        if let Some(e) = &self.exe {
            let _ = std::process::Command::new(e).spawn();
        }
        self.quit();
    }

    fn quit(&self) {
        let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }

    /// One step: receive news from the worker and move the displayed number.
    fn tick(&mut self) {
        while let Ok(n) = self.rx.try_recv() {
            match n {
                Note::Step(v) => self.goal = v,
                Note::End(r) => self.end = Some(r),
            }
        }
        if self.page == Page::Working {
            self.shown = (self.shown + 0.022).min(self.goal);
            let failed = matches!(self.end, Some(Err(_)));
            if failed || self.shown >= 1.0 && self.end.is_some() {
                match self.end.take() {
                    Some(Ok(p)) => {
                        self.exe = Some(p);
                        self.page = Page::Done;
                        if self.mode == Mode::Update {
                            self.open_app();
                        }
                    }
                    Some(Err(e)) => self.page = Page::Failed(e),
                    None => {}
                }
            }
        }
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    fn click(&mut self, h: Hit) {
        match h {
            Hit::Close | Hit::Cancel if self.page != Page::Working => self.quit(),
            Hit::Open => self.open_app(),
            Hit::Lang(i) => {
                self.lang = i;
                lang::set(i);
            }
            Hit::Opt(i) => self.opts[i] = !self.opts[i],
            Hit::Go => match (&self.page, self.mode) {
                (Page::Ready | Page::Failed(_), _) => self.start(),
                (Page::Done, Mode::Remove) => self.quit(),
                (Page::Done, _) => self.open_app(),
                _ => {}
            },
            _ => {}
        }
    }

    fn pill(&mut self, c: &Canvas, r: RECT, text: &str, hit: Hit, main: bool) {
        let over = self.hover == Some(hit);
        let half = (r.bottom - r.top) / 2;
        if main {
            c.round(&r, half, 0xff00_0000 | if over { 0x1765cc } else { BLUE });
        } else {
            c.round(&r, half, 0xff00_0000 | LINE);
            c.round(&RECT { left: r.left + 1, top: r.top + 1, right: r.right - 1, bottom: r.bottom - 1 }, half, if over { 0xfff1_f3f4 } else { 0xffff_ffff });
        }
        c.text(text, &r, &self.bold, if main { 0xffffff } else { BLUE }, CENTER);
        self.hits.push((r, hit));
    }

    fn check(&mut self, c: &Canvas, x: i32, y: i32, w: i32, text: &str, i: usize) {
        let s = |v: i32| v * self.dpi / 96;
        let b = rect(x, y + s(5), s(16), s(16));
        c.round(&b, s(3), 0xff00_0000 | if self.opts[i] { BLUE } else { GREY });
        if self.opts[i] {
            c.text("\u{E73E}", &b, &self.icon, 0xffffff, CENTER);
        } else {
            c.round(&rect(x + s(2), y + s(7), s(12), s(12)), s(2), 0xffff_ffff);
        }
        c.text(text, &rect(x + s(26), y, w - s(26), s(26)), &self.ui, INK, LEFT);
        self.hits.push((rect(x, y, w, s(26)), Hit::Opt(i)));
    }

    fn paint(&mut self, dc: HDC) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (w, h) = (s(W), s(H));
        let buf = Surface::new(dc, w, h);
        let c = Canvas::new(&buf);
        c.fill(&rect(0, 0, w, h), 0xffffff);
        self.hits.clear();
        let cx = w / 2;
        c.logo(cx - s(28), s(40), s(56));

        let (title, sub): (&str, String) = match (&self.page, self.mode) {
            (Page::Ready, Mode::Remove) => (tr("Copot Salys"), tr("Aplikasi dan pintasannya akan dihapus dari komputer ini").into()),
            (Page::Ready, _) => match &self.old {
                None => (tr("Pasang Salys"), String::new()),
                Some((v, o)) => {
                    let new = env!("CARGO_PKG_VERSION");
                    let v: &str = if v.is_empty() { "?" } else { v };
                    match o {
                        Less => (tr("Perbarui Salys"), lang::trf("Versi {} terpasang, versi {} siap dipasang", &[&v, &new])),
                        Equal => (tr("Salys sudah terpasang"), lang::trf("Versi {}, sama dengan installer ini", &[&v])),
                        Greater => (tr("Salys sudah terpasang"), lang::trf("Versi {} lebih baru dari installer ini ({})", &[&v, &new])),
                    }
                }
            },
            (Page::Working, Mode::Remove) => (tr("Copot Salys"), format!("{:.0}%", self.shown * 100.0)),
            (Page::Working, _) => (tr("Pasang Salys"), format!("{:.0}%", self.shown * 100.0)),
            (Page::Done, Mode::Remove) => (tr("Salys sudah dicopot"), if self.opts[0] { String::new() } else { tr("Data kamu tetap disimpan di komputer ini").into() }),
            (Page::Done, _) => (tr("Salys siap dipakai"), if work::has_webview() { String::new() } else { tr("Perlu WebView2 Runtime dari Microsoft untuk membuka situs").into() }),
            (Page::Failed(e), m) => (if m == Mode::Remove { tr("Pencopotan gagal") } else { tr("Pemasangan gagal") }, tr(e).into()),
        };
        c.text(title, &rect(0, s(108), w, s(30)), &self.head, INK, CENTER);
        c.text(&sub, &rect(s(16), s(140), w - s(32), s(22)), &self.ui, GREY, CENTER);

        let by = s(236);
        let one = rect(cx - s(90), by, s(180), s(36));
        let (left, rightb) = (rect(cx - s(166), by, s(160), s(36)), rect(cx + s(6), by, s(160), s(36)));
        match (&self.page, self.mode) {
            (Page::Ready, Mode::Remove) => {
                let text = tr("Hapus juga bookmark, riwayat, dan pengaturan");
                let ow = (c.text_width(text, &self.ui) + s(34)).min(w - s(20));
                self.check(&c, cx - ow / 2, s(180), ow, text, 0);
                self.pill(&c, left, tr("Tidak jadi"), Hit::Cancel, false);
                self.pill(&c, rightb, tr("Copot"), Hit::Go, true);
            }
            (Page::Ready, _) if self.old.is_some() => match self.old.as_ref().map(|o| o.1) {
                Some(Greater) => self.pill(&c, one, tr("Buka Salys"), Hit::Open, true),
                Some(Less) => {
                    self.pill(&c, left, tr("Buka Salys"), Hit::Open, false);
                    self.pill(&c, rightb, tr("Perbarui"), Hit::Go, true);
                }
                _ => {
                    self.pill(&c, left, tr("Pasang ulang"), Hit::Go, false);
                    self.pill(&c, rightb, tr("Buka Salys"), Hit::Open, true);
                }
            },
            (Page::Ready, _) => {
                let (a, b) = (tr("Pintasan di desktop"), tr("Pintasan di menu Start"));
                let ow = c.text_width(a, &self.ui).max(c.text_width(b, &self.ui)) + s(34);
                self.check(&c, cx - ow / 2, s(164), ow, a, 0);
                self.check(&c, cx - ow / 2, s(192), ow, b, 1);
                self.pill(&c, one, tr("Pasang sekarang"), Hit::Go, true);
            }
            (Page::Working, _) => {
                let bar = rect(s(60), s(190), w - s(120), s(4));
                c.round(&bar, s(2), 0xff00_0000 | LINE);
                let fill = ((bar.right - bar.left) as f32 * self.shown) as i32;
                c.fill(&rect(bar.left, bar.top, fill, s(4)), BLUE);
            }
            (Page::Done, Mode::Remove) => self.pill(&c, one, tr("Tutup"), Hit::Go, true),
            (Page::Done, _) => self.pill(&c, one, tr("Buka Salys"), Hit::Go, true),
            (Page::Failed(_), _) => self.pill(&c, one, tr("Coba lagi"), Hit::Go, true),
        }

        if self.page == Page::Ready {
            let mut x = s(16);
            for (i, name) in [(0usize, "English"), (2, "Español")] {
                let lw = c.text_width(name, &self.ui) + s(12);
                let r = rect(x, h - s(34), lw, s(24));
                c.text(name, &r, &self.ui, if self.lang == i { BLUE } else { GREY }, CENTER);
                self.hits.push((r, Hit::Lang(i)));
                x += lw + s(8);
            }
        }
        if self.page != Page::Working {
            let r = rect(w - s(42), s(8), s(34), s(34));
            if self.hover == Some(Hit::Close) {
                c.round(&r, s(17), 0xfff1_f3f4);
            }
            c.text("\u{E8BB}", &r, &self.icon, GREY, CENTER);
            self.hits.push((r, Hit::Close));
        }
        drop(c);
        buf.copy_to(dc, 0, 0);
    }

    fn at(&self, x: i32, y: i32) -> Option<Hit> {
        // The buttons are recorded in layout coordinates, which are mirrored in Arabic.
        let x = gfx::side_x(x, 1, W * self.dpi / 96);
        self.hits.iter().rev().find(|(r, _)| hit(r, x, y)).map(|(_, h)| *h)
    }
}

fn with(f: impl FnOnce(&mut Setup)) {
    S.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut() {
            if let Some(s) = s.as_mut() {
                f(s);
            }
        }
    });
}

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = (lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32);
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                with(|s| s.paint(dc));
                let _ = EndPaint(hwnd, &ps);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_TIMER => with(|s| s.tick()),
            WM_MOUSEMOVE => with(|s| {
                let h = s.at(x, y);
                if h != s.hover {
                    s.hover = h;
                }
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }),
            WM_MOUSELEAVE => with(|s| s.hover = None),
            WM_LBUTTONDOWN => {
                // Empty areas drag the window.
                let mut empty = false;
                with(|s| empty = s.at(x, y).is_none());
                if empty {
                    let _ = ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
                }
            }
            WM_LBUTTONUP => with(|s| {
                if let Some(h) = s.at(x, y) {
                    s.click(h);
                }
            }),
            WM_KEYDOWN => with(|s| match VIRTUAL_KEY(wp.0 as u16) {
                VK_RETURN if s.mode != Mode::Remove || s.page == Page::Done => {
                    let open = s.page == Page::Ready && matches!(s.old, Some((_, Equal | Greater)));
                    s.click(if open { Hit::Open } else { Hit::Go });
                }
                VK_ESCAPE => s.click(Hit::Cancel),
                _ => {}
            }),
            WM_CLOSE => {
                // Work in progress is not cut off halfway.
                let mut busy = false;
                with(|s| busy = s.page == Page::Working);
                if !busy {
                    let _ = DestroyWindow(hwnd);
                }
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    LRESULT(0)
}

/// Without a window, for WinGet and scripts. 0 success, 1 failure, 2 Salys is open, 3 a newer version is
/// installed.
fn run_silent(mode: Mode, target: Option<PathBuf>) -> i32 {
    let done = match mode {
        Mode::Remove => work::uninstall(false, |_| ()),
        Mode::Update => work::update(&target.unwrap_or_default(), |_| ()),
        Mode::Install => {
            let old = work::installed();
            if old.as_ref().is_some_and(|(_, v)| work::order(v) > work::order(env!("CARGO_PKG_VERSION"))) {
                return 3;
            }
            // As in the window: reinstalling does not create shortcuts that may have been deleted on purpose.
            work::install(old.is_none(), old.is_none(), 2, |_| ())
        }
    };
    match done {
        Ok(_) => 0,
        Err(e) if e == work::BUSY => 2,
        Err(_) => 1,
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let has = |n: &str| args.iter().position(|a| a == n);
    let mode = if has("--uninstall").is_some() { Mode::Remove } else if has("--update").is_some() { Mode::Update } else { Mode::Install };
    let silent = args.iter().any(|a| a.eq_ignore_ascii_case("--silent") || a.eq_ignore_ascii_case("/S"));
    work::tidy();
    if silent {
        std::process::exit(run_silent(mode, has("--update").and_then(|i| args.get(i + 1)).map(PathBuf::from)));
    }
    if mode == Mode::Remove && work::move_to_temp() {
        return;
    }
    let target = has("--update").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // The uninstaller and updates use the language chosen in Salys.
    let lang = [target.as_ref().and_then(|t| Some(t.parent()?.join("data"))), Some(work::data())]
        .into_iter()
        .flatten()
        .find_map(|d| std::fs::read_to_string(d.join("pengaturan.json")).ok())
        .and_then(|t| t.split("\"lang\":").nth(1)?.trim_start().chars().next()?.to_digit(10))
        .map_or(2, |d| if d == 0 { 0 } else { 2 });
    lang::set(lang);
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        startup();
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class = w!("SalysSetup");
        RegisterClassW(&WNDCLASSW {
            hInstance: inst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(),
            lpszClassName: class,
            lpfnWndProc: Some(proc),
            style: CS_DROPSHADOW,
            ..Default::default()
        });
        let dpi = GetDpiForSystem() as i32;
        let (w, h) = (W * dpi / 96, H * dpi / 96);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let title = HSTRING::from(tr(if mode == Mode::Remove { "Copot Salys" } else { "Pasang Salys" }));
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_APPWINDOW, class, &title, WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            (sw - w) / 2, (sh - h) / 2, w, h, None, None, Some(inst), None,
        ) else { return };
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
        let (tx, rx) = channel();
        let found = if mode == Mode::Install { work::installed() } else { None };
        let old = found.as_ref().map(|(_, v)| (v.clone(), work::order(v).cmp(&work::order(env!("CARGO_PKG_VERSION")))));
        let exe = found.map(|f| f.0);
        // Reinstalling does not create new shortcuts that may have been deleted on purpose.
        let shortcuts = mode == Mode::Install && old.is_none();
        let f = |px: i32, weight: i32, icon: bool| Font::new(px * dpi / 96, weight, icon);
        S.set(Some(Setup {
            hwnd, dpi, mode, page: Page::Ready, target, lang,
            opts: [shortcuts; 2],
            goal: 0.0, shown: 0.0, end: None, exe, old, rx, tx,
            hits: vec![], hover: None,
            head: f(20, 400, false), bold: f(14, 400, false), ui: f(13, 400, false), icon: f(11, 400, true),
        }));
        if mode == Mode::Update {
            with(|s| s.start());
        }
        SetTimer(Some(hwnd), 1, 16, None);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        S.set(None);
    }
}
