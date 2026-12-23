//! Opens a web page in the user's browser.

use std::{io, ptr};

use ambience_core::preset;
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

pub fn open(link: &str) -> io::Result<()> {
    if !preset::is_web_link(link) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, link) = (wide("open"), wide(link));
    // SAFETY: both texts end with a zero, and the other pointers may be null.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            link.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Windows returns a number above 32 for success.
    if result as usize > 32 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
