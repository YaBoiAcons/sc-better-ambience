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

/// Work that the current seat is set up for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Mining,
    Salvage,
    Refueling,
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
    pub quantum_travel: bool,
    pub activity: Option<Activity>,
    pub movement: Movement,
    /// The player sits at a crew station of a vehicle: pilot, co-pilot, gunner or engineer.
    pub in_cockpit: bool,
    /// The player controls a vehicle.
    pub piloting: bool,
    /// The controlled vehicle rests on a surface.
    pub landed: bool,
    /// The controlled vehicle flies inside an atmosphere.
    pub in_atmosphere: bool,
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
