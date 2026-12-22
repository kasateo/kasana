use std::ffi::c_void;

use anyhow::{Context as _, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, SM_CXICON,
    SM_CXSMICON, SM_CYICON, SM_CYSMICON, SendMessageW, WM_DPICHANGED, WM_NCDESTROY, WM_SETICON,
    WM_SETTINGCHANGE,
};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::SHStrDupW;
use windows::core::{GUID, PCWSTR};

const SUBCLASS: usize = 0x736f_6963;
/// GPUI and winresource use the first icon group in the executable.
const RESOURCE: PCWSTR = PCWSTR(1 as _);

/// Owns the small and large icons for one window until replacement or window destruction.
#[derive(Default)]
struct Icons {
    /// The id of the icon the settings chose. The stock one comes from the executable's
    /// resources and every other one from its own PNGs.
    variant: &'static str,
    small: Option<HICON>,
    large: Option<HICON>,
}

impl Icons {
    fn refresh(&mut self, hwnd: HWND, dpi: u32) {
        if let Err(error) = self.replace(hwnd, dpi) {
            log::warn!("icon: cannot set the window icons: {error:#}");
        }
    }

    /// Loads owned handles because shared icon caching ignores the requested size.
    /// Failed loads leave the current pair in place.
    fn replace(&mut self, hwnd: HWND, dpi: u32) -> Result<()> {
        let mut next = Self {
            variant: self.variant,
            ..Self::default()
        };
        unsafe {
            if self.variant != "kasateo" {
                let drawing = crate::icon_choice::drawing(self.variant);
                let small = from_png(drawing, GetSystemMetricsForDpi(SM_CXSMICON, dpi))?;
                let large = from_png(drawing, GetSystemMetricsForDpi(SM_CXICON, dpi))?;
                for (kind, icon) in [(ICON_SMALL, small), (ICON_BIG, large)] {
                    SendMessageW(
                        hwnd,
                        WM_SETICON,
                        Some(WPARAM(kind as usize)),
                        Some(LPARAM(icon.0 as isize)),
                    );
                }
                next.small = Some(small);
                next.large = Some(large);
                *self = next;
                return Ok(());
            }
            let module = GetModuleHandleW(None).context("cannot find the executable resources")?;
            let small = LoadImageW(
                Some(module.into()),
                RESOURCE,
                IMAGE_ICON,
                GetSystemMetricsForDpi(SM_CXSMICON, dpi),
                GetSystemMetricsForDpi(SM_CYSMICON, dpi),
                LR_DEFAULTCOLOR,
            )
            .context("cannot load the small icon")?;
            next.small = Some(HICON(small.0));
            let large = LoadImageW(
                Some(module.into()),
                RESOURCE,
                IMAGE_ICON,
                GetSystemMetricsForDpi(SM_CXICON, dpi),
                GetSystemMetricsForDpi(SM_CYICON, dpi),
                LR_DEFAULTCOLOR,
            )
            .context("cannot load the large icon")?;
            next.large = Some(HICON(large.0));
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_SMALL as usize)),
                Some(LPARAM(small.0 as isize)),
            );
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(large.0 as isize)),
            );
        }
        *self = next;
        Ok(())
    }
}

const APP_USER_MODEL: GUID = GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3);

/// Tells the shell which icon the window's taskbar button stands for, so a button pinned while
/// this icon is chosen keeps it. A pin otherwise takes the executable's own icon. The shell
/// wants the three relaunch properties together.
fn relaunch(hwnd: HWND, variant: &str) -> Result<()> {
    let exe = std::env::current_exe().context("cannot find the executable")?;
    let icon = match variant {
        "kasateo" => format!("{},0", exe.display()),
        other => format!(
            "{},0",
            crate::icon_choice::ico_file(other)?.display()
        ),
    };
    let store: IPropertyStore =
        unsafe { SHGetPropertyStoreForWindow(hwnd) }.context("cannot open the window's properties")?;
    for (pid, text) in [
        (2, format!("\"{}\"", exe.display())),
        (3, icon),
        (4, "Kasana".to_owned()),
    ] {
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let string = unsafe { SHStrDupW(PCWSTR(wide.as_ptr())) }.context("cannot copy a string")?;
        let value = PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                    vt: VT_LPWSTR,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: PROPVARIANT_0_0_0 { pwszVal: string },
                }),
            },
        };
        let key = PROPERTYKEY {
            fmtid: APP_USER_MODEL,
            pid,
        };
        unsafe { store.SetValue(&key, &value) }.context("cannot set a relaunch property")?;
    }
    unsafe { store.Commit() }.context("cannot save the relaunch properties")
}

/// An icon `edge` pixels across from the variant's PNG of the nearest size above it.
fn from_png(drawing: &crate::app_icons::AppIcon, edge: i32) -> Result<HICON> {
    let png = crate::icon_choice::png(drawing, edge as u32);
    unsafe { CreateIconFromResourceEx(png, true, 0x0003_0000, edge, edge, LR_DEFAULTCOLOR) }
        .context("cannot make an icon from its image")
}

impl Drop for Icons {
    fn drop(&mut self) {
        for icon in [self.small.take(), self.large.take()].into_iter().flatten() {
            let _ = unsafe { DestroyIcon(icon) };
        }
    }
}

/// Gives the window separate small and large icons and reloads them when its DPI changes.
pub fn install(handle: *mut c_void, variant: &'static str) {
    let hwnd = HWND(handle);
    let data = Box::into_raw(Box::new(Icons {
        variant,
        ..Icons::default()
    }));
    unsafe {
        if !SetWindowSubclass(hwnd, Some(subclass), SUBCLASS, data as usize).as_bool() {
            drop(Box::from_raw(data));
            log::warn!("icon: cannot listen for display scale changes");
            return;
        }
        (*data).refresh(hwnd, GetDpiForWindow(hwnd));
    }
    if let Err(error) = relaunch(hwnd, variant) {
        log::warn!("icon: cannot set the pinned icon: {error:#}");
    }
}

/// Switches a window that `install` already looked after to the icon with this id.
pub fn select(handle: *mut c_void, variant: &'static str) {
    let hwnd = HWND(handle);
    let mut data = 0usize;
    unsafe {
        if GetWindowSubclass(hwnd, Some(subclass), SUBCLASS, Some(&mut data)).as_bool() {
            let icons = &mut *(data as *mut Icons);
            icons.variant = variant;
            icons.refresh(hwnd, GetDpiForWindow(hwnd));
        }
    }
    if let Err(error) = relaunch(hwnd, variant) {
        log::warn!("icon: cannot set the pinned icon: {error:#}");
    }
}

/// Tracks monitor and system metric changes without taking over GPUI's window procedure.
unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        match message {
            WM_DPICHANGED => (*(data as *mut Icons)).refresh(hwnd, (wparam.0 & 0xffff) as u32),
            WM_SETTINGCHANGE => (*(data as *mut Icons)).refresh(hwnd, GetDpiForWindow(hwnd)),
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS);
                let result = DefSubclassProc(hwnd, message, wparam, lparam);
                drop(Box::from_raw(data as *mut Icons));
                return result;
            }
            _ => {}
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }
}
