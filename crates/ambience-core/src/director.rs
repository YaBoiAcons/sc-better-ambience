//! Decides which scene plays.

use std::time::{Duration, Instant};

use crate::{
    config::{Config, Group, Scene, Trigger},
    places,
    snapshot::{Life, Movement, Session, Snapshot},
};

/// How long a new situation must last before the music follows. It keeps the music calm at the
/// border of two places or while the player hops in and out of a seat.
const SETTLE: Duration = Duration::from_millis(2_500);
const SETTLE_MENU: Duration = Duration::from_millis(500);

/// Follows the game and holds the scene that should play.
#[derive(Debug, Default)]
pub struct Director {
    current: Option<Trigger>,
    pending: Option<(Option<Trigger>, Instant)>,
    paused: bool,
}

impl Director {
    pub fn current(&self) -> Option<&Trigger> {
        self.current.as_ref()
    }

    /// When [`Director::update`] must be called again even if the snapshot doesn't change.
    pub fn deadline(&self) -> Option<Instant> {
        self.pending.as_ref().map(|(_, due)| *due)
    }

    /// Whether the user paused the music. The pause ends when the game leads to another scene.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Follows changed settings. The game stays the same, so nothing has to settle and a pause
    /// goes on.
    pub fn reconsider(&mut self, config: &Config, snapshot: &Snapshot) {
        // A change in the game that still settles is up to the next update.
        if self.pending.is_none() {
            self.current = pick(config, snapshot).map(|scene| scene.trigger.clone());
        }
    }

    /// Looks at the situation and returns whether the current scene changed.
    pub fn update(&mut self, config: &Config, snapshot: &Snapshot, now: Instant) -> bool {
        let wanted = pick(config, snapshot).map(|scene| &scene.trigger);
        if wanted == self.current.as_ref() {
            self.pending = None;
            return false;
        }
        let due = match &self.pending {
            Some((pending, due)) if pending.as_ref() == wanted => *due,
            _ => now + settle_time(wanted, snapshot),
        };
        if now < due {
            self.pending = Some((wanted.cloned(), due));
            return false;
        }
        self.pending = None;
        self.current = wanted.cloned();
        // A moment without music triggers nothing, so the pause waits for the next scene.
        self.paused &= self.current.is_none();
        true
    }
}

fn settle_time(wanted: Option<&Trigger>, snapshot: &Snapshot) -> Duration {
    match wanted.and_then(Trigger::group) {
        Some(Group::Life | Group::Combat) => Duration::ZERO,
        _ if snapshot.session == Session::Offline => Duration::ZERO,
        _ if snapshot.session != Session::InGame => SETTLE_MENU,
        _ => SETTLE,
    }
}

/// The scene that fits the situation best. Scenes without music are skipped, so the next best
/// one plays instead.
pub fn pick<'a>(config: &'a Config, snapshot: &Snapshot) -> Option<&'a Scene> {
    let playable = |trigger: &Trigger| config.scene(trigger).filter(|scene| scene.is_playable());
    match snapshot.session {
        Session::Offline => None,
        Session::MainMenu => playable(&Trigger::MainMenu),
        Session::Loading => playable(&Trigger::Loading).or_else(|| playable(&Trigger::MainMenu)),
        Session::InGame => config
            .priority
            .iter()
            .find_map(|group| {
                config
                    .scenes
                    .iter()
                    .filter(|scene| scene.is_playable())
                    .filter(|scene| scene.group() == Some(*group))
                    .filter(|scene| !scene.is_combat_only() || snapshot.is_fighting())
                    .filter_map(|scene| Some((fit(&scene.trigger, snapshot)?, scene)))
                    .max_by_key(|(fit, _)| *fit)
                    .map(|(_, scene)| scene)
            })
            .or_else(|| playable(&Trigger::Anywhere)),
    }
}

