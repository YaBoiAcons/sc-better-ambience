//! The settings: which music belongs to which situation.

use std::{
    collections::HashSet,
    fs, io,
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

use crate::{
    VERSION,
    loudness::Level,
    mission::MissionCategory,
    paths, places,
    snapshot::{Activity, Place},
    store,
};

pub const DEFAULT_ADDRESS: &str = "127.0.0.1:2942";
pub const MAX_FADE_MS: u32 = 15_000;
/// Leaves most music enough room for its peaks, even at full volume.
pub const DEFAULT_LOUDNESS: f32 = -16.0;
const LOUDNESS: RangeInclusive<f32> = -22.0..=-10.0;
const COMBAT_BOOST: RangeInclusive<f32> = 0.0..=10.0;

/// The situation a scene stands for. Every situation has at most one scene.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    Dead,
    Downed,
    Combat,
    /// Health or oxygen are low.
    Weak,
    Radiation,
    /// The player has a CrimeStat.
    Wanted,
    QuantumPrepare,
    QuantumTravel,
    QuantumArrival,
    Activity {
        activity: Activity,
    },
    /// The radio that plays while the player sits at the controls.
    Cockpit,
    /// The controlled ship or ground vehicle has all words of `text` in its name.
    Vehicle {
        text: String,
    },
    /// The title of the tracked contract contains `text`.
    MissionTitle {
        text: String,
    },
    Mission {
        category: MissionCategory,
    },
    AnyMission,
    Place {
        place: Place,
        /// The star system, for names that several systems have.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        system: Option<String>,
    },
    Jurisdiction {
        place: Place,
    },
    Armistice,
    Eva,
    Hot,
    Cold,
    /// In a ground vehicle, on a hoverbike or in a boat.
    Driving,
    Landed,
    Atmosphere,
    Space,
    OnFoot,
    MainMenu,
    Loading,
    /// Plays in the game whenever nothing else fits.
    Anywhere,
}

/// Groups of triggers. The player decides which group wins when several apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Life,
    Combat,
    Danger,
    Travel,
    Activity,
    Cockpit,
    Mission,
    Place,
    Surroundings,
}

impl Group {
    /// Travel and activities only happen in a seat, so they come before the radio. Everything
    /// after it is what the radio is meant to replace.
    pub const DEFAULT_ORDER: [Group; 9] = [
        Group::Life,
        Group::Combat,
        Group::Danger,
        Group::Travel,
        Group::Activity,
        Group::Cockpit,
        Group::Mission,
        Group::Place,
        Group::Surroundings,
    ];
}

impl Trigger {
    /// The group whose priority applies, or `None` for the menu, loading and fallback scenes.
    pub fn group(&self) -> Option<Group> {
        Some(match self {
            Trigger::Dead | Trigger::Downed => Group::Life,
            Trigger::Combat => Group::Combat,
            Trigger::Weak | Trigger::Radiation | Trigger::Wanted => Group::Danger,
            Trigger::QuantumPrepare | Trigger::QuantumTravel | Trigger::QuantumArrival => {
                Group::Travel
            }
            Trigger::Activity { .. } => Group::Activity,
            Trigger::Cockpit | Trigger::Vehicle { .. } => Group::Cockpit,
            Trigger::MissionTitle { .. } | Trigger::Mission { .. } | Trigger::AnyMission => {
                Group::Mission
            }
            Trigger::Place { .. } | Trigger::Jurisdiction { .. } => Group::Place,
            Trigger::Armistice
            | Trigger::Eva
            | Trigger::Hot
            | Trigger::Cold
            | Trigger::Driving
            | Trigger::Landed
            | Trigger::Atmosphere
            | Trigger::Space
            | Trigger::OnFoot => Group::Surroundings,
            Trigger::MainMenu | Trigger::Loading | Trigger::Anywhere => return None,
        })
    }
}

/// Music for one situation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub trigger: Trigger,
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Audio files, or folders whose audio files are used.
    #[serde(default)]
    pub music: Vec<PathBuf>,
    #[serde(default = "yes")]
    pub shuffle: bool,
    /// 0.0 to 1.0, multiplied with the master volume.
    #[serde(default = "full_volume")]
    pub volume: f32,
    /// Contract music that waits for the fight. Not set means the default of the trigger.
    #[serde(default)]
    pub combat_only: Option<bool>,
}

impl Scene {
    pub fn new(trigger: Trigger, music: Vec<PathBuf>) -> Self {
        Self { trigger, enabled: true, music, shuffle: true, volume: 1.0, combat_only: None }
    }

