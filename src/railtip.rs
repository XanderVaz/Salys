//! Name and address of a tab, shown beside the icon-only side bar.
use super::*;
use super::ui::lerp;
use windows::core::PCWSTR;

impl App {
    /// Show, move, or remove the tooltip to match what the cursor is over.
    pub(super) fn rail_tip(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        let side = self.side_w(r.right);
        let id = match self.hover {
            Some(Hit::Tab(id) | Hit::TabClose(id) | Hit::TabAudio(id)) if self.set.side_tabs && side > 0 && side <= self.s(60) => id,
            _ => 0,
        };
        if id == self.tip_for {
            return;
        }
        self.tip_for = id;
        if !self.tip.is_invalid() {
            let _ = unsafe { DestroyWindow(std::mem::take(&mut self.tip)) };
        }
        let Some(i) = self.index(id) else { return };
        let Some(row) = self.hits.iter().find(|h| h.1 == Hit::Tab(id)).map(|h| h.0) else { return };
        let t = &self.tabs[i];
        let title = t.label().to_string();
        let address = if t.page == Page::Web { t.url.clone() } else { String::new() };
        let (w, h) = (self.s(300), self.s(if address.is_empty() { 34 } else { 50 }));
        let mut p = POINT { x: side + self.s(4), y: row.top };
        let _ = unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(self.hwnd, &mut p) };
        let k = self.col();
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        unsafe {
            self.tip = CreateWindowExW(ex, w!("STATIC"), PCWSTR::null(), WS_POPUP, p.x, p.y, w, h, Some(self.hwnd), None, None, None).unwrap_or_default();
            let _ = SetLayeredWindowAttributes(self.tip, COLORREF(0), 250, LWA_ALPHA);
            let _ = ShowWindow(self.tip, SW_SHOWNA);
            let _ = UpdateWindow(self.tip);
            let dc = GetDC(Some(self.tip));
            let buf = Surface::new(dc, w, h);
            {
                let c = Canvas::new(&buf);
                c.fill(&rect(0, 0, w, h), lerp(k.hover, k.dim, 0.35));
                c.fill(&rect(1, 1, w - 2, h - 2), k.bar);
                c.text(&title, &rect(self.s(10), self.s(6), w - self.s(20), self.s(20)), &self.fonts.semi, k.text, LEFT);
                if !address.is_empty() {
                    c.text(&address, &rect(self.s(10), self.s(26), w - self.s(20), self.s(18)), &self.fonts.small, k.dim, LEFT);
                }
            }
            buf.copy_to(dc, 0, 0);
            ReleaseDC(Some(self.tip), dc);
        }
    }
}
