//! Dragging a tab: it follows the cursor inside the tab bar; outside, a preview floats along and can be dropped
//! into another window of the same profile, or anywhere else to get a window of its own.
use super::*;
use std::hash::{Hash, Hasher};
use windows::core::PCWSTR;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;

pub const WM_TAB_OVER: u32 = WM_APP + 40;
/// `dwData` of the message that hands a tab to another window.
pub const JOIN_ID: usize = 0x53414c54;

pub(super) struct TabDrag {
    pub id: u64,
    pub start: (i32, i32),
    /// Cursor position inside the tab when it was pressed.
    grab: i32,
    pub x: i32,
    pub moved: bool,
    pub out: bool,
    ghost: HWND,
    target: HWND,
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

impl App {
    /// Marks the windows that may exchange tabs: same data folder, and private only with private.
    fn join_tag(&self) -> HSTRING {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (&self.dir, self.private).hash(&mut h);
        HSTRING::from(format!("SalysJoin-{:016x}", h.finish()))
    }

    pub(super) fn mark_joinable(&self) {
        let _ = unsafe { SetPropW(self.hwnd, &self.join_tag(), Some(HANDLE(1 as _))) };
    }

    pub(super) fn tab_press(&mut self, id: u64, x: i32, y: i32, left: i32) {
        if !self.set.side_tabs {
            self.tabdrag = Some(TabDrag { id, start: (x, y), grab: x - left, x, moved: false, out: false, ghost: HWND::default(), target: HWND::default() });
        }
    }

    /// Where the dragged tab is painted: its left edge, or None while it is outside the bar.
    pub(super) fn floating_tab(&self) -> Option<(u64, Option<i32>)> {
        let d = self.tabdrag.as_ref().filter(|d| d.moved)?;
        Some((d.id, (!d.out).then_some(d.x - d.grab)))
    }

    /// The window of this profile whose tab bar is under the cursor.
    fn window_under(&self, p: POINT) -> Option<HWND> {
        unsafe {
            let w = GetAncestor(WindowFromPoint(p), GA_ROOT);
            if w.is_invalid() || w == self.hwnd || GetPropW(w, &self.join_tag()).is_invalid() {
                return None;
            }
            let mut r = RECT::default();
            let _ = GetWindowRect(w, &mut r);
            (p.y - r.top < self.s(64)).then_some(w)
        }
    }

    fn tell(w: HWND, x: i32, on: bool) {
        if !w.is_invalid() {
            let _ = unsafe { PostMessageW(Some(w), WM_TAB_OVER, WPARAM(x as isize as usize), LPARAM(on as isize)) };
        }
    }

    /// Follow the mouse. True when the tab bar must be painted again.
    pub(super) fn tab_move(&mut self, x: i32, y: i32) -> bool {
        let (edge, w, bottom) = (self.s(30), self.client_w(), self.chrome_h());
        let far = self.s(6);
        let Some(d) = self.tabdrag.as_mut() else { return false };
        if !d.moved && (x - d.start.0).abs() < far && (y - d.start.1).abs() < far {
            return false;
        }
        (d.moved, d.x) = (true, x);
        d.out = y > bottom + edge || y < -edge || x < -edge || x > w + edge;
        let (id, out) = (d.id, d.out);
        if out {
            self.tab_ghost(id);
        } else {
            self.drop_ghost();
            // Change places with the neighbor once the cursor passes it.
            let to = ((x - self.s(10)) / self.tab_w.max(1)).clamp(0, self.tabs.len() as i32 - 1) as usize;
            if let Some(from) = self.index(id).filter(|f| *f != to) {
                let t = self.tabs.remove(from);
                self.tabs.insert(to, t);
                self.active = to;
            }
        }
        true
    }

