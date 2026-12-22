//! Registers the `kasana://` link scheme for the current Windows user, so the website's
//! "Install in Kasana" button reaches the app. The entry is rewritten only when it is missing or
//! points to another program.

#[cfg(windows)]
pub fn register() {
    use std::os::windows::ffi::OsStrExt as _;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW,
    };

    const ROOT: &str = "Software\\Classes\\kasana";
    const COMMAND: &str = "Software\\Classes\\kasana\\shell\\open\\command";

    let wide = |text: &std::ffi::OsStr| -> Vec<u16> { text.encode_wide().chain(Some(0)).collect() };
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    let mut command = std::ffi::OsString::from("\"");
    command.push(&program);
    command.push("\" \"%1\"");
    let wanted = wide(&command);

    let key = wide(COMMAND.as_ref());
    let mut held = vec![0u16; wanted.len() + 16];
    let mut size = (held.len() * 2) as u32;
    // SAFETY: the key is NUL-terminated and `held` is `size` bytes long.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            std::ptr::null(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            held.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status == 0 {
        let length = (size as usize / 2).min(held.len());
        let held = &held[..length];
        let held = held.split(|unit| *unit == 0).next().unwrap_or_default();
        if held == &wanted[..wanted.len() - 1] {
            return;
        }
    }

    let set = |subkey: &str, name: Option<&str>, text: &[u16]| {
        let subkey = wide(subkey.as_ref());
        let name = name.map(|name| wide(name.as_ref()));
        // SAFETY: every string is NUL-terminated, and the length is the buffer's size in bytes.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr()),
                REG_SZ,
                text.as_ptr().cast(),
                (text.len() * 2) as u32,
            )
        }
    };
    let text = |text: &str| wide(text.as_ref());
    let icon = {
        let mut icon = std::ffi::OsString::from("\"");
        icon.push(&program);
        icon.push("\",0");
        wide(&icon)
    };
    let results = [
        set(ROOT, None, &text("URL:Kasana")),
        set(ROOT, Some("URL Protocol"), &text("")),
        set("Software\\Classes\\kasana\\DefaultIcon", None, &icon),
        set(COMMAND, None, &wanted),
    ];
    if results.iter().any(|status| *status != 0) {
        log::warn!("protocol: cannot register the kasana:// scheme: {results:?}");
    }
}

#[cfg(not(windows))]
pub fn register() {}