    /// Whether the scene plays only during a fight. Contracts that are about fighting do so by
    /// default, because their music would otherwise start on the way there.
    pub fn is_combat_only(&self) -> bool {
        let fight = matches!(
            self.trigger,
            Trigger::Mission { category: MissionCategory::Bounty | MissionCategory::Combat }
        );
        self.trigger.group() == Some(Group::Mission) && self.combat_only.unwrap_or(fight)
    }

    /// The group whose priority applies to this scene.
    pub fn group(&self) -> Option<Group> {
        if self.is_combat_only() { Some(Group::Combat) } else { self.trigger.group() }
    }

    pub fn is_playable(&self) -> bool {
        self.enabled && !self.music.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    System,
    En,
    De,
    Es,
    Fr,
    It,
}

impl Language {
    /// The language of Windows, or English if the app doesn't speak it.
    pub fn of_windows() -> Self {
        // SAFETY: the function has no parameters and cannot fail.
        let language = unsafe { GetUserDefaultUILanguage() };
        // The lower ten bits hold the language without its region.
        match language & 0x3ff {
            0x07 => Self::De,
            0x0a => Self::Es,
            0x0c => Self::Fr,
            0x10 => Self::It,
            _ => Self::En,
        }
    }

    /// Replaces [`Language::System`] by the language of Windows.
    pub fn spoken(self) -> Self {
        if self == Self::System { Self::of_windows() } else { self }
    }
}

/// What the player wants when the settings window closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnClose {
    /// The background player stays, with its icon next to the clock.
    #[default]
    Tray,
    /// The background player ends as well.
    Quit,
}

/// A device that plays sound, as Windows knows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDevice {
    pub id: String,
    /// Finds the device again when its id changes, for example at another USB port.
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// The version of the app that wrote the file.
    pub version: String,
    #[serde(deserialize_with = "known_or_default")]
    pub language: Language,
    #[serde(deserialize_with = "known_or_default")]
    pub on_close: OnClose,
    /// Whether the settings app asks GitHub for a newer version when it opens.
    pub check_updates: bool,
    /// Address of the game's telemetry service.
    pub address: String,
    /// Master volume, 0.0 to 1.0.
    pub volume: f32,
    /// Silences the music without forgetting the volume.
    pub muted: bool,
    /// Where the music plays. `None` stands for the default device of Windows.
    pub output: Option<AudioDevice>,
    /// Brings all tracks to the same loudness.
    pub even_loudness: bool,
    /// That loudness in LUFS.
    pub loudness: f32,
    /// Extra loudness for the music of a fight, in decibels.
    pub combat_boost: f32,
    /// Length of the crossfade between two scenes.
    pub fade_ms: u32,
    /// The folder with a place for the songs of every situation, once the player wants it.
    pub music_folder: Option<PathBuf>,
    /// Which group wins when several apply, strongest first.
    #[serde(deserialize_with = "known")]
    pub priority: Vec<Group>,
    #[serde(deserialize_with = "known")]
    pub scenes: Vec<Scene>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: String::new(),
            language: Language::System,
            on_close: OnClose::Tray,
            check_updates: true,
            address: DEFAULT_ADDRESS.to_owned(),
            volume: 0.5,
            muted: false,
            output: None,
            even_loudness: false,
            loudness: DEFAULT_LOUDNESS,
            combat_boost: 0.0,
            fade_ms: 3_000,
            music_folder: None,
            priority: Group::DEFAULT_ORDER.to_vec(),
            scenes: Vec::new(),
        }
    }
}

impl Config {
    /// Reads the settings file. A missing file gives the defaults.
    pub fn load() -> io::Result<Self> {
        Self::load_from(&paths::config_file())
    }

    pub fn save(&mut self) -> io::Result<()> {
        self.save_to(&paths::config_file())
    }

    fn load_from(path: &Path) -> io::Result<Self> {
        let mut config: Self = store::load(path)?.unwrap_or_default();
        config.normalize();
        Ok(config)
    }

    fn save_to(&mut self, path: &Path) -> io::Result<()> {
        back_up(path)?;
        self.normalize();
        VERSION.clone_into(&mut self.version);
        store::save(path, self)
    }

    pub fn scene(&self, trigger: &Trigger) -> Option<&Scene> {
        self.scenes.iter().find(|scene| &scene.trigger == trigger)
    }

    /// How loud a scene plays at the moment.
    pub fn level_of(&self, scene: &Scene) -> Level {
        Level {
            volume: if self.muted { 0.0 } else { scene.volume * self.volume },
            target: self.even_loudness.then_some(self.loudness),
            boost: if scene.group() == Some(Group::Combat) { self.combat_boost } else { 0.0 },
        }
    }