    /// The preview card under the cursor. Clicks and window lookups pass through it.
    fn tab_ghost(&mut self, id: u64) {
        let p = cursor();
        let target = self.window_under(p).unwrap_or_default();
        let (cw, ch) = (self.s(240), self.s(132));
        let Some(i) = self.index(id) else { return };
        let title = self.tabs[i].label().to_string();
        let k = self.col();
        let Some(d) = self.tabdrag.as_mut() else { return };
        if d.target != target {
            Self::tell(d.target, 0, false);
            d.target = target;
        }
        Self::tell(target, p.x, true);
        // Over another tab bar the card shrinks to a single tab.
        let h = if target.is_invalid() { ch } else { ch / 4 };
        let fresh = d.ghost.is_invalid();
        if fresh {
            let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            d.ghost = unsafe { CreateWindowExW(ex, w!("STATIC"), PCWSTR::null(), WS_POPUP, p.x, p.y, cw, ch, Some(self.hwnd), None, None, None) }.unwrap_or_default();
            let _ = unsafe { SetLayeredWindowAttributes(d.ghost, COLORREF(0), 225, LWA_ALPHA) };
        }
        let ghost = d.ghost;
        unsafe {
            let _ = SetWindowPos(ghost, Some(HWND_TOPMOST), p.x - cw / 3, p.y - self.s(14), cw, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = UpdateWindow(ghost);
            let dc = GetDC(Some(ghost));
            let buf = Surface::new(dc, cw, ch);
            {
                let c = Canvas::new(&buf);
                c.fill(&rect(0, 0, cw, ch), k.frame);
                c.fill(&rect(0, self.s(33), cw, ch), k.bar);
                c.round(&rect(self.s(8), self.s(4), cw - self.s(16), self.s(40)), self.s(10), 0xff00_0000 | k.bar);
                c.text(&title, &rect(self.s(20), self.s(4), cw - self.s(40), self.s(30)), &self.fonts.ui, k.text, LEFT);
                c.logo(cw / 2 - self.s(20), self.s(62), self.s(40));
            }
            buf.copy_to(dc, 0, 0);
            ReleaseDC(Some(ghost), dc);
        }
    }

    fn drop_ghost(&mut self) {
        if let Some(d) = self.tabdrag.as_mut() {
            Self::tell(std::mem::take(&mut d.target), 0, false);
            let g = std::mem::take(&mut d.ghost);
            if !g.is_invalid() {
                let _ = unsafe { DestroyWindow(g) };
            }
        }
    }

    pub(super) fn tab_cancel(&mut self) {
        self.drop_ghost();
        self.tabdrag = None;
    }

    /// The button was released. True when this was a drag (and no click).
    pub(super) fn tab_release(&mut self) -> bool {
        self.drop_ghost();
        let Some(d) = self.tabdrag.take().filter(|d| d.moved) else { return false };
        if !d.out {
            self.reorder();
            self.save_all();
            return true;
        }
        let Some(i) = self.index(d.id) else { return true };
        if self.tabs[i].burn.is_some() || self.dl_busy(Some(d.id)) {
            return true;
        }
        let p = cursor();
        if let Some(w) = self.window_under(p) {
            let t = &self.tabs[i];
            let url = t.page.info().map_or(t.url.clone(), |p| p.1.into());
            let text = format!("{}\n{url}", p.x);
            let data = COPYDATASTRUCT { dwData: JOIN_ID, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
            let taken = unsafe {
                let _ = SetForegroundWindow(w);
                SendMessageW(w, WM_COPYDATA, None, Some(LPARAM(&data as *const _ as isize))).0 == 1
            };
            if taken {
                if self.tabs.len() == 1 {
                    // The window is now empty: close it, without keeping the moved page in its session.
                    self.add_tab("salys://home", "");
                    self.close(i, true);
                    self.quit();
                } else {
                    self.close(i, true);
                    self.activate(self.active);
                }
            }
        } else {
            self.detach(d.id);
        }
        true
    }

    /// Another window is dragging a tab over this one.
    pub(super) fn drop_hint(&mut self, screen_x: Option<i32>) {
        self.drop_at = screen_x.map(|x| {
            let mut p = POINT { x, y: 0 };
            let _ = unsafe { ScreenToClient(self.hwnd, &mut p) };
            let w = self.tab_w.max(1);
            ((p.x - self.s(10) + w / 2) / w).clamp(0, self.tabs.len() as i32) as usize
        });
    }

    /// A tab arrives from another window.
    pub(super) fn join(&mut self, screen_x: i32, url: &str) {
        self.drop_hint(Some(screen_x));
        // With side tabs a horizontal position says nothing: the tab goes to the end.
        let at = self.drop_at.take().filter(|_| !self.set.side_tabs).unwrap_or(self.tabs.len());
        let i = self.add_tab(url, "");
        let t = self.tabs.remove(i);
        let at = at.min(self.tabs.len());
        self.tabs.insert(at, t);
        self.activate(at);
        self.reorder();
    }
}
