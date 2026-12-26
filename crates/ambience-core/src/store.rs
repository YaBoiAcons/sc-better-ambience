//! JSON files that are replaced as a whole, so a crash never leaves half a file.

use std::{fs, io, path::Path};

use serde::{Serialize, de::DeserializeOwned};

/// Returns `None` when the file does not exist.
pub fn load<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    // Some editors save JSON with a byte order mark.
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map(Some).map_err(io::Error::from)
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, &serde_json::to_vec_pretty(value)?)
}

pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)
}
