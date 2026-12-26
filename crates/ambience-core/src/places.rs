//! Well-known places, and the places the player has visited.
//!
//! The telemetry service names the current place but cannot list all places. The settings app
//! therefore offers a built-in catalogue plus every place that was seen while playing.

use std::io;

use serde::{Deserialize, Serialize};

use crate::{paths, snapshot::Place, store};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    System,
    Planet,
    Moon,
    City,
    Station,
    /// A station far away from planets, where ships refuel.
    RestStop,
    /// The station at a jump point. Two systems can have one with the same name.
    Gateway,
    /// A ring or belt of asteroids.
    Belt,
}

/// A built-in place. `parent` is the name of the planet or system it belongs to.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct CatalogPlace {
    pub name: &'static str,
    pub kind: PlaceKind,
    pub parent: Option<&'static str>,
}

const fn entry(name: &'static str, kind: PlaceKind, parent: &'static str) -> CatalogPlace {
    CatalogPlace { name, kind, parent: Some(parent) }
}

const fn system(name: &'static str) -> CatalogPlace {
    CatalogPlace { name, kind: PlaceKind::System, parent: None }
}

use PlaceKind::{Belt, City, Gateway, Moon, Planet, RestStop, Station};

pub const CATALOG: &[CatalogPlace] = &[
    system("Stanton"),
    entry("Pyro Gateway", Gateway, "Stanton"),
    entry("Nyx Gateway", Gateway, "Stanton"),
    entry("Terra Gateway", Gateway, "Stanton"),
    entry("Hurston", Planet, "Stanton"),
    entry("Lorville", City, "Hurston"),
    entry("Everus Harbor", Station, "Hurston"),
    entry("Arial", Moon, "Hurston"),
    entry("Aberdeen", Moon, "Hurston"),
    entry("Magda", Moon, "Hurston"),
    entry("Ita", Moon, "Hurston"),
    entry("HUR-L1 Green Glade Station", RestStop, "Hurston"),
    entry("HUR-L2 Faithful Dream Station", RestStop, "Hurston"),
    entry("HUR-L3 Thundering Express Station", RestStop, "Hurston"),
    entry("HUR-L4 Melodic Fields Station", RestStop, "Hurston"),
    entry("HUR-L5 High Course Station", RestStop, "Hurston"),
    entry("Crusader", Planet, "Stanton"),
    entry("Orison", City, "Crusader"),
    entry("Seraphim Station", Station, "Crusader"),
    entry("GrimHEX", Station, "Crusader"),
    entry("Cellin", Moon, "Crusader"),
    entry("Daymar", Moon, "Crusader"),
    entry("Yela", Moon, "Crusader"),
    entry("CRU-L1 Ambitious Dream Station", RestStop, "Crusader"),
    entry("CRU-L4 Shallow Fields Station", RestStop, "Crusader"),
    entry("CRU-L5 Beautiful Glen Station", RestStop, "Crusader"),
    entry("ArcCorp", Planet, "Stanton"),
    entry("Area18", City, "ArcCorp"),
    entry("Baijini Point", Station, "ArcCorp"),
    entry("Lyria", Moon, "ArcCorp"),
    entry("Wala", Moon, "ArcCorp"),
    entry("ARC-L1 Wide Forest Station", RestStop, "ArcCorp"),
    entry("ARC-L2 Lively Pathway Station", RestStop, "ArcCorp"),
    entry("ARC-L3 Modern Express Station", RestStop, "ArcCorp"),
    entry("ARC-L4 Faint Glen Station", RestStop, "ArcCorp"),
    entry("ARC-L5 Yellow Core Station", RestStop, "ArcCorp"),
    entry("microTech", Planet, "Stanton"),
    entry("New Babbage", City, "microTech"),
    entry("Port Tressler", Station, "microTech"),
    entry("Calliope", Moon, "microTech"),
    entry("Clio", Moon, "microTech"),
    entry("Euterpe", Moon, "microTech"),
    entry("MIC-L1 Shallow Frontier Station", RestStop, "microTech"),
    entry("MIC-L2 Long Forest Station", RestStop, "microTech"),
    entry("MIC-L3 Endless Odyssey Station", RestStop, "microTech"),
    entry("MIC-L4 Red Crossroads Station", RestStop, "microTech"),
    entry("MIC-L5 Modern Icarus Station", RestStop, "microTech"),
    system("Pyro"),
    entry("Stanton Gateway", Gateway, "Pyro"),
    entry("Nyx Gateway", Gateway, "Pyro"),
    entry("Pyro I", Planet, "Pyro"),
    entry("Monox", Planet, "Pyro"),
    entry("Bloom", Planet, "Pyro"),
    entry("Orbituary", Station, "Bloom"),
    entry("Pyro IV", Planet, "Pyro"),
    entry("Pyro V", Planet, "Pyro"),
    entry("Ignis", Moon, "Pyro V"),
    entry("Vatra", Moon, "Pyro V"),
    entry("Adir", Moon, "Pyro V"),
    entry("Fairo", Moon, "Pyro V"),
    entry("Fuego", Moon, "Pyro V"),
    entry("Vuur", Moon, "Pyro V"),
    entry("Terminus", Planet, "Pyro"),
    entry("Ruin Station", Station, "Terminus"),
    entry("Checkmate", RestStop, "Pyro"),
    entry("Starlight Service Station", RestStop, "Pyro"),
    entry("Patch City", RestStop, "Pyro"),
    entry("Gaslight", RestStop, "Pyro"),
    entry("Rod's Fuel 'N Supplies", RestStop, "Pyro"),
    entry("Rat's Nest", RestStop, "Pyro"),
    entry("Endgame", RestStop, "Pyro"),
    entry("Dudley & Daughters", RestStop, "Pyro"),
    entry("Megumi Refueling", RestStop, "Pyro"),
    system("Nyx"),
    entry("Stanton Gateway", Gateway, "Nyx"),
    entry("Pyro Gateway", Gateway, "Nyx"),
    entry("Glaciem Ring", Belt, "Nyx"),
    entry("Keeger Belt", Belt, "Nyx"),
    entry("Nyx I", Planet, "Nyx"),
    entry("Delamar", Moon, "Nyx"),
    entry("Levski", City, "Delamar"),
    entry("People's Service Station Alpha", RestStop, "Nyx"),
    entry("People's Service Station Delta", RestStop, "Nyx"),
    entry("People's Service Station Lambda", RestStop, "Nyx"),
    entry("People's Service Station Theta", RestStop, "Nyx"),
    entry("QV Breaker Station BRK-127", Station, "Nyx"),
    entry("QV Breaker Station BRK-204", Station, "Nyx"),
    entry("QV Breaker Station BRK-320", Station, "Nyx"),
    entry("QV Breaker Station BRK-425", Station, "Nyx"),
    entry("QV Breaker Station BRK-546", Station, "Nyx"),
];

