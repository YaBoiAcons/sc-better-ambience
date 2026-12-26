//! Looks for the game in the list of running programs.
//!
//! The list comes from a system snapshot. The game process itself is never opened, so there is
//! nothing an anti-cheat system could object to.

use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL},
    },
};

/// Lets the game go first whenever the processor is busy. All threads step back except the audio
/// thread, which needs little time, but needs it punctually.
pub fn lower_priority() {
    // SAFETY: the pseudo handle of the current thread is always valid.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

pub fn is_running(executable: &str) -> bool {
    let wanted: Vec<u16> = executable.to_lowercase().encode_utf16().collect();
    // SAFETY: the snapshot handle is checked before use and closed once. `entry` has the size
    // that the functions expect and is initialised.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry =
            PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..std::mem::zeroed() };
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        let mut found = false;
        while more && !found {
            found = same_name(&entry.szExeFile, &wanted);
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        found
    }
}

fn same_name(name: &[u16], wanted: &[u16]) -> bool {
    let lower = |unit: u16| match u8::try_from(unit) {
        Ok(byte) => u16::from(byte.to_ascii_lowercase()),
        Err(_) => unit,
    };
    let length = name.iter().position(|unit| *unit == 0).unwrap_or(name.len());
    name[..length].iter().copied().map(lower).eq(wanted.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_this_test_but_not_an_unknown_program() {
        let own = std::env::current_exe().expect("has a path");
        let name = own.file_name().expect("has a name").to_string_lossy().into_owned();
        assert!(is_running(&name));
        assert!(is_running(&name.to_uppercase()));
        assert!(!is_running("this-program-does-not-exist.exe"));
    }
}
