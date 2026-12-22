//! The fonts and icons of the installer window, compiled in.

use std::borrow::Cow;

use anyhow::Result;
use gpui::{App, AssetSource, SharedString};

macro_rules! file {
    ($name:literal, $path:literal) => {
        ($name, include_bytes!(concat!("../../../assets/", $path)))
    };
}

const FONTS: [(&str, &[u8]); 4] = [
    file!("Inter-Regular", "fonts/Inter-Regular.ttf"),
    file!("Inter-Medium", "fonts/Inter-Medium.ttf"),
    file!("Inter-SemiBold", "fonts/Inter-SemiBold.ttf"),
    file!("Inter-Bold", "fonts/Inter-Bold.ttf"),
];

const FILES: [(&str, &[u8]); 4] = [
    file!("logo.png", "app-icons/kasateo/icon-256.png"),
    file!("close.svg", "icons/lucide/x.svg"),
    file!("minus.svg", "icons/lucide/minus.svg"),
    file!("check.svg", "icons/lucide/check.svg"),
];

pub struct Assets;

impl Assets {
    pub fn load_fonts(cx: &App) -> Result<()> {
        cx.text_system()
            .add_fonts(FONTS.map(|(_, bytes)| Cow::Borrowed(bytes)).to_vec())
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