    /// Brings hand-edited or outdated settings into a valid shape.
    pub fn normalize(&mut self) {
        self.volume = unit(self.volume);
        self.fade_ms = self.fade_ms.min(MAX_FADE_MS);
        self.loudness = within(self.loudness, LOUDNESS, DEFAULT_LOUDNESS);
        self.combat_boost = within(self.combat_boost, COMBAT_BOOST, 0.0);
        self.address = self.address.trim().to_owned();
        if self.address.is_empty() {
            self.address = DEFAULT_ADDRESS.to_owned();
        }

        let mut seen = HashSet::new();
        self.priority.retain(|group| seen.insert(*group));
        // Settings of an older version lack newer groups. They go behind the group they follow by
        // default, so the player's own order stays.
        for (index, group) in Group::DEFAULT_ORDER.iter().enumerate() {
            if seen.insert(*group) {
                let before = index.checked_sub(1).map(|index| Group::DEFAULT_ORDER[index]);
                let position = self.priority.iter().position(|other| Some(*other) == before);
                self.priority.insert(position.map_or(0, |position| position + 1), *group);
            }
        }

        let mut seen = HashSet::new();
        self.scenes.retain_mut(|scene| {
            scene.volume = unit(scene.volume);
            scene.combat_only = Some(scene.is_combat_only());
            let usable = match &scene.trigger {
                Trigger::MissionTitle { text } => !text.trim().is_empty(),
                Trigger::Vehicle { text } => text.contains(char::is_alphanumeric),
                Trigger::Place { place, .. } | Trigger::Jurisdiction { place } => {
                    !places::fold(&place.name).is_empty()
                }
                _ => true,
            };
            usable && seen.insert(scene.trigger.clone())
        });
    }
}

/// Keeps a copy of settings that another version wrote, or that hold scenes this version can't read.
/// Saving would lose what only the other version understands.
fn back_up(path: &Path) -> io::Result<()> {
    let Some(stored) = store::load::<Value>(path)? else { return Ok(()) };
    let version = stored["version"].as_str().unwrap_or_default();
    let scenes = stored["scenes"].as_array().map_or(0, Vec::len);
    let complete = Config::deserialize(&stored).is_ok_and(|config| config.scenes.len() == scenes);
    if version == VERSION && complete {
        return Ok(());
    }
    let safe = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    let version: String = version.chars().filter(safe).collect();
    let version = if version.is_empty() { "unknown" } else { &version };
    fs::copy(path, path.with_file_name(format!("config-{version}.json"))).map(drop)
}

/// Leaves out entries of another version instead of giving up on the whole file.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(from: D) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Value>::deserialize(from)?;
    Ok(entries.into_iter().filter_map(|entry| serde_json::from_value(entry).ok()).collect())
}

fn known_or_default<'de, D, T>(from: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    Ok(serde_json::from_value(Value::deserialize(from)?).unwrap_or_default())
}

fn unit(value: f32) -> f32 {
    within(value, 0.0..=1.0, 1.0)
}

