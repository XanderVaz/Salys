//! Downloads: the numbers come straight from the engine four times per second, and the speed is computed from the
//! bytes actually received, not estimated.
use super::ui::*;
use super::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use std::sync::atomic::Ordering::Relaxed;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadOperation;
use windows::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};

#[derive(Clone, Copy, PartialEq)]
enum State { Run, Paused, Done, Stopped }

pub struct Dl {
    tab: u64,
    op: Option<ICoreWebView2DownloadOperation>,
    /// Set instead of `op` when Salys downloads the file itself (media).
    job: Option<std::sync::Arc<crate::media::Job>>,
    /// Written to the download list on disk (not for private windows and Ember tabs).
    keep: bool,
    path: PathBuf,
    host: String,
    /// Day the download started, as yyyymmdd (0 = unknown).
    day: u32,
    got: i64,
    total: i64,
    state: State,
    why: &'static str,
    marks: VecDeque<(Instant, i64)>,
    speed: f64,
    /// Time spent downloading, without pauses.
    active: Duration,
    last: Instant,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    path: PathBuf,
    host: String,
    size: i64,
    #[serde(default)]
    day: u32,
}

fn today() -> u32 {
    let t = unsafe { GetLocalTime() };
    t.wYear as u32 * 10000 + t.wMonth as u32 * 100 + t.wDay as u32
}

/// (title, icon, color, extensions) of the file type filters. The first shows everything, the last what is left.
const CATS: [(&str, &str, u32, &str); 9] = [
    ("Semua berkas", "\u{E71D}", 0x5f8dd3, ""),
    ("PDF", "\u{EA90}", 0xd93025, "pdf"),
    ("Dokumen", "\u{E8A5}", 0x1a73e8, "doc docx xls xlsx ppt pptx txt rtf odt ods odp csv md epub"),
    ("Aplikasi", "\u{E74C}", 0x8e63ce, "exe msi msix appx bat cmd apk jar"),
    ("Gambar", "\u{EB9F}", 0x188038, "png jpg jpeg gif webp bmp svg ico avif heic tif tiff"),
    ("Berkas terkompresi", "\u{F012}", 0xe8a33d, "zip rar 7z tar gz xz bz2 iso"),
    ("Video", "\u{E714}", 0xd01884, "mp4 mkv webm avi mov wmv flv m4v ts"),
    ("Audio", "\u{E8D6}", 0x00897b, "mp3 wav flac aac ogg m4a opus wma"),
    ("Lainnya", "\u{E7C3}", 0x80868b, ""),
];

fn category(name: &str) -> usize {
    let ext = name.rsplit_once('.').map(|e| e.1.to_ascii_lowercase()).unwrap_or_default();
    CATS.iter().position(|c| c.3.split(' ').any(|e| !e.is_empty() && e == ext)).unwrap_or(CATS.len() - 1)
}

/// Delay after the last byte before a complete file counts as finished.
const SETTLE: Duration = Duration::from_secs(2);

/// The file at its final location has its full size. While downloading, the content is in a temporary file.
fn complete(path: &std::path::Path, total: i64) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() as i64 == total)
}

/// Bytes per second from the trail (time, bytes). When data stops arriving, the number drops too.
fn rate(m: &VecDeque<(Instant, i64)>, now: Instant) -> f64 {
    let (Some(a), Some(b)) = (m.front(), m.back()) else { return 0.0 };
    let quiet = now.duration_since(b.0).as_secs_f64();
    if quiet > 5.0 {
        return 0.0;
    }
    let secs = b.0.duration_since(a.0).as_secs_f64() + (quiet - 1.0).max(0.0);
    if secs < 0.2 { 0.0 } else { (b.1 - a.1) as f64 / secs }
}

pub fn size(b: f64) -> String {
    let (v, u) = match b {
        b if b >= 1e9 => (b / 1073741824.0, "GB"),
        b if b >= 1e6 => (b / 1048576.0, "MB"),
        b => (b / 1024.0, "KB"),
    };
    if u == "KB" || v >= 100.0 { format!("{v:.0} {u}") } else { format!("{v:.1} {u}") }
}

