//! Keeps the telemetry passphrase encrypted with the Windows Data Protection API, so only the
//! same Windows user can read it.

use std::{fs, io};

use crate::{paths, store};

pub const MAX_LENGTH: usize = 128;

/// Trims the text and checks it against the rules of the game: up to 128 printable ASCII
/// characters. Returns `None` for text that can't be a passphrase.
pub fn parse(text: &str) -> Option<&str> {
    let text = text.trim();
    let valid = !text.is_empty()
        && text.len() <= MAX_LENGTH
        && text.bytes().all(|byte| (0x20..0x7f).contains(&byte));
    valid.then_some(text)
}

pub fn save(passphrase: &str) -> io::Result<()> {
    store::write(&paths::passphrase_file(), &dpapi::protect(passphrase.as_bytes())?)
}

/// Returns `None` when no passphrase is stored.
pub fn load() -> io::Result<Option<String>> {
    let bytes = match fs::read(paths::passphrase_file()) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    String::from_utf8(dpapi::unprotect(&bytes)?)
        .map(Some)
        .map_err(|_| io::ErrorKind::InvalidData.into())
}

pub fn is_stored() -> bool {
    paths::passphrase_file().is_file()
}

pub fn clear() -> io::Result<()> {
    match fs::remove_file(paths::passphrase_file()) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(windows)]
mod dpapi {
    use std::{io, ptr, slice};

    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    };

    pub fn protect(data: &[u8]) -> io::Result<Vec<u8>> {
        convert(data, |input, output| {
            // SAFETY: both blobs are valid for the call and the optional pointers may be null.
            unsafe {
                CryptProtectData(
                    input,
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    output,
                )
            }
        })
    }

    pub fn unprotect(data: &[u8]) -> io::Result<Vec<u8>> {
        convert(data, |input, output| {
            // SAFETY: both blobs are valid for the call and the optional pointers may be null.
            unsafe {
                CryptUnprotectData(
                    input,
                    ptr::null_mut(),
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    output,
                )
            }
        })
    }

    fn convert(
        data: &[u8],
        call: impl FnOnce(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> i32,
    ) -> io::Result<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(data.len()).map_err(|_| io::ErrorKind::InvalidInput)?,
            pbData: data.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
        if call(&input, &mut output) == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: on success Windows returns a buffer of `cbData` bytes that we must free.
        unsafe {
            let bytes = slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(output.pbData.cast());
            Ok(bytes)
        }
    }
}

#[cfg(not(windows))]
mod dpapi {
    use std::io;

    pub fn protect(_: &[u8]) -> io::Result<Vec<u8>> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn unprotect(_: &[u8]) -> io::Result<Vec<u8>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passphrases_are_checked_like_in_the_game() {
        assert_eq!(parse("  MySecret123\r\n"), Some("MySecret123"));
        assert_eq!(parse("   "), None);
        assert_eq!(parse("schlüssel"), None);
        assert_eq!(parse(&"x".repeat(MAX_LENGTH + 1)), None);
    }

    #[cfg(windows)]
    #[test]
    fn protected_data_is_unreadable_and_can_be_restored() {
        let secret = b"MySecret123";
        let stored = dpapi::protect(secret).expect("encrypts");
        assert!(!stored.windows(secret.len()).any(|window| window == secret));
        assert_eq!(dpapi::unprotect(&stored).expect("decrypts"), secret);
    }
}
