//! Starts the service when the user signs in to Windows, through the user's own `Run` key.

use std::{ffi::c_void, io, os::windows::ffi::OsStrExt, path::Path, ptr};

use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR},
    System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    },
};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// The uninstaller removes the same value, see `installer-hooks.nsh`.
const VALUE: &str = "Better Ambience";

pub fn is_enabled() -> bool {
    let (key, value) = (wide(KEY), wide(VALUE));
    // SAFETY: both names end with a zero. Without a buffer, only the existence is checked.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    result == ERROR_SUCCESS
}

pub fn enable(executable: &Path) -> io::Result<()> {
    let (key, value) = (wide(KEY), wide(VALUE));
    // Quotes, because the path can contain spaces.
    let quote = u16::from(b'"');
    let mut command = vec![quote];
    command.extend(executable.as_os_str().encode_wide());
    command.extend([quote, 0]);
    // SAFETY: all texts end with a zero and the size counts the bytes of `command`.
    let result = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            command.as_ptr().cast::<c_void>(),
            size_of_val(command.as_slice()) as u32,
        )
    };
    check(result)
}

pub fn disable() -> io::Result<()> {
    let (key, value) = (wide(KEY), wide(VALUE));
    // SAFETY: both names end with a zero.
    let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
    if result == ERROR_FILE_NOT_FOUND { Ok(()) } else { check(result) }
}

fn check(result: WIN32_ERROR) -> io::Result<()> {
    if result == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(result as i32)) }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
