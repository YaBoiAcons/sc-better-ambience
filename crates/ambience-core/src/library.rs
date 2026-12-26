//! Finds the audio files behind the music entries of a scene.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// File extensions the player can decode.
pub const EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "wav", "m4a", "aac"];

const MAX_DEPTH: usize = 6;

pub fn is_audio_file(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()).is_some_and(|extension| {
        EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// Files stay in their order. Folders are replaced by their audio files, sorted by path.
/// Entries that no longer exist are left out.
pub fn tracks(music: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in music {
        if entry.is_dir() {
            let start = found.len();
            collect(entry, 0, &mut found);
            found[start..].sort();
        } else if is_audio_file(entry) && entry.is_file() {
            found.push(entry.clone());
        }
    }
    found
}

fn collect(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        // `file_type` does not follow links, which rules out endless loops.
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() && depth < MAX_DEPTH {
            collect(&path, depth + 1, found);
        } else if kind.is_file() && is_audio_file(&path) {
            found.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_expanded_and_other_files_ignored() {
        let root = std::env::temp_dir().join(format!("ambience-library-{}", std::process::id()));
        fs::create_dir_all(root.join("album")).expect("creates the folder");
        for name in ["b.MP3", "a.flac", "cover.jpg", "album/c.ogg"] {
            fs::write(root.join(name), b"").expect("writes the file");
        }
        let names: Vec<_> = tracks(&[root.clone(), root.join("a.flac"), root.join("gone.mp3")])
            .iter()
            .map(|path| path.file_name().expect("has a name").to_string_lossy().into_owned())
            .collect();
        fs::remove_dir_all(&root).expect("removes the folder");
        assert_eq!(names, ["a.flac", "c.ogg", "b.MP3", "a.flac"]);
    }
}