fn within(value: f32, range: RangeInclusive<f32>, otherwise: f32) -> f32 {
    if value.is_finite() { value.clamp(*range.start(), *range.end()) } else { otherwise }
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

    #[test]
    fn normalize_repairs_values_and_keeps_the_first_duplicate() {
        let mut config = Config {
            address: "  ".to_owned(),
            volume: 7.0,
            fade_ms: 999_999,
            loudness: 3.0,
            combat_boost: f32::NAN,
            priority: vec![Group::Place, Group::Place, Group::Combat],
            scenes: vec![
                Scene::new(Trigger::Combat, vec!["first.mp3".into()]),
                Scene::new(Trigger::Combat, vec!["second.mp3".into()]),
                Scene::new(Trigger::MissionTitle { text: " ".to_owned() }, vec![]),
            ],
            ..Config::default()
        };
        config.scenes[0].volume = f32::NAN;
        config.normalize();

        assert_eq!(config.address, DEFAULT_ADDRESS);
        assert_eq!(config.volume, 1.0);
        assert_eq!(config.fade_ms, MAX_FADE_MS);
        assert_eq!(config.loudness, *LOUDNESS.end());
        assert_eq!(config.combat_boost, 0.0);
        assert_eq!(config.priority.len(), Group::DEFAULT_ORDER.len());
        assert_eq!(config.priority[0], Group::Life);
        assert!(position(&config, Group::Place) < position(&config, Group::Combat));
        assert_eq!(config.scenes.len(), 1);
        assert_eq!(config.scenes[0].music, [PathBuf::from("first.mp3")]);
        assert_eq!(config.scenes[0].volume, 1.0);
    }

    fn position(config: &Config, group: Group) -> usize {
        config.priority.iter().position(|other| *other == group).expect("is listed")
    }

    #[test]
    fn a_new_group_joins_an_older_order_at_its_usual_place() {
        let older = "life,combat,travel,activity,mission,place,surroundings";
        let own = "mission,combat,activity,place,life,travel,surroundings";
        for order in [older, own] {
            let text = format!(r#"{{"priority":["{}"]}}"#, order.replace(',', r#"",""#));
            let mut config: Config = serde_json::from_str(&text).expect("parses");
            config.normalize();
            assert_eq!(config.priority.len(), Group::DEFAULT_ORDER.len());
            assert_eq!(position(&config, Group::Cockpit), position(&config, Group::Activity) + 1);
        }
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let config = Config {
            output: Some(AudioDevice { id: "wasapi:1".to_owned(), name: "Headset".to_owned() }),
            scenes: vec![
                Scene::new(
                    Trigger::Place {
                        place: Place { id: "Stanton2".to_owned(), name: "Crusader".to_owned() },
                        system: None,
                    },
                    vec!["C:/music".into()],
                ),
                Scene::new(Trigger::Activity { activity: Activity::Mining }, vec![]),
            ],
            ..Config::default()
        };
        let text = serde_json::to_string(&config).expect("serialises");
        assert_eq!(serde_json::from_str::<Config>(&text).expect("parses"), config);
    }

    #[test]
    fn entries_of_another_version_leave_the_rest_usable() {
        let config: Config = serde_json::from_str(
            r#"{"volume":0.3,"language":"tlh","on_close":"explode","new_setting":[1],
                "priority":["place","new_group"],
                "scenes":[{"trigger":{"kind":"new_kind"},"music":["a.mp3"]},
                          {"trigger":{"kind":"activity","activity":"new_activity"}},
                          {"trigger":{"kind":"combat"},"music":["b.mp3"]}]}"#,
        )
        .expect("parses");
        assert_eq!(config.volume, 0.3);
        assert_eq!(config.language, Language::System);
        assert_eq!(config.on_close, OnClose::Tray);
        assert_eq!(config.priority, [Group::Place]);
        assert_eq!(config.scenes, [Scene::new(Trigger::Combat, vec!["b.mp3".into()])]);
    }

    /// A settings folder that is removed at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("ambience-{name}-{}", std::process::id()));
            fs::create_dir_all(&root).expect("creates the folder");
            Self(root)
        }

        fn files(&self) -> Vec<String> {
            let entries = fs::read_dir(&self.0).expect("reads the folder");
            let name = |entry: io::Result<fs::DirEntry>| entry.expect("is readable").file_name();
            let mut names: Vec<_> =
                entries.map(|entry| name(entry).to_string_lossy().into_owned()).collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn settings_of_another_version_are_backed_up_once() {
        let folder = Folder::new("backup");
        let path = folder.0.join("config.json");
        let newer = r#"{"version":"99.0.0","scenes":[{"trigger":{"kind":"new_kind"}}]}"#;
        fs::write(&path, newer).expect("writes the file");

        let mut config = Config::load_from(&path).expect("loads");
        config.save_to(&path).expect("saves");
        config.volume = 0.1;
        config.save_to(&path).expect("saves again");

        assert_eq!(folder.files(), ["config-99.0.0.json", "config.json"]);
        let copy = fs::read_to_string(folder.0.join("config-99.0.0.json")).expect("reads the copy");
        assert_eq!(copy, newer);
        assert_eq!(Config::load_from(&path).expect("loads").version, VERSION);
    }

    #[test]
    fn a_backup_never_leaves_the_settings_folder() {
        let folder = Folder::new("backup-name");
        let path = folder.0.join("config.json");
        for (version, copy) in [("../../evil", "config-....evil.json"), ("", "config-unknown.json")]
        {
            fs::write(&path, format!(r#"{{"version":"{version}"}}"#)).expect("writes the file");
            Config::default().save_to(&path).expect("saves");
            assert!(folder.files().contains(&copy.to_owned()), "{:?}", folder.files());
        }
    }

    #[test]
    fn scenes_that_cannot_be_read_are_backed_up_as_well() {
        let folder = Folder::new("typo");
        let path = folder.0.join("config.json");
        Config::default().save_to(&path).expect("saves");
        assert_eq!(folder.files(), ["config.json"]);

        let typo =
            format!(r#"{{"version":"{VERSION}","scenes":[{{"trigger":{{"kind":"combta"}}}}]}}"#);
        fs::write(&path, typo).expect("writes the file");
        Config::default().save_to(&path).expect("saves");
        assert_eq!(folder.files().len(), 2);
    }

    /// A settings file for each release that changed what they can hold. Files of released versions
    /// stay as they are, because players still have them.
    const RELEASES: &[&str] = &[include_str!("../tests/settings/0.1.0.json")];

    #[test]
    fn settings_of_every_release_are_read_completely() {
        for text in RELEASES {
            let stored: Value = serde_json::from_str(text).expect("parses");
            let mut config = Config::deserialize(&stored).expect("is readable");
            config.normalize();
            let release = &stored["version"];
            let count = |key: &str| stored[key].as_array().expect("is a list").len();
            assert_eq!(config.scenes.len(), count("scenes"), "{release}");
            let now = serde_json::to_value(&config).expect("serialises");
            for key in [
                "language",
                "on_close",
                "check_updates",
                "address",
                "output",
                "muted",
                "fade_ms",
                "music_folder",
            ] {
                assert_eq!(now[key], stored[key], "{key} of {release}");
            }
            let order: Vec<_> = now["priority"].as_array().expect("is a list").iter().collect();
            let kept = order.iter().filter(|group| {
                stored["priority"].as_array().is_some_and(|stored| stored.contains(group))
            });
            assert_eq!(kept.count(), count("priority"), "{release}");
        }
    }

    #[test]
    fn only_contracts_can_wait_for_the_fight() {
        let mission = |category| Trigger::Mission { category };
        let scene = |trigger, combat_only| Scene { combat_only, ..Scene::new(trigger, vec![]) };
        let mut config = Config {
            scenes: vec![
                scene(mission(MissionCategory::Bounty), None),
                scene(mission(MissionCategory::Combat), Some(false)),
                scene(mission(MissionCategory::Hauling), None),
                scene(Trigger::AnyMission, Some(true)),
                scene(Trigger::Cockpit, Some(true)),
            ],
            ..Config::default()
        };
        config.normalize();
        let stored: Vec<_> = config.scenes.iter().map(|scene| scene.combat_only).collect();
        assert_eq!(stored, [true, false, false, true, false].map(Some));
        assert_eq!(config.scenes[0].group(), Some(Group::Combat));
        assert_eq!(config.scenes[1].group(), Some(Group::Mission));
    }

    #[test]
    fn mute_silences_every_scene() {
        let mut config = Config { volume: 0.5, ..Config::default() };
        let scene = Scene { volume: 0.5, ..Scene::new(Trigger::Combat, vec![]) };
        assert_eq!(config.level_of(&scene).volume, 0.25);
        config.muted = true;
        assert_eq!(config.level_of(&scene).volume, 0.0);
    }

    #[test]
    fn only_the_music_of_a_fight_gets_the_boost() {
        let config = Config { combat_boost: 4.0, ..Config::default() };
        let boost = |trigger| config.level_of(&Scene::new(trigger, vec![])).boost;
        assert_eq!(boost(Trigger::Combat), 4.0);
        assert_eq!(boost(Trigger::Mission { category: MissionCategory::Bounty }), 4.0);
        assert_eq!(boost(Trigger::Mission { category: MissionCategory::Hauling }), 0.0);
        assert_eq!(boost(Trigger::Cockpit), 0.0);
    }

    #[test]
    fn tracks_get_a_target_only_when_wanted() {
        let scene = Scene::new(Trigger::Cockpit, vec![]);
        let mut config = Config::default();
        assert_eq!(config.level_of(&scene).target, None);
        config.even_loudness = true;
        assert_eq!(config.level_of(&scene).target, Some(DEFAULT_LOUDNESS));
    }

    #[test]
    fn only_the_system_language_is_replaced() {
        assert_eq!(Language::Fr.spoken(), Language::Fr);
        assert_ne!(Language::System.spoken(), Language::System);
    }

    #[test]
    fn missing_fields_get_defaults() {
        let config: Config =
            serde_json::from_str(r#"{"scenes":[{"trigger":{"kind":"combat"}}]}"#).expect("parses");
        assert_eq!(config.fade_ms, 3_000);
        assert_eq!(config.on_close, OnClose::Tray);
        assert_eq!(config.output, None);
        assert!(config.check_updates);
        assert!(config.scenes[0].enabled && config.scenes[0].shuffle);
        assert!(!config.scenes[0].is_playable());
    }
}
