//! A link dragged onto the tab bar or toolbar opens in a new tab at that spot.
use super::*;
use windows::core::{implement, Ref};
use windows::Win32::Foundation::POINTL;
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_NONE};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;

thread_local! {
    /// Where links may be dropped: above this height, or left of this width (side tabs). Client pixels.
    pub(super) static ZONE: std::cell::Cell<(i32, i32)> = const { std::cell::Cell::new((0, 0)) };
}

#[implement(IDropTarget)]
struct LinkDrop {
    hwnd: HWND,
    /// Set on entry: the drag carries a web address.
    url: std::cell::RefCell<Option<String>>,
}

/// The web address in a drag, if it holds one.
fn web_address(data: &IDataObject) -> Option<String> {
    let named = unsafe { RegisterClipboardFormatW(w!("UniformResourceLocatorW")) } as u16;
    const CF_UNICODETEXT: u16 = 13;
    [named, CF_UNICODETEXT].into_iter().find_map(|cf| unsafe {
        let f = FORMATETC { cfFormat: cf, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        let mut m = data.GetData(&f).ok()?;
        let h = m.u.hGlobal;
        let len = GlobalSize(h) / 2;
        let p = GlobalLock(h) as *const u16;
        let text = (!p.is_null()).then(|| {
            let all = std::slice::from_raw_parts(p, len);
            String::from_utf16_lossy(&all[..all.iter().position(|c| *c == 0).unwrap_or(len)])
        });
        let _ = GlobalUnlock(h);
        ReleaseStgMedium(&mut m);
        let text = text?.trim().to_string();
        let lower = text.to_ascii_lowercase();
        ((lower.starts_with("http://") || lower.starts_with("https://")) && !text.contains(char::is_whitespace) && text.len() < 4000).then_some(text)
    })
}

impl LinkDrop {
    fn over(&self, pt: &POINTL, effect: *mut DROPEFFECT) {
        let mut p = POINT { x: pt.x, y: pt.y };
        let _ = unsafe { ScreenToClient(self.hwnd, &mut p) };
        let (top, side) = ZONE.get();
        let ok = self.url.borrow().is_some() && (p.y < top || p.x < side);
        unsafe {
            let allowed = *effect;
            *effect = if !ok {
                DROPEFFECT_NONE
            } else if allowed.0 & DROPEFFECT_COPY.0 != 0 {
                DROPEFFECT_COPY
            } else {
                DROPEFFECT_LINK
            };
        }
        post(Ev::DropHint((ok && p.y < top).then_some(pt.x)));
    }
}

impl IDropTarget_Impl for LinkDrop_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        *self.url.borrow_mut() = data.as_ref().and_then(web_address);
        self.over(pt, effect);
        Ok(())
    }
    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        self.over(pt, effect);
        Ok(())
    }
    fn DragLeave(&self) -> windows::core::Result<()> {
        post(Ev::DropHint(None));
        Ok(())
    }
    fn Drop(&self, _data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        self.over(pt, effect);
        post(Ev::DropHint(None));
        if unsafe { *effect } != DROPEFFECT_NONE {
            if let Some(u) = self.url.borrow_mut().take() {
                post(Ev::Join(pt.x, u));
            }
        }
        Ok(())
    }
}

impl App {
    pub(super) fn accept_links(&self) {
        let target: IDropTarget = LinkDrop { hwnd: self.hwnd, url: Default::default() }.into();
        unsafe {
            let _ = OleInitialize(None);
            let _ = RegisterDragDrop(self.hwnd, &target);
        }
    }
}
