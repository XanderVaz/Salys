//! Extra windows, tearing tabs off, split view, several Google accounts, and keeping windows that share one
//! data folder in step with each other.
use super::*;
use crate::store::{self, Bookmark, Settings, Visit};

const SPLIT_HOME: &str = "https://www.google.com/";
/// Files another window of the same profile may rewrite.
const SHARED: [&str; 5] = ["bookmark.json", "riwayat.json", "pengaturan.json", "akun.json", "akun-token"];

impl App {
    // ---- windows ----

    /// Open one more window: its own process, sharing this profile's data.
    pub(super) fn new_window(&mut self, url: Option<String>) {
        let mode = if self.private { "--private" } else { "--window" };
        let profile = self.current_profile();
        let r = std::env::current_exe().and_then(|e| {
            let mut cmd = std::process::Command::new(e);
            cmd.arg(mode).arg(format!("--profile={profile}"));
            let mut p = POINT::default();
            if unsafe { GetCursorPos(&mut p) }.is_ok() {
                cmd.arg(format!("--at={},{}", p.x, p.y));
            }
            if let Some(u) = url {
                cmd.arg(u);
            }
            cmd.spawn()
        });
        if let Err(e) = r {
            self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Jendela baru gagal dibuka."))));
        }
    }

    /// A link opened in a private window.
    pub(super) fn private_window(&mut self, url: String) {
        let was = std::mem::replace(&mut self.private, true);
        self.new_window(Some(url));
        self.private = was;
    }

    /// Move a tab into a window of its own. The page is loaded again there.
    pub(super) fn detach(&mut self, id: u64) {
        let Some(i) = self.index(id) else { return };
        if self.tabs.len() < 2 || self.tabs[i].burn.is_some() || self.dl_busy(Some(id)) {
            return;
        }
        let t = &self.tabs[i];
        let url = t.page.info().map_or(t.url.clone(), |p| p.1.into());
        self.new_window((t.page != Page::Home).then_some(url));
        self.close(i, false);
        self.activate(self.active);
    }

    /// Reload what another window has written since we last looked.
    pub(super) fn refresh_shared(&mut self) {
        if self.private {
            return;
        }
        let mut changed = [false; 5];
        for (n, name) in SHARED.iter().enumerate() {
            let at = std::fs::metadata(self.dir.join(name)).and_then(|m| m.modified()).ok();
            changed[n] = self.seen_files[n] != at;
            self.seen_files[n] = at;
        }
        if changed[0] {
            if let Some(v) = store::load::<Vec<Bookmark>>(&self.dir, "bookmark.json") {
                self.marks = v;
            }
        }
        if changed[1] {
            if let Some(v) = store::load::<Vec<Visit>>(&self.dir, "riwayat.json") {
                // Without unsaved visits the file wins, so that clearing the history reaches every window.
                self.history = if self.history_dirty { sync::merge_history(v, &self.history) } else { v };
            }
        }
        if changed[2] {
            if let Some(mut v) = store::load::<Settings>(&self.dir, "pengaturan.json") {
                v.welcomed = true;
                if serde_json::to_string(&v).ok() != serde_json::to_string(&self.set).ok() {
                    self.use_settings(v);
                }
            }
        }
        if changed[3] || changed[4] {
            self.load_account();
            self.load_sync();
        }
    }

