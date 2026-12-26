//! The music folder: one folder for every situation, ready for the player's songs.
//!
//! The folders lie inside each other like the situations do. The folder of a star system holds
//! those of its planets, so songs for one planet also belong to the whole system.
//!
//! The names are the same in every language. Otherwise a new language would leave the songs behind.

use std::{
    fs, io,
    path::{Path, PathBuf},
    slice,
};

use crate::{
    config::Trigger,
    mission::MissionCategory,
    places::{self, CATALOG, CatalogPlace, JURISDICTIONS, PlaceKind, VisitedPlace},
    snapshot::{Activity, Place},
};

/// The name of the music folder itself.
pub const NAME: &str = "Better Ambience";

const PLACES: &str = "Places";

/// The folder of a situation, below the music folder.
pub fn of(trigger: &Trigger, visited: &[VisitedPlace]) -> PathBuf {
    let folders: &[&str] = match trigger {
        Trigger::Place { place, system } => return of_place(place, system.as_deref(), visited),
        Trigger::Jurisdiction { place } => &["Jurisdictions", &place.name],

        // Contracts of any kind play the music of all kinds.
        Trigger::AnyMission => &["Missions"],
        Trigger::Mission { category } => &["Missions", category_name(*category)],
        Trigger::MissionTitle { text } => &["Missions", "By title", text],

        Trigger::Combat => &["Situations", "Action", "Combat"],
        Trigger::Downed => &["Situations", "Action", "Incapacitated"],
        Trigger::Dead => &["Situations", "Action", "Death"],
        Trigger::Weak => &["Situations", "Action", "Low health or oxygen"],
        Trigger::Radiation => &["Situations", "Action", "Radiation"],
        Trigger::Wanted => &["Situations", "Action", "Wanted"],

        // The radio plays whenever the player sits at the controls.
        Trigger::Cockpit => &["Situations", "Cockpit"],
        Trigger::Vehicle { text } => &["Situations", "Cockpit", "Ships", text],
        Trigger::Activity { activity } => &["Situations", "Cockpit", activity_name(*activity)],
        Trigger::QuantumTravel => &["Situations", "Cockpit", "Quantum travel"],
        Trigger::QuantumPrepare => &["Situations", "Cockpit", "Quantum travel", "Preparing a jump"],
        Trigger::QuantumArrival => &["Situations", "Cockpit", "Quantum travel", "Arrival"],

        // What plays when nothing else fits.
        Trigger::Anywhere => &["Situations", "Surroundings"],
        Trigger::Space => &["Situations", "Surroundings", "Space flight"],
        Trigger::Atmosphere => &["Situations", "Surroundings", "Atmospheric flight"],
        Trigger::Landed => &["Situations", "Surroundings", "Landed"],
        Trigger::Driving => &["Situations", "Surroundings", "Driving"],
        Trigger::OnFoot => &["Situations", "Surroundings", "On foot"],
        Trigger::Eva => &["Situations", "Surroundings", "EVA"],
        Trigger::Cold => &["Situations", "Surroundings", "Cold"],
        Trigger::Hot => &["Situations", "Surroundings", "Heat"],
        Trigger::Armistice => &["Situations", "Surroundings", "Armistice zone"],

        Trigger::MainMenu => &["Situations", "Menu", "Main menu"],
        Trigger::Loading => &["Situations", "Menu", "Loading screen"],
    };
    folders.iter().map(|name| safe(name)).collect()
}

/// Creates the folders of all situations that the app knows. Existing ones stay as they are.
pub fn create(root: &Path) -> io::Result<()> {
    situations().try_for_each(|trigger| fs::create_dir_all(root.join(of(&trigger, &[]))))
}