/// How specific a trigger is for the situation, or `None` when it doesn't apply. Values are only
/// compared inside one group.
fn fit(trigger: &Trigger, snapshot: &Snapshot) -> Option<usize> {
    let when = |applies: bool, fit: usize| applies.then_some(fit);
    let flying = snapshot.piloting && !snapshot.driving && !snapshot.landed;
    match trigger {
        Trigger::Dead => when(snapshot.life == Life::Dead, 1),
        // Without music for death, the music for being downed simply goes on.
        Trigger::Downed => when(snapshot.life != Life::Alive, 0),
        Trigger::Combat => when(snapshot.is_fighting(), 0),
        Trigger::Weak => when(snapshot.weak, 2),
        Trigger::Radiation => when(snapshot.radiation, 1),
        Trigger::Wanted => when(snapshot.wanted, 0),
        Trigger::QuantumPrepare => when(snapshot.quantum_prepare, 1),
        Trigger::QuantumTravel => when(snapshot.quantum_travel, 1),
        Trigger::QuantumArrival => when(snapshot.quantum_arrival, 0),
        Trigger::Activity { activity } => when(snapshot.activity == Some(*activity), 0),
        Trigger::Cockpit => when(snapshot.in_cockpit, 0),
        Trigger::Vehicle { text } => {
            // A longer text describes the vehicle more precisely.
            when(snapshot.vehicle.as_ref()?.is_called(text), 1 + text.len())
        }
        Trigger::MissionTitle { text } => {
            let title = snapshot.mission.as_ref()?.title.to_lowercase();
            // A longer text describes the contract more precisely.
            when(title.contains(&text.trim().to_lowercase()), 3 + text.len())
        }
        Trigger::Mission { category } => when(snapshot.mission.as_ref()?.category == *category, 2),
        // Contract music that waits for the fight shares a group with the general combat music.
        Trigger::AnyMission => when(snapshot.mission.is_some(), 1),
        Trigger::Place { system: Some(system), .. }
            if !places::is_in_system(system, &snapshot.places) =>
        {
            None
        }
        // The whole star system.
        Trigger::Place { place, .. } if place.id.is_empty() && places::is_system(&place.name) => {
            when(places::is_in_system(&place.name, &snapshot.places), 0)
        }
        Trigger::Place { place, .. } => snapshot
            .places
            .iter()
            .rposition(|seen| places::matches(place, seen))
            // A star system is less specific than a jurisdiction, everything below it is more.
            .map(|depth| if depth == 0 { 0 } else { depth + 1 }),
        Trigger::Jurisdiction { place } => {
            when(places::matches(place, snapshot.jurisdiction.as_ref()?), 1)
        }
        Trigger::Armistice => when(snapshot.armistice, 5),
        Trigger::Eva => when(snapshot.movement == Movement::Eva, 4),
        Trigger::Hot => when(snapshot.hot, 4),
        Trigger::Cold => when(snapshot.cold, 4),
        Trigger::Driving => when(snapshot.driving, 3),
        Trigger::Landed => when(snapshot.piloting && !snapshot.driving && snapshot.landed, 3),
        Trigger::Atmosphere => when(flying && snapshot.in_atmosphere, 2),
        Trigger::Space => when(flying && !snapshot.in_atmosphere, 1),
        Trigger::OnFoot => when(snapshot.movement == Movement::OnFoot, 0),
        Trigger::MainMenu | Trigger::Loading | Trigger::Anywhere => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::MissionCategory,
        snapshot::{Activity, Mission, Place, Vehicle},
    };

    fn place(name: &str) -> Place {
        Place { id: String::new(), name: name.to_owned() }
    }

    fn at(name: &str) -> Trigger {
        Trigger::Place { place: place(name), system: None }
    }

    fn config(triggers: impl IntoIterator<Item = Trigger>) -> Config {
        Config {
            scenes: triggers
                .into_iter()
                .map(|trigger| Scene::new(trigger, vec!["song.mp3".into()]))
                .collect(),
            ..Config::default()
        }
    }

    fn in_game() -> Snapshot {
        Snapshot { session: Session::InGame, ..Snapshot::default() }
    }

    fn picked(config: &Config, snapshot: &Snapshot) -> Option<Trigger> {
        pick(config, snapshot).map(|scene| scene.trigger.clone())
    }

    #[test]
    fn the_most_specific_place_wins() {
        let snapshot = Snapshot {
            places: ["Stanton", "Hurston", "Lorville"].map(place).to_vec(),
            jurisdiction: Some(place("Hurston Dynamics")),
            ..in_game()
        };
        let law = Trigger::Jurisdiction { place: place("Hurston Dynamics") };
        let mut config = config([at("Stanton"), law.clone(), at("Hurston"), at("Lorville")]);
        for expected in [at("Lorville"), at("Hurston"), law, at("Stanton")] {
            assert_eq!(picked(&config, &snapshot), Some(expected.clone()));
            config.scenes.retain(|scene| scene.trigger != expected);
        }
        assert_eq!(picked(&config, &snapshot), None);
    }

    #[test]
    fn a_whole_star_system_is_known_under_both_of_its_names() {
        for name in ["Pyro", "Pyro System"] {
            let places = [place(name), place("Stanton Gateway")].to_vec();
            let snapshot = Snapshot { places, ..in_game() };
            let config = config([at("Stanton"), at("Pyro")]);
            assert_eq!(picked(&config, &snapshot), Some(at("Pyro")));
        }
    }

    #[test]
    fn gateways_with_the_same_name_are_told_apart() {
        let gateway = |system: &str| Trigger::Place {
            place: place("Stanton Gateway"),
            system: Some(system.to_owned()),
        };
        let config = config([gateway("Pyro"), gateway("Nyx")]);
        for system in ["Pyro", "Nyx"] {
            let places = [place(system), place("Stanton Gateway")].to_vec();
            let snapshot = Snapshot { places, ..in_game() };
            assert_eq!(picked(&config, &snapshot), Some(gateway(system)));
        }
    }

    #[test]
    fn music_for_one_ship_comes_before_the_radio() {
        let named = |text: &str| Trigger::Vehicle { text: text.to_owned() };
        let config = config([Trigger::Cockpit, named("Cutlass"), named("Cutlass Red")]);
        for (name, expected) in [
            ("Drake Cutlass Red", named("Cutlass Red")),
            ("Drake Cutlass Black", named("Cutlass")),
            ("Aegis Gladius", Trigger::Cockpit),
        ] {
            let vehicle = Some(Vehicle { name: name.to_owned(), ..Vehicle::default() });
            let snapshot = Snapshot { vehicle, in_cockpit: true, piloting: true, ..in_game() };
            assert_eq!(picked(&config, &snapshot), Some(expected));
        }
    }

    #[test]
    fn a_ground_vehicle_never_flies() {
        let config = config([Trigger::Space, Trigger::Atmosphere, Trigger::Landed]);
        for in_atmosphere in [false, true] {
            let ship = Snapshot { piloting: true, in_atmosphere, ..in_game() };
            assert!(picked(&config, &ship).is_some());
            for landed in [false, true] {
                let rover = Snapshot { driving: true, landed, ..ship.clone() };
                assert_eq!(picked(&config, &rover), None);
            }
        }
    }

    #[test]
    fn a_new_alignment_ends_the_music_of_the_arrival() {
        let config = config([Trigger::QuantumArrival, Trigger::QuantumPrepare]);
        let arrived = Snapshot { quantum_arrival: true, ..in_game() };
        assert_eq!(picked(&config, &arrived), Some(Trigger::QuantumArrival));
        let again = Snapshot { quantum_prepare: true, ..arrived };
        assert_eq!(picked(&config, &again), Some(Trigger::QuantumPrepare));
    }

    #[test]
    fn the_priority_decides_between_groups() {
        let snapshot = Snapshot {
            in_combat: true,
            activity: Some(Activity::Mining),
            places: vec![place("Stanton"), place("Yela")],
            ..in_game()
        };
        let mining = Trigger::Activity { activity: Activity::Mining };
        let mut config = config([at("Yela"), mining, Trigger::Combat]);
        assert_eq!(picked(&config, &snapshot), Some(Trigger::Combat));
        config.priority.insert(0, Group::Place);
        config.normalize();
        assert_eq!(picked(&config, &snapshot), Some(at("Yela")));
    }

    #[test]
    fn scenes_without_music_or_switched_off_are_skipped() {
        let snapshot = Snapshot { in_combat: true, ..in_game() };
        let mut config = config([Trigger::Combat, Trigger::Anywhere]);
        config.scenes[0].music.clear();
        assert_eq!(picked(&config, &snapshot), Some(Trigger::Anywhere));
        config.scenes[1].enabled = false;
        assert_eq!(picked(&config, &snapshot), None);
    }

    #[test]
    fn a_title_rule_beats_the_category() {
        let snapshot = Snapshot {
            mission: Some(Mission {
                title: "Tactical Strike Group Needed".to_owned(),
                category: MissionCategory::Combat,
                fight: true,
            }),
            ..in_game()
        };
        let title = Trigger::MissionTitle { text: "strike GROUP".to_owned() };
        let category = Trigger::Mission { category: MissionCategory::Combat };
        let mut config = config([Trigger::AnyMission, category.clone(), title.clone()]);
        for scene in &mut config.scenes {
            scene.combat_only = Some(false);
        }
        assert_eq!(picked(&config, &snapshot), Some(title));
        config.scenes.pop();
        assert_eq!(picked(&config, &snapshot), Some(category));
    }

    fn bounty(fight: bool) -> Snapshot {
        Snapshot {
            in_cockpit: true,
            mission: Some(Mission {
                title: "Neutralize UEE Threat".to_owned(),
                category: MissionCategory::Bounty,
                fight,
            }),
            ..in_game()
        }
    }

    #[test]
    fn bounty_music_waits_for_the_fight() {
        let hunt = Trigger::Mission { category: MissionCategory::Bounty };
        let mut config = config([Trigger::Cockpit, Trigger::Combat, hunt.clone()]);
        assert_eq!(picked(&config, &bounty(false)), Some(Trigger::Cockpit));
        assert_eq!(picked(&config, &bounty(true)), Some(hunt.clone()));
        // An ambush on the way is a fight as well.
        let ambush = Snapshot { in_combat: true, ..bounty(false) };
        assert_eq!(picked(&config, &ambush), Some(hunt.clone()));

        config.scenes[2].combat_only = Some(false);
        config.scenes.remove(0);
        assert_eq!(picked(&config, &bounty(false)), Some(hunt));
        assert_eq!(picked(&config, &bounty(true)), Some(Trigger::Combat));
    }

    #[test]
    fn a_fight_objective_counts_only_where_a_fight_is_possible() {
        let config = config([Trigger::Cockpit, Trigger::Combat]);
        assert_eq!(picked(&config, &bounty(true)), Some(Trigger::Combat));
        for calm in [
            Snapshot { armistice: true, ..bounty(true) },
            Snapshot { quantum_travel: true, ..bounty(true) },
        ] {
            assert_eq!(picked(&config, &calm), Some(Trigger::Cockpit));
            let attacked = Snapshot { in_combat: true, ..calm };
            assert_eq!(picked(&config, &attacked), Some(Trigger::Combat));
        }
    }

    #[test]
    fn menu_music_covers_loading_but_not_the_game() {
        let config = config([Trigger::MainMenu]);
        let snapshot = |session| Snapshot { session, ..Snapshot::default() };
        assert!(pick(&config, &snapshot(Session::MainMenu)).is_some());
        assert!(pick(&config, &snapshot(Session::Loading)).is_some());
        assert!(pick(&config, &snapshot(Session::InGame)).is_none());
        assert!(pick(&config, &snapshot(Session::Offline)).is_none());
    }

    #[test]
    fn flying_landing_and_floating_are_told_apart() {
        let config = config([Trigger::Space, Trigger::Atmosphere, Trigger::Landed, Trigger::Eva]);
        let mut snapshot = Snapshot { piloting: true, ..in_game() };
        assert_eq!(picked(&config, &snapshot), Some(Trigger::Space));
        snapshot.in_atmosphere = true;
        assert_eq!(picked(&config, &snapshot), Some(Trigger::Atmosphere));
        snapshot.landed = true;
        assert_eq!(picked(&config, &snapshot), Some(Trigger::Landed));
        let floating = Snapshot { movement: Movement::Eva, ..in_game() };
        assert_eq!(picked(&config, &floating), Some(Trigger::Eva));
    }

    #[test]
    fn the_radio_replaces_places_and_contracts_but_not_what_happens_in_the_seat() {
        let mut config = config([
            at("Yela"),
            Trigger::Space,
            Trigger::AnyMission,
            Trigger::Cockpit,
            Trigger::QuantumTravel,
            Trigger::Combat,
        ]);
        let walking = Snapshot {
            places: vec![place("Stanton"), place("Yela")],
            mission: Some(Mission {
                title: "Small Cargo Haul".to_owned(),
                category: MissionCategory::Hauling,
                fight: false,
            }),
            ..in_game()
        };
        assert_eq!(picked(&config, &walking), Some(Trigger::AnyMission));
        let seated = Snapshot { in_cockpit: true, piloting: true, ..walking };
        assert_eq!(picked(&config, &seated), Some(Trigger::Cockpit));
        let travelling = Snapshot { quantum_travel: true, ..seated };
        assert_eq!(picked(&config, &travelling), Some(Trigger::QuantumTravel));
        let attacked = Snapshot { in_combat: true, ..travelling.clone() };
        assert_eq!(picked(&config, &attacked), Some(Trigger::Combat));
        config.scenes.retain(|scene| scene.trigger != Trigger::QuantumTravel);
        assert_eq!(picked(&config, &travelling), Some(Trigger::Cockpit));
    }

    #[test]
    fn places_must_settle_and_combat_starts_at_once() {
        let config = config([at("Yela"), Trigger::Combat]);
        let mut director = Director::default();
        let start = Instant::now();
        let yela = Snapshot { places: vec![place("Stanton"), place("Yela")], ..in_game() };

        assert!(!director.update(&config, &yela, start));
        assert_eq!(director.deadline(), Some(start + SETTLE));
        assert!(!director.update(&config, &yela, start + SETTLE / 2));
        assert!(director.update(&config, &yela, start + SETTLE));
        assert_eq!(director.current(), Some(&at("Yela")));
        assert_eq!(director.deadline(), None);

        let fight = Snapshot { in_combat: true, ..yela };
        assert!(director.update(&config, &fight, start + SETTLE));
        assert_eq!(director.current(), Some(&Trigger::Combat));
    }

    #[test]
    fn a_short_visit_does_not_change_the_music() {
        let config = config([at("Yela"), at("Daymar")]);
        let mut director = Director::default();
        let start = Instant::now();
        let snapshot = |name| Snapshot { places: vec![place("Stanton"), place(name)], ..in_game() };
        director.update(&config, &snapshot("Yela"), start);
        director.update(&config, &snapshot("Yela"), start + SETTLE);
        let later = start + SETTLE * 2;
        assert!(!director.update(&config, &snapshot("Daymar"), later));
        assert!(!director.update(&config, &snapshot("Yela"), later + SETTLE / 2));
        assert!(!director.update(&config, &snapshot("Daymar"), later + SETTLE));
        assert_eq!(director.current(), Some(&at("Yela")));
    }

    #[test]
    fn a_pause_ends_with_the_next_scene() {
        let config = config([at("Yela"), Trigger::Combat]);
        let mut director = Director::default();
        let start = Instant::now();
        let yela = Snapshot { places: vec![place("Stanton"), place("Yela")], ..in_game() };
        director.update(&config, &yela, start);
        director.update(&config, &yela, start + SETTLE);

        director.set_paused(true);
        let on_foot = Snapshot { movement: Movement::OnFoot, ..yela.clone() };
        assert!(!director.update(&config, &on_foot, start + SETTLE));
        assert!(director.is_paused(), "the same music is still paused");

        let elsewhere = Snapshot { places: vec![place("Stanton")], ..in_game() };
        director.update(&config, &elsewhere, start + SETTLE);
        assert!(director.update(&config, &elsewhere, start + SETTLE * 2));
        assert_eq!(director.current(), None);
        assert!(director.is_paused(), "a moment without music triggers nothing");

        let fight = Snapshot { in_combat: true, ..elsewhere };
        assert!(director.update(&config, &fight, start + SETTLE * 2));
        assert!(!director.is_paused());
    }

    #[test]
    fn changed_settings_count_at_once_and_end_no_pause() {
        let mut director = Director::default();
        let start = Instant::now();
        let yela = Snapshot { places: vec![place("Stanton"), place("Yela")], ..in_game() };
        let before = config([Trigger::Anywhere]);
        director.update(&before, &yela, start);
        director.update(&before, &yela, start + SETTLE);

        director.set_paused(true);
        let after = config([Trigger::Anywhere, at("Yela"), Trigger::Combat]);
        director.reconsider(&after, &yela);
        assert_eq!(director.current(), Some(&at("Yela")));
        assert!(director.is_paused());

        // The game has just led somewhere else. That still settles and ends the pause then.
        let elsewhere = Snapshot { places: vec![place("Stanton")], ..in_game() };
        let later = start + SETTLE * 2;
        director.update(&after, &elsewhere, later);
        director.reconsider(&after, &elsewhere);
        assert_eq!(director.current(), Some(&at("Yela")));
        assert!(director.update(&after, &elsewhere, later + SETTLE));
        assert_eq!(director.current(), Some(&Trigger::Anywhere));
        assert!(!director.is_paused());
    }

    #[test]
    fn the_music_stops_at_once_when_the_game_ends() {
        let config = config([Trigger::Anywhere]);
        let mut director = Director::default();
        let start = Instant::now();
        director.update(&config, &in_game(), start);
        assert!(director.update(&config, &in_game(), start + SETTLE));
        assert!(director.update(&config, &Snapshot::default(), start + SETTLE));
        assert_eq!(director.current(), None);
    }
}