fn left(secs: f64) -> String {
    let t = secs.ceil().max(1.0) as u64;
    match t {
        0..=59 => trf("{} dtk", &[&t]),
        60..=3599 => trf("{} mnt {} dtk", &[&(t / 60), &(t % 60)]),
        _ => trf("{} jam {} mnt", &[&(t / 3600), &(t % 3600 / 60)]),
    }
}

/// The state of a media download, in the same shape as one the engine handles.
fn job_read(job: &crate::media::Job) -> engine::DlRead {
    let end = match job.state.load(Relaxed) {
        crate::media::DONE => Some(engine::DlEnd::Done),
        crate::media::STOPPED => Some(engine::DlEnd::Stopped(job.why())),
        // The thread may still be waiting for the network; for the user it is over.
        _ if job.canceled.load(Relaxed) => Some(engine::DlEnd::Stopped("Dibatalkan")),
        _ if job.paused.load(Relaxed) => Some(engine::DlEnd::Paused),
        _ => None,
    };
    engine::DlRead { path: job.path(), got: job.got.load(Relaxed), total: job.total.load(Relaxed), end }
}

impl Dl {
    fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
    fn part(&self) -> f32 {
        if self.state == State::Done { 1.0 } else if self.total > 0 { (self.got as f32 / self.total as f32).clamp(0.0, 1.0) } else { 0.0 }
    }
    /// `true`: the engine is done with this download and does not need to be asked again.
    fn poll(&mut self) -> bool {
        let now = Instant::now();
        let r = match (&self.op, &self.job) {
            (Some(op), _) => engine::dl_read(op),
            (None, Some(job)) => job_read(job),
            _ => return true,
        };
        // The tab or its engine was closed while a complete file was still being checked: the file remains.
        if self.settled() && matches!(r.end, Some(engine::DlEnd::Stopped("Dibatalkan"))) && complete(&self.path, self.total) {
            return true;
        }
        if !r.path.as_os_str().is_empty() {
            self.path = r.path;
        }
        if r.got != self.got || self.marks.is_empty() {
            self.marks.push_back((now, r.got));
        }
        self.got = r.got;
        self.total = r.total;
        while self.marks.len() > 2 && now.duration_since(self.marks[0].0) > Duration::from_secs(3) {
            self.marks.pop_front();
        }
        // Time spent on the antivirus check after the last byte is not counted.
        if self.state == State::Run && !self.whole() {
            self.active += now.duration_since(self.last);
        }
        self.last = now;
        let ended = matches!(r.end, Some(engine::DlEnd::Done)) || self.job.is_some() && matches!(r.end, Some(engine::DlEnd::Stopped(_)));
        let state = match r.end {
            // Every byte has been received and the file has its real name, but the engine is still waiting for the
            // antivirus, sometimes for minutes. The file is complete, so the download counts as finished.
            None if self.whole() && (self.state == State::Done || self.marks.back().is_none_or(|m| now.duration_since(m.0) > SETTLE)) && complete(&self.path, self.total) => State::Done,
            None => State::Run,
            Some(engine::DlEnd::Done) => State::Done,
            Some(engine::DlEnd::Paused) => State::Paused,
            Some(engine::DlEnd::Stopped(why)) => {
                self.why = why;
                State::Stopped
            }
        };
        if state != self.state {
            self.marks.clear();
        }
        self.state = state;
        self.speed = if state == State::Run { rate(&self.marks, now) } else { 0.0 };
        ended
    }
    /// The file is complete, but the web engine has not declared it finished yet.
    fn settled(&self) -> bool {
        self.state == State::Done && self.op.is_some()
    }
    /// Every byte has been received.
    fn whole(&self) -> bool {
        self.total > 0 && self.got >= self.total
    }
    fn info(&self) -> String {
        let (got, total, speed) = (size(self.got as f64), size(self.total as f64), size(self.speed));
        match self.state {
            State::Run if self.whole() => trf("Memeriksa berkas…  ·  {}", &[&got]),
            State::Run if self.total > 0 && self.speed > 0.0 => {
                trf("{} dari {}  ·  {}/dtk  ·  sisa {}", &[&got, &total, &speed, &left((self.total - self.got) as f64 / self.speed)])
            }
            State::Run => trf("{}  ·  {}/dtk", &[&got, &speed]),
            State::Paused => trf("Dijeda  ·  {} dari {}", &[&got, &total]),
            State::Done if self.active.as_secs_f64() > 0.3 => {
                trf("Selesai  ·  {}  ·  rata-rata {}/dtk", &[&got, &size(self.got as f64 / self.active.as_secs_f64())])
            }
            State::Done => trf("Selesai  ·  {}", &[&got]),
            State::Stopped => tr(self.why).into(),
        }
    }
}

