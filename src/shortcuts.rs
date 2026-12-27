//! The shortcuts of the new tab page. They are a list of their own, apart from the bookmarks; being part of the
//! settings, they are saved, shared between windows, and synced with them.
use super::*;

/// As in Chrome.
pub const MAX_SHORTCUTS: usize = 10;

impl App {
    pub(super) fn open_shortcut(&mut self, i: usize, new_tab: bool) {
        let Some(url) = self.set.shortcuts.get(i).map(|b| b.url.clone()) else { return };
        if new_tab {
            self.open_new(&url);
        } else {
            self.navigate(&url);
        }
    }

    pub(super) fn add_shortcut(&mut self) {
        if self.set.shortcuts.len() >= MAX_SHORTCUTS {
            self.modals.push(Modal::Msg(trf("Sudah ada {} pintasan. Hapus satu dulu.", &[&MAX_SHORTCUTS])));
        } else {
            self.open_shortcut_dialog(None);
        }
    }

    pub(super) fn remove_shortcut(&mut self, i: usize) {
        if i < self.set.shortcuts.len() {
            self.set.shortcuts.remove(i);
            self.save_settings();
        }
    }
}