fn situations() -> impl Iterator<Item = Trigger> {
    let unnamed = |name: &str| Place { id: String::new(), name: name.to_owned() };
    let places = CATALOG.iter().map(move |entry| Trigger::Place {
        place: unnamed(entry.name),
        system: entry.parent.filter(|_| entry.kind == PlaceKind::Gateway).map(str::to_owned),
    });
    let jurisdictions =
        JURISDICTIONS.iter().map(move |name| Trigger::Jurisdiction { place: unnamed(name) });
    let missions = [
        MissionCategory::Bounty,
        MissionCategory::Combat,
        MissionCategory::Rescue,
        MissionCategory::Investigation,
        MissionCategory::Racing,
        MissionCategory::Hauling,
        MissionCategory::Delivery,
        MissionCategory::Mining,
        MissionCategory::Salvage,
        MissionCategory::Other,
    ];
    let activities = [
        Activity::Mining,
        Activity::Salvage,
        Activity::Refueling,
        Activity::Scanning,
        Activity::Turret,
        Activity::Stealth,
    ];
    let others = [
        Trigger::Combat,
        Trigger::Downed,
        Trigger::Dead,
        Trigger::Weak,
        Trigger::Radiation,
        Trigger::Wanted,
        Trigger::QuantumPrepare,
        Trigger::QuantumArrival,
        Trigger::Space,
        Trigger::Atmosphere,
        Trigger::Landed,
        Trigger::Driving,
        Trigger::OnFoot,
        Trigger::Eva,
        Trigger::Cold,
        Trigger::Hot,
        Trigger::Armistice,
        Trigger::MainMenu,
        Trigger::Loading,
    ];
    places
        .chain(jurisdictions)
        .chain(missions.into_iter().map(|category| Trigger::Mission { category }))
        .chain(activities.into_iter().map(|activity| Trigger::Activity { activity }))
        .chain(others)
}

fn of_place(place: &Place, system: Option<&str>, visited: &[VisitedPlace]) -> PathBuf {
    if let Some(entry) = catalogued(place, system) {
        return of_entry(entry);
    }
    // A place that the player found lies in the closest place that the catalogue knows.
    let path = visited.iter().find(|known| known.place == *place).map(|known| &known.path[..]);
    let known = path.unwrap_or_default().iter().enumerate().rev().find_map(|(depth, name)| {
        let parent = Place { id: String::new(), name: name.clone() };
        let entry = catalogued(&parent, None).filter(|entry| entry.kind != PlaceKind::Gateway);
        entry.or_else(|| (depth == 0).then(|| star_system(&parent)).flatten())
    });
    if path.is_some_and(<[_]>::is_empty)
        && let Some(entry) = star_system(place)
    {
        return of_entry(entry);
    }
    known.map_or_else(|| PathBuf::from(PLACES), of_entry).join(safe(&place.name))
}

fn catalogued(place: &Place, system: Option<&str>) -> Option<&'static CatalogPlace> {
    CATALOG.iter().find(|entry| {
        let wanted = Place { id: String::new(), name: entry.name.to_owned() };
        places::matches(&wanted, place) && (system.is_none() || entry.parent == system)
    })
}

/// The game calls a star system "Stanton System", for example.
fn star_system(place: &Place) -> Option<&'static CatalogPlace> {
    let systems = CATALOG.iter().filter(|entry| entry.kind == PlaceKind::System);
    systems.into_iter().find(|entry| places::is_in_system(entry.name, slice::from_ref(place)))
}

fn of_entry(entry: &CatalogPlace) -> PathBuf {
    let parent = entry.parent.and_then(|name| CATALOG.iter().find(|place| place.name == name));
    parent.map_or_else(|| PathBuf::from(PLACES), of_entry).join(safe(entry.name))
}

fn category_name(category: MissionCategory) -> &'static str {
    match category {
        MissionCategory::Bounty => "Bounty",
        MissionCategory::Combat => "Combat",
        MissionCategory::Rescue => "Rescue",
        MissionCategory::Salvage => "Salvage",
        MissionCategory::Mining => "Mining",
        MissionCategory::Racing => "Racing",
        MissionCategory::Delivery => "Delivery",
        MissionCategory::Hauling => "Hauling",
        MissionCategory::Investigation => "Investigation",
        MissionCategory::Other => "Other contracts",
    }
}

fn activity_name(activity: Activity) -> &'static str {
    match activity {
        Activity::Mining => "Mining mode",
        Activity::Salvage => "Salvage mode",
        Activity::Refueling => "Refueling mode",
        Activity::Scanning => "Scanning mode",
        Activity::Turret => "Gun turret",
        Activity::Stealth => "Stealth mode",
    }
}

