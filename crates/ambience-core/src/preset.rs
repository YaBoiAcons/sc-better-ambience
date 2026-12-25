//! Presets: ready-made assignments of songs to situations that players can share.
//!
//! A preset holds song titles, but no audio, no paths and nothing about where the songs come from.
//! Whoever uses it chooses a folder, and the songs that are there go to their scenes.

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    config::{Config, Scene, Trigger},
    library, places, store,
};

/// Raised when older versions can no longer understand the files.
const FORMAT: u32 = 1;
const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// The presets that come with the app, as JSON.
const BUILT_IN: &[&str] = &[];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    format: u32,
    pub name: String,
    pub scenes: Vec<PresetScene>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PresetScene {
    pub trigger: Trigger,
    pub songs: Vec<String>,
    #[serde(default = "yes")]
    pub shuffle: bool,
    #[serde(default = "full_volume")]
    pub volume: f32,
    #[serde(default)]
    pub combat_only: Option<bool>,
}

/// What a folder has to offer for a preset.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Match {
    /// Scenes with the files that were found. Scenes without any are left out.
    pub scenes: Vec<Scene>,
    pub found: usize,
}

pub fn built_in() -> Vec<Preset> {
    BUILT_IN.iter().filter_map(|text| parse(text)).collect()
}

/// Reads a preset that may come from a stranger. Fails with [`io::ErrorKind::InvalidData`] when
/// the file is something else or was made by a newer version.
pub fn read(path: &Path) -> io::Result<Preset> {
    if fs::metadata(path)?.len() > MAX_FILE_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    parse(&fs::read_to_string(path)?).ok_or_else(|| io::ErrorKind::InvalidData.into())
}

fn parse(text: &str) -> Option<Preset> {
    let preset: Preset = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    (preset.format <= FORMAT && !preset.name.trim().is_empty()).then_some(preset)
}

impl Preset {
    /// Describes the active scenes of the settings. Folders are listed song by song.
    pub fn from_config(config: &Config, name: &str) -> Self {
        let scenes = config
            .scenes
            .iter()
            .filter(|scene| scene.is_playable())
            .map(|scene| PresetScene {
                trigger: scene.trigger.clone(),
                songs: library::tracks(&scene.music).iter().map(|path| title(path)).collect(),
                shuffle: scene.shuffle,
                volume: scene.volume,
                combat_only: scene.combat_only,
            })
            .filter(|scene| !scene.songs.is_empty())
            .collect();
        Self { format: FORMAT, name: name.trim().to_owned(), scenes }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        store::save(path, self)
    }

    /// Looks for the songs in a folder and everything inside it. Songs that aren't there are left
    /// out.
    pub fn search(&self, folder: &Path) -> Match {
        let files: Vec<File> =
            library::tracks(&[folder.to_owned()]).into_iter().map(File::new).collect();
        let mut found = BTreeSet::new();
        let mut scenes = Vec::new();
        for wanted in &self.scenes {
            let mut music = Vec::new();
            for song in &wanted.songs {
                if let Some(file) = find(song, &files) {
                    found.insert(song);
                    if !music.contains(&file.path) {
                        music.push(file.path.clone());
                    }
                }
            }
            if !music.is_empty() {
                scenes.push(Scene {
                    shuffle: wanted.shuffle,
                    volume: wanted.volume,
                    combat_only: wanted.combat_only,
                    ..Scene::new(wanted.trigger.clone(), music)
                });
            }
        }
        // The settings app expects complete scenes.
        let mut config = Config { scenes, ..Config::default() };
        config.normalize();
        Match { scenes: config.scenes, found: found.len() }
    }
}

struct File {
    path: PathBuf,
    full: String,
    core: String,
}

impl File {
    fn new(path: PathBuf) -> Self {
        let title = title(&path);
        Self { full: places::fold(&title), core: core(&title), path }
    }
}

fn title(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// The file for a song. The same song has different file names depending on where it comes from:
/// "01 - Song.mp3", "Artist - Song (Official Video) [a1b2c3].m4a".
fn find<'a>(song: &str, files: &'a [File]) -> Option<&'a File> {
    /// Shorter names are part of too many others.
    const MIN_PART: usize = 5;
    let (full, core) = (places::fold(song), core(song));
    if full.is_empty() {
        return None;
    }
    let holds = |long: &str, short: &str| short.len() >= MIN_PART && long.contains(short);
    files
        .iter()
        .find(|file| file.full == full)
        .or_else(|| files.iter().find(|file| file.core == core))
        .or_else(|| {
            let longer = files.iter().filter(|file| holds(&file.core, &core));
            longer.min_by_key(|file| file.core.len())
        })
        .or_else(|| {
            // The file may lack the artist, but a name that is much shorter is another song.
            let shorter = files.iter().filter(|file| holds(&core, &file.core));
            let best = shorter.max_by_key(|file| file.core.len())?;
            (best.core.len() * 2 >= core.len()).then_some(best)
        })
}

