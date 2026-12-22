//! English or Russian, by the language of Windows.

use std::sync::OnceLock;

pub fn russian() -> bool {
    static RUSSIAN: OnceLock<bool> = OnceLock::new();
    *RUSSIAN.get_or_init(|| {
        let mut buffer = [0u16; 85];
        let length = unsafe {
            windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        };
        length > 0
            && String::from_utf16_lossy(&buffer[..(length as usize).saturating_sub(1)])
                .to_ascii_lowercase()
                .starts_with("ru")
    })
}

pub fn tr(english: &'static str, russian_text: &'static str) -> &'static str {
    if russian() { russian_text } else { english }
}
