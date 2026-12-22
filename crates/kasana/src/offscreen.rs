//! A window no one sees, for looking at the app in tests while someone works or plays on the same
//! computer. `KASANA_OFFSCREEN=1280x800` opens the main window at that size, left of every screen,
//! without the focus, a taskbar button or the system's media controls. Only Windows places windows
//! where it is asked to, so the variable does nothing elsewhere.

use std::ffi::c_void;
use std::sync::OnceLock;

use gpui::{Pixels, Size, px};

const VARIABLE: &str = "KASANA_OFFSCREEN";
/// Where the window's top left corner goes, in physical pixels, clear of any row of screens.
#[cfg(windows)]
const CORNER: (i32, i32) = (-12_000, 40);

/// The size asked for, or `None` for a window on the screen as usual.
pub fn size() -> Option<Size<Pixels>> {
    static SIZE: OnceLock<Option<Size<Pixels>>> = OnceLock::new();
    *SIZE.get_or_init(|| {
        let asked = std::env::var(VARIABLE).ok()?;
        cfg!(windows).then(|| parse(&asked)).flatten()
    })
}

fn parse(text: &str) -> Option<Size<Pixels>> {
    let (width, height) = text.split_once('x')?;
    let edge = |text: &str| {
        let edge = text.trim().parse::<u16>().ok()?;
        (edge > 0).then(|| px(f32::from(edge)))
    };
    Some(gpui::size(edge(width)?, edge(height)?))
}

/// Shows the window off the screen, behind every other one, out of the taskbar and never active.
#[cfg(windows)]
pub fn place(handle: *mut c_void, size: Size<Pixels>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, HWND_BOTTOM, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };

    let (left, top) = CORNER;
    // SAFETY: the handle belongs to a window of this thread, which lives as long as the app.
    unsafe {
        let style = GetWindowLongPtrW(handle, GWL_EXSTYLE);
        let style = (style & !(WS_EX_APPWINDOW as isize))
            | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize;
        SetWindowLongPtrW(handle, GWL_EXSTYLE, style);
        SetWindowPos(
            handle,
            HWND_BOTTOM,
            left,
            top,
            f32::from(size.width) as i32,
            f32::from(size.height) as i32,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(not(windows))]
pub fn place(_: *mut c_void, _: Size<Pixels>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_two_whole_numbers() {
        assert_eq!(parse("1280x800"), Some(gpui::size(px(1280.), px(800.))));
        assert_eq!(parse("1280"), None);
        assert_eq!(parse("0x800"), None);
        assert_eq!(parse("wide x tall"), None);
    }
}
