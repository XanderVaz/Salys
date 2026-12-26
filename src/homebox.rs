//! The search box of the new tab page. While it is being typed in, the one address input box moves into it, so
//! that suggestions, selection, paste, and Enter work exactly as in the address bar.
use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_LWIN};

impl App {
    /// Where the box is on screen (window coordinates), as last painted.
    pub(super) fn home_rect(&self) -> Option<RECT> {
        self.hits.iter().find(|h| h.1 == Hit::HomeSearch).map(|h| h.0)
    }

    pub(super) fn in_home_box(&self) -> bool {
        self.home_typing && self.tabs[self.active].page == Page::Home
    }

    /// Put the input box over the text area of the search box.
    pub(super) fn place_home_edit(&self) {
        let Some(b) = self.home_rect() else { return };
        let h = self.s(19);
        // Room for "+" on the left, and for the microphone, Lens, and AI mode on the right.
        let right = self.s(if b.right - b.left >= self.s(480) { 226 } else { 100 });
        unsafe {
            let _ = SetWindowPos(self.edit, None, b.left + self.s(56), b.top + (b.bottom - b.top - h) / 2, (b.right - b.left - self.s(56) - right).max(self.s(40)), h, SWP_NOZORDER | SWP_NOACTIVATE);
            let _ = ShowWindow(self.edit, SW_SHOWNA);
        }
    }

    /// Clicked in the box: the cursor goes there.
    pub(super) fn focus_home(&mut self) {
        if !self.home_typing {
            self.home_typing = true;
            self.set_edit("");
            self.typed = false;
        }
        self.sync();
        let _ = unsafe { SetFocus(Some(self.edit)) };
    }

    pub(super) fn leave_home_box(&mut self) {
        if std::mem::take(&mut self.home_typing) {
            self.set_edit("");
            self.typed = false;
            self.sync();
        }
    }

    /// "AI mode": ask Google's, with what has been typed.
    pub(super) fn ai_mode(&mut self) {
        let q = if self.home_typing { self.edit_text() } else { String::new() };
        let mut url = String::from("https://www.google.com/search?udm=50");
        if !q.trim().is_empty() {
            url = format!("{url}&q={}", crate::store::encode_query(q.trim()));
        }
        self.navigate(&url);
    }

    /// The microphone starts Windows voice typing (Win+H) in the box.
    pub(super) fn dictate(&mut self) {
        self.focus_home();
        let key = |vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        };
        let h = VIRTUAL_KEY(b'H' as u16);
        let keys = [key(VK_LWIN, KEYBD_EVENT_FLAGS(0)), key(h, KEYBD_EVENT_FLAGS(0)), key(h, KEYEVENTF_KEYUP), key(VK_LWIN, KEYEVENTF_KEYUP)];
        unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    }
}
