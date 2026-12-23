//! Finds and starts the background service.

use std::{
    env, io,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use ambience_core::ipc::{self, Request};
use windows_sys::Win32::{
    Globalization::GetUserDefaultUILanguage,
    System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS},
};

const EXECUTABLE: &str = "better-ambience-service.exe";

/// The service lies next to this program.
pub fn executable() -> io::Result<PathBuf> {
    let path = env::current_exe()?.with_file_name(EXECUTABLE);
    if path.is_file() { Ok(path) } else { Err(io::ErrorKind::NotFound.into()) }
}

/// Starts the service on its own, so it keeps running when this window closes. Returns when it
/// answers.
pub fn start() -> io::Result<()> {
    if ipc::send(&Request::Status).is_ok() {
        return Ok(());
    }
    Command::new(executable()?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()?;
    for _ in 0..40 {
        thread::sleep(Duration::from_millis(50));
        if ipc::send(&Request::Status).is_ok() {
            return Ok(());
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}

pub fn system_language() -> String {
    // SAFETY: the function has no parameters and cannot fail.
    let language = unsafe { GetUserDefaultUILanguage() };
    // The lower ten bits hold the language without its region.
    match language & 0x3ff {
        0x07 => "de",
        0x0a => "es",
        0x0c => "fr",
        0x10 => "it",
        _ => "en",
    }
    .to_owned()
}