    /// Before an update: every other Salys window has to let go of the program file.
    pub(super) fn close_other_windows(&self) {
        let mut after = None;
        while let Ok(w) = unsafe { FindWindowExW(None, after, windows::core::w!("SalysJendela"), windows::core::PCWSTR::null()) } {
            after = Some(w);
            if w != self.hwnd {
                let _ = unsafe { PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            }
        }
    }

    // ---- Google accounts ----

    /// Each account lives in its own profile: separate cookies, bookmarks, history, and sync.
    pub(super) fn add_account(&mut self) {
        let taken = store::profiles();
        let name = (2..).map(|n| format!("cuenta-{n}")).find(|n| !taken.contains(n)).unwrap_or_default();
        let r = std::env::current_exe()
            .and_then(|e| std::process::Command::new(e).arg(format!("--profile={name}")).arg("--signin").spawn());
        if let Err(e) = r {
            self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Jendela baru gagal dibuka."))));
        }
    }

    // ---- split view ----

    /// The split pair, when the active tab belongs to it and both tabs still exist.
    pub(super) fn split_pair(&self) -> Option<(usize, usize)> {
        let (a, b) = self.split?;
        let (a, b) = (self.index(a)?, self.index(b)?);
        (self.active == a || self.active == b).then_some((a, b))
    }

    /// The pair as it is on screen: both sides must be web pages.
    pub(super) fn panes(&self) -> Option<(usize, usize)> {
        let ok = |i: usize| self.tabs[i].page == Page::Web && self.tabs[i].err.is_none();
        self.split_pair().filter(|(a, b)| ok(*a) && ok(*b) && !self.page_full)
    }

    pub(super) fn pane_rects(&self) -> (RECT, RECT) {
        let r = self.web_rect();
        let m = self.s(4);
        let mid = (r.left + r.right) / 2;
        (
            RECT { left: r.left + m, top: r.top + m, right: mid - m / 2, bottom: r.bottom - m },
            RECT { left: mid + m / 2, top: r.top + m, right: r.right - m, bottom: r.bottom - m },
        )
    }

    /// Show the active tab beside `with`, or beside another web tab (a new one when there is none).
    pub(super) fn split_with(&mut self, with: Option<u64>) {
        let left = self.tabs[self.active].id;
        if self.tabs[self.active].page != Page::Web {
            self.navigate(SPLIT_HOME);
        }
        let right = with
            .filter(|id| *id != left && self.index(*id).is_some())
            .or_else(|| self.tabs.iter().find(|t| t.id != left && t.page == Page::Web).map(|t| t.id))
            .unwrap_or_else(|| {
                let i = self.add_tab(SPLIT_HOME, "");
                self.tabs[i].id
            });
        if let Some(i) = self.index(right) {
            if self.tabs[i].page != Page::Web {
                (self.tabs[i].page, self.tabs[i].url) = (Page::Web, SPLIT_HOME.into());
            }
            // The two tabs sit side by side in the tab bar too.
            let t = self.tabs.remove(i);
            let at = self.tabs.iter().position(|t| t.id == left).map_or(0, |i| i + 1);
            self.tabs.insert(at, t);
        }
        self.active = self.index(left).unwrap_or(0);
        self.split = Some((left, right));
        self.focus_content();
    }

    pub(super) fn split_toggle(&mut self) {
        if self.split_pair().is_some() {
            self.split = None;
            self.focus_content();
        } else {
            self.split_with(None);
        }
    }

    pub(super) fn split_swap(&mut self) {
        self.split = self.split.map(|(a, b)| (b, a));
        self.sync();
    }

    /// The user clicked inside the other side: the address bar and buttons now belong to it.
    pub(super) fn pane_focus(&mut self, id: u64) {
        let Some((a, b)) = self.panes() else { return };
        let Some(i) = self.index(id).filter(|i| (*i == a || *i == b) && *i != self.active) else { return };
        self.active = i;
        self.typed = false;
        self.hide_suggest();
        self.sync();
    }

    /// The strip around the two pages, with a frame on the active side.
    pub(super) fn paint_split(&self, dc: HDC) {
        if self.panes().is_none() {
            return;
        }
        let area = self.web_rect();
        let (w, h) = (area.right - area.left, area.bottom - area.top);
        if w <= 0 || h <= 0 {
            return;
        }
        let buf = Surface::new(dc, w, h);
        {
            let c = Canvas::new(&buf);
            c.fill(&rect(0, 0, w, h), self.col().bar);
            let (l, r) = self.pane_rects();
            let left_on = self.split.is_some_and(|s| s.0 == self.tabs[self.active].id);
            let p = if left_on { l } else { r };
            let d = self.s(2);
            let frame = rect(p.left - area.left - d, p.top - area.top - d, p.right - p.left + 2 * d, p.bottom - p.top + 2 * d);
            c.fill(&frame, self.ac());
        }
        buf.copy_to(dc, area.left, area.top);
    }
}
