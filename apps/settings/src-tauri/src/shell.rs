//! Opens web pages and folders the way Windows does.

use std::{ffi::OsStr, os::windows::ffi::OsStrExt, ptr};

use windows_sys::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::w,
};

/// Opens the browser for an address and the Explorer for a folder. It would start a program as
/// well, so the caller makes sure what the target is.
pub fn open(target: impl AsRef<OsStr>) -> bool {
    let target: Vec<u16> = target.as_ref().encode_wide().chain([0]).collect();
    // SAFETY: both texts end with a zero and outlive the call.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            w!("open"),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Windows reports failures as small numbers.
    result as usize > 32
}
