//! The settings: which music belongs to which situation.

use std::{collections::HashSet, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    mission::MissionCategory,
    paths, places,
    snapshot::{Activity, Place},
    store,
};

pub const DEFAULT_ADDRESS: &str = "127.0.0.1:2942";
pub const MAX_FADE_MS: u32 = 15_000;

/// The situation a scene stands for. Every situation has at most one scene.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    Dead,
    Downed,
    Combat,
    QuantumTravel,
    Activity {
        activity: Activity,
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
    },
    Jurisdiction {
        place: Place,
    },
    Armistice,
    Eva,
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
    Travel,
    Activity,
    Mission,
    Place,
    Surroundings,
}

impl Group {
    pub const DEFAULT_ORDER: [Group; 7] = [
        Group::Life,
        Group::Combat,
        Group::Travel,
        Group::Activity,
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
            Trigger::QuantumTravel => Group::Travel,
            Trigger::Activity { .. } => Group::Activity,
            Trigger::MissionTitle { .. } | Trigger::Mission { .. } | Trigger::AnyMission => {
                Group::Mission
            }
            Trigger::Place { .. } | Trigger::Jurisdiction { .. } => Group::Place,
            Trigger::Armistice
            | Trigger::Eva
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
}

impl Scene {
    pub fn new(trigger: Trigger, music: Vec<PathBuf>) -> Self {
        Self { trigger, enabled: true, music, shuffle: true, volume: 1.0 }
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub language: Language,
    /// Address of the game's telemetry service.
    pub address: String,
    /// Master volume, 0.0 to 1.0.
    pub volume: f32,
    /// Length of the crossfade between two scenes.
    pub fade_ms: u32,
    /// Which group wins when several apply, strongest first.
    pub priority: Vec<Group>,
    pub scenes: Vec<Scene>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::System,
            address: DEFAULT_ADDRESS.to_owned(),
            volume: 0.5,
            fade_ms: 3_000,
            priority: Group::DEFAULT_ORDER.to_vec(),
            scenes: Vec::new(),
        }
    }
}

impl Config {
    /// Reads the settings file. A missing file gives the defaults.
    pub fn load() -> io::Result<Self> {
        let mut config: Self = store::load(&paths::config_file())?.unwrap_or_default();
        config.normalize();
        Ok(config)
    }

    pub fn save(&mut self) -> io::Result<()> {
        self.normalize();
        store::save(&paths::config_file(), self)
    }

    pub fn scene(&self, trigger: &Trigger) -> Option<&Scene> {
        self.scenes.iter().find(|scene| &scene.trigger == trigger)
    }

    /// Brings hand-edited or outdated settings into a valid shape.
    pub fn normalize(&mut self) {
        self.volume = unit(self.volume);
        self.fade_ms = self.fade_ms.min(MAX_FADE_MS);
        self.address = self.address.trim().to_owned();
        if self.address.is_empty() {
            self.address = DEFAULT_ADDRESS.to_owned();
        }

        let mut seen = HashSet::new();
        self.priority.retain(|group| seen.insert(*group));
        let missing = Group::DEFAULT_ORDER.iter().filter(|group| !seen.contains(group));
        self.priority.extend(missing);

        let mut seen = HashSet::new();
        self.scenes.retain_mut(|scene| {
            scene.volume = unit(scene.volume);
            let usable = match &scene.trigger {
                Trigger::MissionTitle { text } => !text.trim().is_empty(),
                Trigger::Place { place } | Trigger::Jurisdiction { place } => {
                    !places::fold(&place.name).is_empty()
                }
                _ => true,
            };
            usable && seen.insert(scene.trigger.clone())
        });
    }
}

fn unit(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 1.0 }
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
        assert_eq!(config.priority.len(), Group::DEFAULT_ORDER.len());
        assert_eq!(config.priority[..2], [Group::Place, Group::Combat]);
        assert_eq!(config.scenes.len(), 1);
        assert_eq!(config.scenes[0].music, [PathBuf::from("first.mp3")]);
        assert_eq!(config.scenes[0].volume, 1.0);
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let config = Config {
            scenes: vec![
                Scene::new(
                    Trigger::Place {
                        place: Place { id: "Stanton2".to_owned(), name: "Crusader".to_owned() },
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
    fn missing_fields_get_defaults() {
        let config: Config =
            serde_json::from_str(r#"{"scenes":[{"trigger":{"kind":"combat"}}]}"#).expect("parses");
        assert_eq!(config.fade_ms, 3_000);
        assert!(config.scenes[0].enabled && config.scenes[0].shuffle);
        assert!(!config.scenes[0].is_playable());
    }
}
