//! The few registry values the installer touches, all under the current user.

use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kasana";
pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn open(path: &str, access: u32) -> Option<HKEY> {
    let mut key: HKEY = std::ptr::null_mut();
    (unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(path).as_ptr(), 0, access, &mut key) } == 0)
        .then_some(key)
}

pub fn read_string(path: &str, name: &str) -> Option<String> {
    let key = open(path, KEY_READ)?;
    let name = wide(name);
    let mut size = 0u32;
    let mut kind = 0u32;
    let mut value = None;
    unsafe {
        if RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        ) == 0
            && kind == REG_SZ
            && size >= 2
        {
            let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
            if RegQueryValueExW(
                key,
                name.as_ptr(),
                std::ptr::null(),
                &mut kind,
                buffer.as_mut_ptr().cast(),
                &mut size,
            ) == 0
            {
                while buffer.last() == Some(&0) {
                    buffer.pop();
                }
                value = Some(String::from_utf16_lossy(&buffer));
            }
        }
        RegCloseKey(key);
    }
    value
}

fn create(path: &str) -> std::io::Result<HKEY> {
    let mut key: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if status == 0 {
        Ok(key)
    } else {
        Err(std::io::Error::from_raw_os_error(status as i32))
    }
}

pub struct Writer(HKEY);

impl Writer {
    pub fn open(path: &str) -> std::io::Result<Writer> {
        create(path).map(Writer)
    }

    pub fn string(&self, name: &str, value: &str) -> std::io::Result<()> {
        let value = wide(value);
        let status = unsafe {
            RegSetValueExW(
                self.0,
                wide(name).as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(std::io::Error::from_raw_os_error(status as i32))
        }
    }

    pub fn dword(&self, name: &str, value: u32) -> std::io::Result<()> {
        let status = unsafe {
            RegSetValueExW(
                self.0,
                wide(name).as_ptr(),
                0,
                REG_DWORD,
                (&raw const value).cast(),
                4,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(std::io::Error::from_raw_os_error(status as i32))
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}

pub fn delete_tree(path: &str) {
    unsafe {
        RegDeleteTreeW(HKEY_CURRENT_USER, wide(path).as_ptr());
    }
}

pub fn delete_value(path: &str, name: &str) {
    if let Some(key) = open(path, KEY_SET_VALUE) {
        unsafe {
            RegDeleteValueW(key, wide(name).as_ptr());
            RegCloseKey(key);
        }
    }
}
