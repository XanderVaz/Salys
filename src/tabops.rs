//! The tab menu actions and page tools that Chrome and Edge have.
use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL};

impl App {
    pub(super) fn new_tab_right(&mut self, id: u64) {
        let Some(at) = self.index(id) else { return };
        let i = self.add_tab("salys://home", "");
        let t = self.tabs.remove(i);
        let to = (at + 1).min(self.tabs.len());
        self.tabs.insert(to, t);
        self.activate(to);
    }

    pub(super) fn reload_tab(&mut self, id: u64) {
        if let Some(v) = self.index(id).and_then(|i| self.tabs[i].view.as_ref()) {
            v.reload();
        }
    }

    /// Close the tabs to the right of `id`. Pinned tabs stay, as do tabs still downloading.
    pub(super) fn close_right(&mut self, id: u64) {
        let Some(at) = self.index(id) else { return };
        let ids: Vec<u64> = self.tabs.iter().skip(at + 1).filter(|t| !t.pinned).map(|t| t.id).collect();
        for other in ids {
            if self.dl_busy(Some(other)) {
                continue;
            }
            if let Some(i) = self.index(other) {
                self.close(i, true);
            }
        }
        if let Some(i) = self.index(id) {
            self.activate(i);
        }
    }

    /// Ctrl+F and Ctrl+S belong to the web engine: give the page the focus and press them for the user.
    pub(super) fn page_key(&mut self, key: u8) {
        let t = &self.tabs[self.active];
        let Some(v) = t.view.as_ref().filter(|_| t.page == Page::Web) else { return };
        v.focus();
        let ev = |vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        };
        let k = VIRTUAL_KEY(key as u16);
        let keys = [ev(VK_CONTROL, KEYBD_EVENT_FLAGS(0)), ev(k, KEYBD_EVENT_FLAGS(0)), ev(k, KEYEVENTF_KEYUP), ev(VK_CONTROL, KEYEVENTF_KEYUP)];
        unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    }

    pub(super) fn dev_tools(&self) {
        let t = &self.tabs[self.active];
        if let Some(v) = t.view.as_ref().filter(|_| t.page == Page::Web) {
            v.dev_tools();
        }
    }
}