pub const JURISDICTIONS: &[&str] = &[
    "UEE",
    "Hurston Dynamics",
    "Crusader Industries",
    "ArcCorp",
    "microTech",
    "People's Alliance",
    "Rough & Ready",
    "Citizens For Prosperity",
    "Headhunters",
    "XenoThreat",
    "Klescher Rehabilitation",
    "Ungoverned",
];

/// Lower case letters and digits only, so that spelling variants compare equal.
pub fn fold(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Whether a rule for `wanted` applies at `seen`.
///
/// Visited places carry the game's stable id, which also works when the game language changes.
/// Catalogue places have only a name, which is compared with the name and the end of the id
/// (`Stanton4_NewBabbage`).
pub fn matches(wanted: &Place, seen: &Place) -> bool {
    if !wanted.id.is_empty() && !seen.id.is_empty() {
        return wanted.id == seen.id;
    }
    let name = fold(&wanted.name);
    if name.is_empty() {
        return false;
    }
    if fold(&seen.name) == name {
        return true;
    }
    // Short names such as "Ita" end too many ids by accident.
    name.len() >= 5 && fold(&seen.id).ends_with(&name)
}

/// Whether the catalogue knows this name as a star system.
pub fn is_system(name: &str) -> bool {
    CATALOG.iter().any(|place| place.kind == PlaceKind::System && place.name == name)
}

/// Whether the star system `name` is the outermost place of a hierarchy.
///
/// The game knows the star "Stanton" and the "Stanton System". Other languages can put their word
/// for a system first.
pub fn is_in_system(name: &str, hierarchy: &[Place]) -> bool {
    let Some(outermost) = hierarchy.first() else { return false };
    let (name, seen) = (fold(name), fold(&outermost.name));
    !name.is_empty() && (seen.starts_with(&name) || seen.ends_with(&name))
}

/// A place seen while playing. It holds no time, so the file is not a travel log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitedPlace {
    #[serde(flatten)]
    pub place: Place,
    /// Names from the star system down to the place's parent.
    #[serde(default)]
    pub path: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VisitedPlaces {
    pub places: Vec<VisitedPlace>,
}

const MAX_VISITED: usize = 2_000;

impl VisitedPlaces {
    pub fn load() -> io::Result<Self> {
        Ok(store::load(&paths::places_file())?.unwrap_or_default())
    }

    pub fn save(&self) -> io::Result<()> {
        store::save(&paths::places_file(), self)
    }

    /// Adds the places of a hierarchy that are new. Returns whether there was one.
    pub fn record(&mut self, hierarchy: &[Place]) -> bool {
        let before = self.places.len();
        for (depth, place) in hierarchy.iter().enumerate() {
            let known = self.places.iter().any(|known| {
                if place.id.is_empty() {
                    known.place.name == place.name
                } else {
                    known.place.id == place.id
                }
            });
            if known || place.name.trim().is_empty() || self.places.len() >= MAX_VISITED {
                continue;
            }
            self.places.push(VisitedPlace {
                place: place.clone(),
                path: hierarchy[..depth].iter().map(|parent| parent.name.clone()).collect(),
            });
        }
        self.places.len() > before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(id: &str, name: &str) -> Place {
        Place { id: id.to_owned(), name: name.to_owned() }
    }

    #[test]
    fn catalogue_places_match_by_name_or_id() {
        let wanted = place("", "New Babbage");
        assert!(matches(&wanted, &place("x", "new babbage")));
        assert!(matches(&wanted, &place("Stanton4_NewBabbage", "Neu Babbage")));
        assert!(!matches(&wanted, &place("Stanton4", "microTech")));
    }

    #[test]
    fn short_names_need_the_full_name() {
        assert!(matches(&place("", "Ita"), &place("Stanton1d", "Ita")));
        assert!(!matches(&place("", "Ita"), &place("Some_Vita", "Vita")));
    }

    #[test]
    fn visited_places_match_by_id_only() {
        assert!(matches(&place("Stanton1", "Hurston"), &place("Stanton1", "Andere Sprache")));
        assert!(!matches(&place("Outpost_1", "Comm Array"), &place("Outpost_2", "Comm Array")));
    }

    #[test]
    fn every_catalogue_parent_exists_and_no_place_stands_twice() {
        for (index, item) in CATALOG.iter().enumerate() {
            if let Some(parent) = item.parent {
                assert!(CATALOG[..index].iter().any(|p| p.name == parent), "{}", item.name);
            }
            // Only gateways share their names. Their rules look at the system as well.
            let same = CATALOG.iter().filter(|p| p.name == item.name);
            let twins = same.filter(|p| p.kind != Gateway || p.parent == item.parent);
            assert_eq!(twins.count(), 1, "{}", item.name);
        }
    }

    #[test]
    fn star_systems_are_known_with_and_without_the_word() {
        for seen in ["Stanton", "Stanton System", "Stanton-System", "Système Stanton"] {
            assert!(is_in_system("Stanton", &[place("", seen), place("", "Hurston")]), "{seen}");
        }
        let gateway = [place("", "Pyro System"), place("", "Stanton Gateway")];
        assert!(!is_in_system("Stanton", &gateway));
        assert!(!is_in_system("Stanton", &[]));
    }

    #[test]
    fn places_are_recorded_once_with_their_path() {
        let mut visited = VisitedPlaces::default();
        let hierarchy = [place("Stanton", "Stanton"), place("Stanton1", "Hurston")];
        assert!(visited.record(&hierarchy));
        assert!(!visited.record(&hierarchy));
        assert_eq!(visited.places.len(), 2);
        assert_eq!(visited.places[1].path, ["Stanton"]);
    }
}