/// The title without additions in brackets and without a track number in front.
fn core(title: &str) -> String {
    let mut depth = 0usize;
    let mut text = String::with_capacity(title.len());
    for c in title.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => text.push(c),
            _ => {}
        }
    }
    let numbered = text.trim_start().trim_start_matches(|c: char| c.is_ascii_digit());
    let is_track_number = numbered.len() < text.trim_start().len()
        && numbered.trim_start().starts_with(['-', '.', '_', ')']);
    let folded = places::fold(if is_track_number { numbered } else { &text });
    if folded.is_empty() { places::fold(title) } else { folded }
}

fn yes() -> bool {
    true
}

fn full_volume() -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::MissionCategory;

    /// A folder with empty files that is removed at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[&str]) -> Self {
            let root = std::env::temp_dir().join(format!("ambience-{name}-{}", std::process::id()));
            for file in files {
                let path = root.join(file);
                fs::create_dir_all(path.parent().expect("has a parent")).expect("creates");
                fs::write(path, b"").expect("writes");
            }
            Self(root)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn preset(songs: &[&str]) -> Preset {
        let scene = PresetScene {
            trigger: Trigger::Cockpit,
            songs: songs.iter().map(|song| (*song).to_owned()).collect(),
            shuffle: false,
            volume: 0.5,
            combat_only: None,
        };
        Preset { format: FORMAT, name: "Test".to_owned(), scenes: vec![scene] }
    }

    #[test]
    fn songs_are_found_under_the_names_that_downloads_have() {
        let folder = Folder::new(
            "preset-names",
            &[
                "01 - Dawn of Steel.mp3",
                "album/Some Artist - Long Haul (Official Video) [a1B2c3D4e5F].m4a",
                "Night Shift (Remix).ogg",
                "Night Shift.ogg",
                "Quiet Orbit.flac",
                "99 Stars.wav",
            ],
        );
        let songs = [
            "Dawn of Steel [zzZ9]",
            "Long Haul",
            "Night Shift",
            "Band Name - Quiet Orbit",
            "99 Stars",
            "Star",
            "Unknown Song",
        ];
        let result = preset(&songs).search(&folder.0);
        let names: Vec<_> = result.scenes[0].music.iter().map(|path| title(path)).collect();
        assert_eq!(
            names,
            [
                "01 - Dawn of Steel",
                "Some Artist - Long Haul (Official Video) [a1B2c3D4e5F]",
                "Night Shift",
                "Quiet Orbit",
                "99 Stars",
            ]
        );
        assert_eq!(result.found, 5);
        assert!(!result.scenes[0].shuffle);
        assert_eq!(result.scenes[0].volume, 0.5);
    }

    #[test]
    fn a_folder_without_the_songs_gives_no_scenes() {
        let folder = Folder::new("preset-empty", &["Something Else.mp3"]);
        let result = preset(&["Wanted"]).search(&folder.0);
        assert_eq!(result, Match::default());
    }

    #[test]
    fn sharing_the_settings_keeps_titles_and_leaves_out_paths() {
        let folder = Folder::new("preset-share", &["private/Battle.mp3", "Radio.ogg"]);
        let hunt = Trigger::Mission { category: MissionCategory::Bounty };
        let silent = Scene { enabled: false, ..Scene::new(Trigger::Eva, vec![folder.0.clone()]) };
        let config = Config {
            scenes: vec![
                Scene::new(hunt, vec![folder.0.join("private")]),
                Scene::new(Trigger::Cockpit, vec![folder.0.join("Radio.ogg")]),
                Scene::new(Trigger::Landed, vec![folder.0.join("gone.mp3")]),
                silent,
            ],
            ..Config::default()
        };
        let preset = Preset::from_config(&config, " My mix ");
        let file = folder.0.join("preset.json");
        preset.save(&file).expect("saves");

        let text = fs::read_to_string(&file).expect("reads");
        assert!(!text.contains("private") && !text.contains("ambience-preset"), "{text}");
        assert_eq!(read(&file).expect("is a preset"), preset);
        assert_eq!(preset.name, "My mix");
        let songs: Vec<_> = preset.scenes.iter().flat_map(|scene| &scene.songs).collect();
        assert_eq!(songs, ["Battle", "Radio"]);
    }

    #[test]
    fn strange_files_are_refused() {
        assert!(parse("{}").is_none());
        assert!(parse(r#"{"format":2,"name":"New","scenes":[]}"#).is_none());
        assert!(parse(r#"{"format":1,"name":" ","scenes":[]}"#).is_none());
    }

    #[test]
    fn unknown_details_of_a_file_are_ignored() {
        let preset = parse(r#"{"format":1,"name":"Old","link":"https://a.b","scenes":[]}"#);
        assert_eq!(preset.expect("is a preset").name, "Old");
    }

    #[test]
    fn every_built_in_preset_is_valid() {
        assert_eq!(built_in().len(), BUILT_IN.len());
    }
}