/// Turns a name into one that Windows accepts for a folder and that can't lead anywhere else.
fn safe(name: &str) -> String {
    let allowed = |c: char| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '-' } else { c };
    let name: String = name.chars().map(allowed).collect();
    let name = name.trim().trim_end_matches(['.', ' ']);
    if name.is_empty() { "-".to_owned() } else { name.to_owned() }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn place(id: &str, name: &str) -> Place {
        Place { id: id.to_owned(), name: name.to_owned() }
    }

    fn folder(trigger: &Trigger, visited: &[VisitedPlace]) -> String {
        of(trigger, visited).to_string_lossy().replace('\\', "/")
    }

    fn at(name: &str) -> Trigger {
        Trigger::Place { place: place("", name), system: None }
    }

    #[test]
    fn a_folder_holds_everything_that_belongs_to_it() {
        let inside = |inner: &Trigger, outer: &Trigger| {
            assert!(of(inner, &[]).starts_with(of(outer, &[])), "{inner:?} in {outer:?}");
        };
        assert_eq!(folder(&at("New Babbage"), &[]), "Places/Stanton/microTech/New Babbage");
        inside(&at("New Babbage"), &at("microTech"));
        inside(&at("microTech"), &at("Stanton"));
        inside(&at("Levski"), &at("Nyx"));
        inside(&Trigger::Mission { category: MissionCategory::Bounty }, &Trigger::AnyMission);
        inside(&Trigger::QuantumArrival, &Trigger::QuantumTravel);
        inside(&Trigger::QuantumTravel, &Trigger::Cockpit);
        inside(&Trigger::Vehicle { text: "Cutlass".to_owned() }, &Trigger::Cockpit);
        inside(&Trigger::Space, &Trigger::Anywhere);
    }

    #[test]
    fn every_situation_has_its_own_folder() {
        let all: Vec<_> = situations().collect();
        let folders: HashSet<_> =
            all.iter().map(|trigger| folder(trigger, &[]).to_lowercase()).collect();
        assert_eq!(folders.len(), all.len());
        assert!(folders.contains("places/pyro/stanton gateway"));
        assert!(folders.contains("places/nyx/stanton gateway"));
    }

    #[test]
    fn visited_places_lie_where_the_player_found_them() {
        let found = |id: &str, name: &str, path: &[&str]| VisitedPlace {
            place: place(id, name),
            path: path.iter().map(|&name| name.to_owned()).collect(),
        };
        let visited = [
            found("a", "HDMS-Edmond", &["Stanton System", "Hurston", "Unnamed valley"]),
            found("b", "Social Base", &["Nyx System"]),
            found("c", "Stanton System", &[]),
            found("Stanton4_NewBabbage", "Neu Babbage", &["Stanton System", "microTech"]),
            found("d", "Secret", &["Terra"]),
        ];
        let folders: Vec<_> = visited
            .iter()
            .map(|known| {
                folder(&Trigger::Place { place: known.place.clone(), system: None }, &visited)
            })
            .collect();
        assert_eq!(
            folders,
            [
                "Places/Stanton/Hurston/HDMS-Edmond",
                "Places/Nyx/Social Base",
                "Places/Stanton",
                "Places/Stanton/microTech/New Babbage",
                "Places/Secret",
            ]
        );
    }

    #[test]
    fn names_never_lead_out_of_the_music_folder() {
        for (text, name) in [("../../x", "..-..-x"), ("..", "-"), ("A: \"B\"?", "A- -B--")] {
            let trigger = Trigger::MissionTitle { text: text.to_owned() };
            assert_eq!(folder(&trigger, &[]), format!("Missions/By title/{name}"));
        }
    }

    #[test]
    fn creating_the_folders_again_changes_nothing() {
        let root = std::env::temp_dir().join(format!("ambience-folders-{}", std::process::id()));
        create(&root).expect("creates the folders");
        let song = root.join("Places/Stanton/microTech/song.mp3");
        fs::write(&song, b"").expect("writes the file");
        create(&root).expect("creates them again");
        let songs = crate::library::tracks(&[root.join(of(&at("Stanton"), &[]))]);
        let elsewhere = crate::library::tracks(&[root.join(of(&at("Hurston"), &[]))]);
        fs::remove_dir_all(&root).expect("removes the folder");
        assert_eq!(songs.len(), 1);
        assert!(elsewhere.is_empty());
    }
}