thread_local! {
    /// Files being protected, the web engine's process id, and since when they are held.
    static HELD: std::cell::RefCell<Vec<(std::fs::File, u32, Instant)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Mark the file as coming from the internet if the engine had no time to, so that Windows still checks it when it
/// is opened.
pub(crate) fn mark_web(path: &std::path::Path, host: &str) {
    let mut s = path.as_os_str().to_owned();
    s.push(":Zone.Identifier");
    let local = host.is_empty() || host.starts_with("localhost") || host.starts_with("127.");
    if !local && std::fs::metadata(path).is_ok() && std::fs::read(&s).is_err() {
        let _ = std::fs::write(&s, "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
}

/// Release files that have been held long enough; the engine has finished canceling them.
pub fn release_old() {
    HELD.with(|h| h.borrow_mut().retain(|x| x.2.elapsed() < Duration::from_secs(30)));
}

/// When Salys exits: hold the files until the web engine has really stopped, for at most 8 seconds.
pub fn release_after_engine() {
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    let Some(pid) = held.iter().map(|x| x.1).find(|p| *p != 0) else { return };
    engine::wait_exit(pid, 8000);
}

impl App {
    pub(super) fn load_dls(&mut self) {
        if self.private {
            return;
        }
        for d in load::<Vec<Saved>>(&self.dir, "unduhan.json").unwrap_or_default() {
            self.dls.push(Dl {
                tab: 0, op: None, job: None, keep: true, path: d.path, host: d.host, day: d.day, got: d.size, total: d.size, state: State::Done, why: "",
                marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(),
            });
        }
    }

    fn save_dls(&mut self) {
        let v: Vec<Saved> = self.dls.iter().filter(|d| d.keep && d.state == State::Done)
            .map(|d| Saved { path: d.path.clone(), host: d.host.clone(), size: d.got, day: d.day }).collect();
        let v = &v[v.len().saturating_sub(500)..];
        if !self.private {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "unduhan.json", v);
        }
    }

    pub(super) fn dl_new(&mut self, tab: u64, op: ICoreWebView2DownloadOperation) {
        let i = self.index(tab);
        let keep = !self.private && i.is_none_or(|i| self.tabs[i].burn.is_none());
        let mut d = Dl {
            tab,
            day: today(),
            host: host_of(&engine::dl_url(&op)).into(), op: Some(op), job: None, keep, path: PathBuf::new(), got: 0, total: 0, state: State::Run,
            why: "", marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(),
        };
        d.poll();
        self.dls.push(d);
        // As in Chrome, the list drops down when a download starts.
        if self.pop.is_none() && self.modals.is_empty() && unsafe { GetForegroundWindow() } == self.hwnd {
            self.pop_closed = None;
            self.modals.push(Modal::DlPop);
        }
    }

    /// Start downloading an item from the media menu. It no longer depends on the tab it came from.
    pub(super) fn dl_media(&mut self, item: crate::media::MediaItem, cookie: String, keep: bool, dir: Option<PathBuf>) {
        let dir = dir.map_or_else(|| self.set.downloads.clone(), |d| d.display().to_string());
        let job = crate::media::start_download(item, cookie, &dir);
        let mut d = Dl {
            tab: 0, day: today(), host: job.host.clone(), op: None, job: Some(job), keep, path: PathBuf::new(), got: 0, total: 0, state: State::Run,
            why: "", marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(),
        };
        d.poll();
        self.dls.push(d);
    }

    /// Whether downloads of `tab` (or of all tabs) are really still running. Files only waiting to be checked do
    /// not count, because `dl_guard` protects them.
    pub(super) fn dl_busy(&mut self, tab: Option<u64>) -> bool {
        self.dl_poll();
        let ours = |id: u64| tab.is_none_or(|t| t == id);
        let open: i32 = self.tabs.iter().filter(|t| ours(t.id)).map(|t| t.downloads).sum();
        let media = tab.is_none() && self.dls.iter().any(|d| d.job.is_some());
        media || open > self.dls.iter().filter(|d| ours(d.tab) && d.settled()).count() as i32
    }

    /// Called before a tab or the web engine is closed. The engine cancels downloads that are still being checked
    /// and deletes their files even though they are complete. While a file is held, it cannot be deleted.
    pub(super) fn dl_guard(&mut self, tab: Option<u64>) {
        use std::os::windows::fs::OpenOptionsExt;
        let engine = self.tabs.iter().find_map(|t| t.view.as_ref()).map_or(0, |v| v.process());
        for d in self.dls.iter().filter(|d| d.settled() && tab.is_none_or(|t| t == d.tab)) {
            let share = FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0; // without permission to delete
            if let Ok(f) = std::fs::OpenOptions::new().read(true).share_mode(share).open(&d.path) {
                mark_web(&d.path, &d.host);
                HELD.with(|h| h.borrow_mut().push((f, engine, Instant::now())));
            }
        }
    }

    pub(super) fn dl_running(&self) -> bool {
        self.dls.iter().any(|d| d.state == State::Run)
    }

    /// Refresh every download that has not finished.
    pub(super) fn dl_poll(&mut self) {
        let mut changed = false;
        for d in self.dls.iter_mut().filter(|d| d.op.is_some() || d.job.is_some()) {
            let was = d.state == State::Done;
            if d.poll() {
                d.op = None;
                d.job = None;
            }
            changed |= was != (d.state == State::Done);
        }
        if changed {
            self.save_dls();
        }
        if matches!(self.pop, Some(Pop { kind: Kind::Dls, .. })) {
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
        }
    }

    pub(super) fn dl_act(&mut self, i: usize, what: u8) {
        let Some(d) = self.dls.get_mut(i) else { return };
        match (what, &d.op) {
            (0 | 3, _) if !d.path.exists() => self.modals.push(Modal::Msg(tr("Berkasnya sudah tidak ada di folder unduhan.").into())),
            (0, _) => unsafe {
                windows::Win32::UI::Shell::ShellExecuteW(Some(self.hwnd), w!("open"), &HSTRING::from(d.path.as_path()), None, None, SW_SHOWNORMAL);
            },
            (1, Some(op)) => {
                let _ = unsafe { if d.state == State::Run { op.Pause() } else { op.Resume() } };
                d.marks.clear();
            }
            (2, Some(op)) => {
                let _ = unsafe { op.Cancel() };
            }
            (1, None) => {
                if let Some(job) = &d.job {
                    job.paused.store(d.state == State::Run, Relaxed);
                    d.marks.clear();
                }
            }
            (2, None) => {
                if let Some(job) = &d.job {
                    job.cancel();
                }
            }
            (3, _) => {
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", d.path.display())).spawn();
            }
            // Files held by the security check are decided in the engine's own panel.
            (5, _) => {
                if let Some(v) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                    v.downloads();
                }
            }
            (6, _) => {
                let f = d.path.to_string_lossy().into_owned();
                self.modals.push(Modal::AskDelFile(f));
            }
            (4, _) => {
                self.dls.remove(i);
                self.save_dls();
            }
            _ => {}
        }
        self.dl_poll();
    }

    pub(super) fn dl_delete(&mut self, file: &str) {
        if let Err(e) = std::fs::remove_file(file) {
            if std::path::Path::new(file).exists() {
                self.modals.push(Modal::Msg(e.to_string()));
                return;
            }
        }
        self.dls.retain(|d| d.path != std::path::Path::new(file));
        self.save_dls();
    }

    /// Empty the list. Files stay on disk; running downloads stay in the list.
    pub(super) fn dl_clear(&mut self) {
        self.dls.retain(|d| matches!(d.state, State::Run | State::Paused));
        self.scroll = 0;
        self.save_dls();
    }

    pub(super) fn dl_folder(&self) {
        let dir = if self.set.downloads.is_empty() { "shell:Downloads" } else { &self.set.downloads };
        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
    }

    /// Typing on the downloads page fills the search box. True when the page changed.
    pub(super) fn dl_type(&mut self, ch: u32) -> bool {
        if self.tabs[self.active].page != Page::Downloads {
            return false;
        }
        match char::from_u32(ch) {
            Some('\u{8}') => {
                self.dl_filter.pop();
            }
            Some('\u{1b}') => self.dl_filter.clear(),
            Some(c) if !c.is_control() => self.dl_filter.push(c),
            _ => return false,
        }
        self.scroll = 0;
        true
    }

    // ---- toolbar button and drop-down list ----

    pub(super) fn dl_pill_w(&self, _w: i32) -> i32 {
        if self.dls.is_empty() { 0 } else { self.s(37) }
    }

    /// Download button with a progress ring around it.
    pub(super) fn paint_dl_pill(&mut self, c: &Canvas, r: RECT) {
        let k = self.col();
        let s = |v: i32| self.s(v);
        let (got, total, n) = self.dls.iter().filter(|d| d.state == State::Run).fold((0i64, 0i64, 0), |a, d| (a.0 + d.got, a.1 + d.total.max(d.got), a.2 + 1));
        let g = self.glow(Hit::Downloads);
        if g > 0.0 {
            c.round(&r, s(17), ((g * 255.0) as u32) << 24 | k.hover);
        }
        c.text("\u{E896}", &r, &self.fonts.icon, if n > 0 { self.ac() } else { k.text }, CENTER);
        if n > 0 {
            let part = got as f32 / total.max(1) as f32;
            c.arc(&inset(&r, s(3)), s(2), op(self.ac()), -90.0, (part * 360.0).max(12.0));
        }
        self.hits.push((r, Hit::Downloads));
    }

    /// Indexes of the newest downloads, as listed in the drop-down.
    fn dl_recent(&self) -> Vec<usize> {
        (0..self.dls.len()).rev().take(6).collect()
    }

    pub(super) fn open_dl_pop(&mut self) {
        // A second click on the button closes the list.
        if self.pop_closed.is_some_and(|(tag, at)| tag == 11 && at.elapsed() < Duration::from_millis(300)) {
            return;
        }
        let (w, h) = (self.s(380), self.s(52 + 48) + self.s(60) * self.dl_recent().len().max(1) as i32);
        let mut c = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut c) };
        let mut p = POINT { x: c.right - w - self.s(12), y: self.chrome_h() - self.s(4) };
        let _ = unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(self.hwnd, &mut p) };
        self.show_pop(Pop { kind: Kind::Dls, sel: -1, tag: 11, w, h, small: None }, p);
    }

    /// Row `n` of the drop-down, its main button, and the pause button left of it.
    fn dl_pop_row(&self, n: usize, w: i32) -> (RECT, RECT, RECT) {
        let y = self.s(52) + n as i32 * self.s(60);
        let button = |right: i32| rect(w - right, y + self.s(14), self.s(32), self.s(32));
        (rect(0, y, w, self.s(60)), button(self.s(44)), button(self.s(80)))
    }

    /// 3n = row n, 3n+1 = its button, 3n+2 = pause, 100 = "show all".
    pub(super) fn dl_pop_find(&self, x: i32, y: i32, w: i32, h: i32) -> i32 {
        for (n, i) in self.dl_recent().into_iter().enumerate() {
            let (row, b, pause) = self.dl_pop_row(n, w);
            if hit(&b, x, y) {
                return 3 * n as i32 + 1;
            }
            if matches!(self.dls[i].state, State::Run | State::Paused) && hit(&pause, x, y) {
                return 3 * n as i32 + 2;
            }
            if hit(&row, x, y) {
                return 3 * n as i32;
            }
        }
        if x >= 0 && x < w && y >= h - self.s(48) && y < h { 100 } else { -1 }
    }

    pub(super) fn dl_pop_choose(&mut self, at: i32) {
        if at == 100 {
            self.close_pop();
            self.pop_closed = None;
            if self.tabs[self.active].page != Page::Downloads {
                self.toggle_page(Page::Downloads);
            }
            return;
        }
        let Some(&i) = self.dl_recent().get(at as usize / 3) else { return };
        let act = match (self.dls[i].state, at % 3) {
            (State::Run | State::Paused, 2) => 1,
            (State::Run | State::Paused, 1) => 2,
            (State::Done, 1) => 3,
            (State::Done, 0) => 0,
            (State::Stopped, 1) => 4,
            _ => return,
        };
        if matches!(act, 0 | 3) {
            self.close_pop();
        }
        self.dl_act(i, act);
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
    }

    pub(super) fn paint_dl_pop(&self, c: &Canvas, w: i32, h: i32, sel: i32) {
        let k = self.col();
        let s = |v: i32| self.s(v);
        c.text(tr("Unduhan"), &rect(s(18), s(10), w - s(36), s(32)), &self.fonts.title, k.text, LEFT);
        c.fill(&rect(0, s(51), w, 1), k.hover);
        let list = self.dl_recent();
        if list.is_empty() {
            c.text(tr("Belum ada unduhan"), &rect(0, s(52), w, s(60)), &self.fonts.ui, k.dim, CENTER);
        }
        for (n, &i) in list.iter().enumerate() {
            let d = &self.dls[i];
            let (row, b, pause) = self.dl_pop_row(n, w);
            let going = matches!(d.state, State::Run | State::Paused);
            if sel >= 3 * n as i32 && sel < 3 * n as i32 + 3 {
                c.fill(&row, k.hover);
            }
            let cat = &CATS[category(&d.name())];
            c.text(cat.1, &rect(s(14), row.top + s(14), s(32), s(32)), &self.fonts.icon, cat.2, CENTER);
            c.text(&d.name(), &rect(s(56), row.top + s(8), w - s(if going { 148 } else { 112 }), s(22)), &self.fonts.bold, k.text, LEFT);
            c.text(&d.info(), &rect(s(56), row.top + s(30), w - s(if going { 148 } else { 112 }), s(18)), &self.fonts.small, k.dim, LEFT);
            let glyph = match d.state { State::Done => "\u{E8B7}", _ => "\u{E711}" };
            if sel == 3 * n as i32 + 1 {
                c.round(&b, s(16), 0xff00_0000 | k.field);
            }
            c.text(glyph, &b, &self.fonts.icon, k.dim, CENTER);
            if going {
                if sel == 3 * n as i32 + 2 {
                    c.round(&pause, s(16), 0xff00_0000 | k.field);
                }
                let glyph = if d.state == State::Paused { "\u{E768}" } else { "\u{E769}" };
                c.text(glyph, &pause, &self.fonts.icon, self.ac(), CENTER);
                c.fill(&rect(s(56), row.bottom - s(8), w - s(112), s(3)), k.hover);
                c.fill(&rect(s(56), row.bottom - s(8), ((w - s(112)) as f32 * d.part()) as i32, s(3)), self.ac());
            }
        }
        c.fill(&rect(0, h - s(48), w, 1), k.hover);
        if sel == 100 {
            c.fill(&rect(0, h - s(47), w, s(47)), k.hover);
        }
        c.text(tr("Tampilkan semua unduhan"), &rect(0, h - s(48), w, s(48)), &self.fonts.semi, self.ac(), CENTER);
    }

    // ---- the downloads page ----

    pub(super) fn paint_downloads(&mut self, buf: &Surface) {
        let c = Canvas::new(buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        c.fill(&area, k.page);
        let wide = area.right >= s(820);
        let nw = if wide { s(260) } else { s(56) };
        let w = (area.right - nw - s(56)).clamp(s(220), s(900));
        let x = nw + s(28) + (area.right - nw - s(56) - w).max(0) / 2;
        let needle = self.dl_filter.to_lowercase();
        let cat = self.dl_cat as usize;
        let list: Vec<usize> = (0..self.dls.len()).rev().filter(|&i| {
            let name = self.dls[i].name();
            (cat == 0 || category(&name) == cat) && name.to_lowercase().contains(&needle)
        }).collect();

        let y0 = area.top + s(20) - self.scroll;
        c.text(tr(CATS[cat].0), &rect(x, y0, w, s(36)), &self.fonts.title, k.text, LEFT);
        let mut bx = x + w;
        for (g, label, hit) in [("\u{E838}", "Buka folder", Hit::DlFolder), ("\u{E74D}", "Hapus semua", Hit::DlClear)] {
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(56);
            // On narrow windows the buttons go on a line of their own.
            let by = if w < s(520) { y0 + s(44) } else { y0 };
            bx -= bw;
            self.pill(&c, rect(bx, by, bw, s(36)), g, label, hit, false);
            bx -= s(8);
        }
        let mut y = y0 + if w < s(520) { s(96) } else { s(56) };
        if list.is_empty() {
            self.empty(&c, rect(x, y, w, s(160)), "\u{E896}", tr("Belum ada unduhan"));
            y += s(160);
        }
        let mut last_day = 0;
        for i in list {
            let d = &self.dls[i];
            let day = d.day;
            if day != last_day {
                last_day = day;
                if day != 0 {
                    c.text(&format!("{:02}/{:02}/{}", day % 100, day / 100 % 100, day / 10000), &rect(x, y, w, s(28)), &self.fonts.bold, k.text, LEFT);
                    y += s(34);
                }
            }
            let going = matches!(self.dls[i].state, State::Run | State::Paused);
            let r = rect(x, y, w, s(if going { 118 } else { 100 }));
            y = r.bottom + s(12);
            if r.bottom < area.top || r.top > area.bottom {
                continue;
            }
            self.card(&c, &r, 0.0);
            let d = &self.dls[i];
            let (state, part, name, info, why) = (d.state, d.part(), d.name(), d.info(), d.why);
            let resumable = d.op.as_ref().is_some_and(engine::dl_can_resume);
            let kind = &CATS[category(&name)];
            c.text(kind.1, &rect(r.left + s(14), r.top + s(12), s(32), s(32)), &self.fonts.icon, kind.2, CENTER);
            let tx = r.left + s(58);
            let title = rect(tx, r.top + s(10), w - s(110), s(22));
            c.text(&name, &title, &self.fonts.bold, k.text, LEFT);
            if state == State::Done {
                self.hits.push((title, Hit::Dl(i, 0)));
            }
            c.text(&info, &rect(tx, r.top + s(32), w - s(110), s(18)), &self.fonts.small, k.dim, LEFT);
            let mut acts: Vec<(&str, &str, u8)> = match state {
                State::Run => vec![("\u{E769}", "Jeda", 1), ("\u{E711}", "Batal", 2)],
                State::Paused => vec![("\u{E768}", "Lanjut", 1), ("\u{E711}", "Batal", 2)],
                State::Done => vec![("\u{E8B7}", "Buka folder", 3), ("\u{E74D}", "Hapus berkas", 6)],
                State::Stopped => vec![],
            };
            if state == State::Stopped && why == engine::DL_HELD {
                acts.push(("\u{EA18}", "Tinjau", 5));
            } else if state == State::Stopped && resumable {
                acts.push(("\u{E768}", "Lanjut", 1));
            }
            let mut ax = tx;
            for (g, label, what) in acts {
                let bw = c.text_width(tr(label), &self.fonts.semi) + s(56);
                self.pill(&c, rect(ax, r.top + s(58), bw, s(32)), g, label, Hit::Dl(i, what), false);
                ax += bw + s(8);
            }
            if !matches!(state, State::Run | State::Paused) {
                self.button(&c, rect(r.right - s(42), r.top + s(10), s(32), s(32)), "\u{E8BB}", Hit::Dl(i, 4), true, Some(k.dim));
            } else {
                let bar = rect(tx, r.bottom - s(16), r.right - tx - s(18), s(4));
                c.fill(&bar, k.hover);
                c.fill(&rect(bar.left, bar.top, ((bar.right - bar.left) as f32 * part) as i32, s(4)), self.ac());
            }
        }
        self.scroll_max = (y + self.scroll + s(20) - area.bottom).max(0);

        // The side bar with the search box and file types stays in place.
        c.fill(&rect(0, area.top, nw, area.bottom - area.top), k.page);
        c.fill(&rect(nw - 1, area.top, 1, area.bottom - area.top), k.hover);
        self.hits.push((rect(0, area.top, nw, area.bottom - area.top), Hit::DlSearch));
        if wide {
            c.text(tr("Unduhan"), &rect(s(22), area.top + s(18), nw - s(40), s(32)), &self.fonts.title, k.text, LEFT);
            let box_ = rect(s(18), area.top + s(62), nw - s(36), s(38));
            c.round(&box_, s(19), op(k.field));
            c.text("\u{E721}", &rect(box_.left + s(8), box_.top, s(24), s(38)), &self.fonts.icon, k.dim, CENTER);
            let (text, color) = if self.dl_filter.is_empty() { (tr("Cari unduhan").to_string(), k.dim) } else { (format!("{}|", self.dl_filter), k.text) };
            c.text(&text, &rect(box_.left + s(38), box_.top, nw - s(84), s(38)), &self.fonts.ui, color, LEFT);
        }
        let top = area.top + if wide { s(114) } else { s(12) };
        let step = ((area.bottom - top) / CATS.len() as i32).clamp(s(24), s(42));
        for (n, cat_) in CATS.iter().enumerate() {
            let hit = Hit::DlCat(n as u8);
            let r = rect(s(8), top + n as i32 * step, nw - s(16), step - s(2));
            let on = n == cat;
            if on || self.glow(hit) > 0.0 {
                c.round(&r, s(8), op(k.hover));
            }
            if on {
                c.fill(&rect(r.left, r.top + s(8), s(3), r.bottom - r.top - s(16)), self.ac());
            }
            c.text(cat_.1, &rect(r.left + s(8), r.top, s(24), r.bottom - r.top), &self.fonts.icon, if on { self.ac() } else { k.dim }, CENTER);
            if wide {
                c.text(tr(cat_.0), &rect(r.left + s(44), r.top, r.right - r.left - s(48), r.bottom - r.top), &self.fonts.bold, k.text, LEFT);
            }
            self.hits.push((r, hit));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berkas_utuh() {
        let f = std::env::temp_dir().join(format!("salys-uji-{}", std::process::id()));
        std::fs::write(&f, [0; 5]).unwrap();
        assert!(complete(&f, 5) && !complete(&f, 6));
        std::fs::remove_file(&f).unwrap();
        assert!(!complete(&f, 5));
    }

    #[test]
    fn kecepatan_asli() {
        let t = Instant::now();
        let at = |ms: u64| t + Duration::from_millis(ms);
        // 2 MB per second, recorded every 500 ms
        let m: VecDeque<_> = (0..=6).map(|i| (at(i * 500), i as i64 * 1_000_000)).collect();
        assert_eq!(rate(&m, at(3000)).round(), 2_000_000.0);
        assert_eq!(rate(&m, at(3400)).round(), 2_000_000.0);
        assert!(rate(&m, at(6000)) < 1_300_000.0);
        assert_eq!(rate(&m, at(9000)), 0.0);
        assert_eq!(rate(&VecDeque::from([(t, 0)]), t), 0.0);
    }

    #[test]
    fn tulisan_ukuran() {
        assert_eq!(size(512.0 * 1024.0), "512 KB");
        assert_eq!(size(12.34 * 1048576.0), "12.3 MB");
        assert_eq!(size(2.5 * 1073741824.0), "2.5 GB");
        assert_eq!(left(75.0), "1 min 15 s");
        assert_eq!(left(3700.0), "1 h 1 min");
    }
}
