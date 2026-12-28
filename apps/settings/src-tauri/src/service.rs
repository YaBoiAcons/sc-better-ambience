//! Finds and starts the background service.

use std::{
    env, io,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use ambience_core::ipc::{self, Request};
use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};

const EXECUTABLE: &str = "better-ambience-service.exe";
const CHECK_EVERY: Duration = Duration::from_millis(50);
/// Plenty for a slow computer. A service that fails ends much sooner.
const START_TIMEOUT: Duration = Duration::from_secs(10);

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
    let mut service = Command::new(executable()?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()?;
    let begun = Instant::now();
    while begun.elapsed() < START_TIMEOUT {
        thread::sleep(CHECK_EVERY);
        if ipc::send(&Request::Status).is_ok() {
            return Ok(());
        }
        if service.try_wait()?.is_some() {
            // It also ends when another one was faster, for example after an update.
            return ipc::send(&Request::Status).map(drop);
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}
