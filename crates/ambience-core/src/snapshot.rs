//! What the player is doing right now, independent of where the information comes from.

use serde::{Deserialize, Serialize};

use crate::mission::MissionCategory;

/// The coarse state of the game client.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Session {
    /// The game is not running or sends no data.
    #[default]
    Offline,
    MainMenu,
    Loading,
    InGame,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Life {
    #[default]
    Alive,
    /// Incapacitated, but not dead yet.
    Downed,
    Dead,
}

/// What the current seat or ship is set up for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Mining,
    Salvage,
    Refueling,
    Scanning,
    /// The player controls a gun turret.
    Turret,
    /// The ship hides from sensors.
    Stealth,
}

impl Activity {
    /// Whether the tools of this activity strain the ship like a fight does.
    pub fn is_work(self) -> bool {
        matches!(self, Self::Mining | Self::Salvage | Self::Refueling)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Movement {
    #[default]
    Unknown,
    OnFoot,
    /// Floating in zero gravity.
    Eva,
    Seated,
}

/// A named place. `id` is the game's stable record name, `name` is what the player sees.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Place {
    #[serde(default)]
    pub id: String,
    pub name: String,
}

/// The ship or ground vehicle that the player controls, with its names from the game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vehicle {
    pub name: String,
    pub manufacturer: String,
    pub class_name: String,
}

impl Vehicle {
    /// Whether all words of a text are in the names. So "Cutlass" fits every Cutlass, and "Aurora
    /// Mk I" doesn't fit an Aurora Mk II.
    pub fn is_called(&self, text: &str) -> bool {
        let names = format!("{} {} {}", self.name, self.manufacturer, self.class_name);
        let known: Vec<_> = words(&names).collect();
        let mut wanted = words(text).peekable();
        wanted.peek().is_some() && wanted.all(|word| known.contains(&word))
    }
}

fn words(text: &str) -> impl Iterator<Item = String> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub title: String,
    pub category: MissionCategory,
    /// The player has arrived and the current objective is to fight.
    #[serde(default)]
    pub fight: bool,
}

/// Everything the scene rules can look at.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    pub session: Session,
    pub life: Life,
    pub in_combat: bool,
    /// Health or oxygen are low.
    pub weak: bool,
    pub radiation: bool,
    /// The player has a CrimeStat.
    pub wanted: bool,
    /// The quantum drive aligns with its target.
    pub quantum_prepare: bool,
    pub quantum_travel: bool,
    /// A quantum travel ended at its destination a moment ago.
    pub quantum_arrival: bool,
    pub activity: Option<Activity>,
    pub movement: Movement,
    /// The player sits at a crew station of a vehicle: pilot, co-pilot, gunner or engineer.
    pub in_cockpit: bool,
    /// The player controls a vehicle.
    pub piloting: bool,
    pub vehicle: Option<Vehicle>,
    /// The controlled vehicle is no ship: it has wheels, hovers or swims.
    pub driving: bool,
    /// The controlled vehicle rests on a surface.
    pub landed: bool,
    /// The controlled vehicle flies inside an atmosphere.
    pub in_atmosphere: bool,
    /// The player walks through extreme heat.
    pub hot: bool,
    /// The player walks through extreme cold.
    pub cold: bool,
    pub armistice: bool,
    pub jurisdiction: Option<Place>,
    /// From the star system down to the local place.
    pub places: Vec<Place>,
    pub mission: Option<Mission>,
}

impl Snapshot {
    /// Whether combat music fits: shots are fired, or the contract is at the point where they
    /// will be. The objective alone doesn't count where no fight is possible.
    pub fn is_fighting(&self) -> bool {
        let ordered = self.mission.as_ref().is_some_and(|mission| mission.fight);
        self.in_combat || (ordered && !self.armistice && !self.quantum_travel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_are_known_by_a_part_of_their_name() {
        let vehicle = |name: &str, class_name: &str| Vehicle {
            name: name.to_owned(),
            class_name: class_name.to_owned(),
            ..Vehicle::default()
        };
        let red = vehicle("Drake Cutlass Red", "DRAK_Cutlass_Red");
        for text in ["Cutlass", "cutlass red", "Drake Cutlass", "DRAK_Cutlass_Red"] {
            assert!(red.is_called(text), "{text}");
        }
        for text in ["Cutlass Black", "Cut", "", " - "] {
            assert!(!red.is_called(text), "{text}");
        }
        let second = vehicle("RSI Aurora Mk II", "RSI_Aurora_Mk2");
        assert!(!second.is_called("RSI Aurora Mk I"));
        assert!(vehicle("Aopoa San'tok.yāi", "XNAA_SanTokYai").is_called("San'tok.yāi"));
    }
}
