use gpui::{App, Window};
use state::{AppIcon, Kasana};

use crate::app_icons::{AppIcon as Drawing, ICONS};

/// The drawing of the icon with this id, the stock one for an id nobody drew.
pub fn drawing(id: &str) -> &'static Drawing {
    ICONS
        .iter()
        .find(|drawing| drawing.id == id)
        .unwrap_or(&ICONS[0])
}

/// The PNG of the smallest size that is at least `want` pixels, or the largest there is.
pub fn png(drawing: &Drawing, want: u32) -> &'static [u8] {
    drawing
        .sizes
        .iter()
        .find(|(size, _)| *size >= want)
        .or(drawing.sizes.last())
        .map_or(&[], |(_, bytes)| bytes)
}

/// Gives `window` the icon the settings name. Wayland resolves a window's icon through its app id
/// and the desktop file, which no app can change while it runs, so it keeps the installed one.
pub fn apply(window: &Window, icon: AppIcon) {
    #[cfg(windows)]
    if let Some(handle) = hwnd(window) {
        crate::app_icon::select(handle, icon.id());
    }
    #[cfg(target_os = "linux")]
    crate::x11_icon::install(window, icon.id());
    #[cfg(target_os = "macos")]
    crate::dock::set_icon(icon);
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    let _ = (window, icon);
}

/// Follows the setting: a change of icon reaches every open window as it is made.
pub fn install(cx: &mut App) {
    let settings = Kasana::global(cx).settings.clone();
    let mut shown = settings.read(cx).app_icon();
    crate::tray::set_icon(shown.id(), cx);
    cx.observe(&settings, move |settings, cx| {
        let icon = settings.read(cx).app_icon();
        if icon == shown {
            return;
        }
        shown = icon;
        crate::tray::set_icon(icon.id(), cx);
        for handle in cx.windows() {
            handle
                .update(cx, |_, window, _| apply(window, icon))
                .ok();
        }
    })
    .detach();
}

#[cfg(windows)]
fn hwnd(window: &Window) -> Option<*mut std::ffi::c_void> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as *mut std::ffi::c_void),
        _ => None,
    }
}

/// The variant as an `.ico` in the data folder, which is what the taskbar reads for a pinned
/// shortcut. The file holds every size as the PNG it already is.
#[cfg(windows)]
pub fn ico_file(id: &str) -> anyhow::Result<std::path::PathBuf> {
    use anyhow::Context as _;

    let drawing = drawing(id);
    let sizes: Vec<_> = drawing.sizes.iter().filter(|(size, _)| *size <= 256).collect();
    let mut bytes = Vec::new();
    bytes.extend([0, 0, 1, 0]);
    bytes.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (size, png) in &sizes {
        let edge = if *size >= 256 { 0 } else { *size as u8 };
        bytes.extend([edge, edge, 0, 0]);
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(32u16.to_le_bytes());
        bytes.extend((png.len() as u32).to_le_bytes());
        bytes.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in &sizes {
        bytes.extend_from_slice(png);
    }
    let dir = dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("kasana");
    std::fs::create_dir_all(&dir).context("cannot create the data folder")?;
    let path = dir.join(format!("app-icon-{}.ico", drawing.id));
    std::fs::write(&path, bytes).context("cannot save the icon file")?;
    Ok(path)
}
