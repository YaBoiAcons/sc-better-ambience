//! Turns telemetry frames into a [`Snapshot`].

use std::time::{Duration, Instant};

use ambience_core::{
    mission,
    snapshot::{Activity, Life, Mission, Movement, Place, Session, Snapshot},
};
use sc_telemetry_client::ContractLatch;
use sc_telemetry_proto::v1::{
    ActorCrewRole, ActorFrame, ActorLocomotionState, ActorOperatorMode, GameState, LocationName,
    QuantumTravelState, TelemetryStreamResponse, VehicleState, game_event::GameEventType,
    vehicle_annunciator::AnnunciatorState,
};

use crate::ship::Ship;

/// A fight counts as over when nothing has happened for this long.
const COMBAT_HOLD: Duration = Duration::from_secs(25);
/// Losing this share of health within one frame on foot counts as being attacked. Hunger,
/// bleeding and suffocation drain health far more slowly.
const HIT_HEALTH_LOSS: f32 = 0.04;
/// Weapon recoil above this value counts as firing. Star Citizen 5.0 doesn't fill it yet.
const GUNFIRE_THRESHOLD: f32 = 0.02;
/// Air density in kg/m³ from which a vehicle counts as flying in an atmosphere.
const ATMOSPHERE_DENSITY: f32 = 0.01;
/// The game reports no "revived" event. Regaining this share of health ends the downed state.
const REVIVED_HEALTH_GAIN: f32 = 0.1;

#[derive(Default)]
pub struct Tracker {
    contract: ContractLatch,
    mission: Option<Mission>,
    combat_until: Option<Instant>,
    life: Life,
    health: Option<f32>,
    ship: Option<Ship>,
    lowest_health_while_downed: f32,
}

impl Tracker {
    pub fn absorb(&mut self, mut frame: TelemetryStreamResponse, now: Instant) -> Snapshot {
        if self.contract.absorb(&frame) {
            self.mission = self.read_mission();
        }
        let session = match frame.game.as_ref().map(|game| game.state()) {
            Some(GameState::InGame) => Session::InGame,
            Some(GameState::Loading) => Session::Loading,
            _ => Session::MainMenu,
        };
        if session != Session::InGame {
            self.combat_until = None;
            self.life = Life::Alive;
            self.health = None;
            self.ship = None;
            return Snapshot { session, ..Snapshot::default() };
        }

        self.follow_life(&frame);
        if self.is_fighting(&frame, now) {
            self.combat_until = Some(now + COMBAT_HOLD);
        }

        let vehicle = frame.vehicle.take().and_then(|vehicle| vehicle.state);
        let mut snapshot = Snapshot {
            session,
            life: self.life,
            in_combat: self.combat_until.is_some_and(|until| now < until),
            mission: self.mission.clone(),
            ..Snapshot::default()
        };
        if let Some(vehicle) = &vehicle {
            read_vehicle(vehicle, &mut snapshot);
        }
        if let Some(actor) = frame.actor.take() {
            read_actor(actor, &mut snapshot);
        }
        snapshot
    }

    fn read_mission(&self) -> Option<Mission> {
        let details = self.contract.current()?.details.as_deref()?;
        let objective = details.current_objective.as_ref().map_or("", |o| o.text.as_str());
        // Some contracts show "Neutralize Target" from the start, next to the way there. The fight
        // begins when that first part is done.
        let arrived = details.objectives_completed > 0 || details.objectives_total <= 1;
        Some(Mission {
            title: details.title.clone(),
            category: mission::classify(&details.title, objective),
            fight: arrived && mission::is_fight(objective),
        })
    }

    fn follow_life(&mut self, frame: &TelemetryStreamResponse) {
        for event in frame.events.iter().flat_map(|events| &events.events) {
            match event.r#type() {
                GameEventType::ActorDead => self.life = Life::Dead,
                GameEventType::ActorDowned if self.life == Life::Alive => {
                    self.life = Life::Downed;
                    self.lowest_health_while_downed = 1.0;
                }
                GameEventType::ActorSpawn | GameEventType::ActorRespawn => {
                    self.life = Life::Alive;
                    self.combat_until = None;
                    self.health = None;
                }
                _ => {}
            }
        }
        if self.life == Life::Downed
            && let Some(health) = health(frame)
        {
            self.lowest_health_while_downed = self.lowest_health_while_downed.min(health);
            if health >= self.lowest_health_while_downed + REVIVED_HEALTH_GAIN {
                self.life = Life::Alive;
            }
        }
    }

    fn is_fighting(&mut self, frame: &TelemetryStreamResponse, now: Instant) -> bool {
        let health = health(frame);
        let lost = match (self.health, health) {
            (Some(before), Some(after)) => before - after,
            _ => 0.0,
        };
        self.health = health;

        let vehicle = frame.vehicle.as_ref().and_then(|vehicle| vehicle.state.as_ref());
        if vehicle.is_none() {
            self.ship = None;
        }
        let attacked = vehicle.is_some_and(|vehicle| {
            let ship = self.ship.get_or_insert_default();
            ship.is_attacked(vehicle, frame.weapons.as_ref(), now)
        });
        if self.life == Life::Dead {
            return false;
        }

        let warned = vehicle
            .and_then(|vehicle| vehicle.annunciators.as_ref())
            .is_some_and(|lamps| is_lit(lamps.hit()) || is_lit(lamps.misl()));
        // Mining and salvage tools may report recoil as well, and a bursting rock costs shields.
        let working = activity(frame.actor.as_ref()).is_some();
        let firing = !working
            && frame.force_feedback.as_ref().is_some_and(|f| f.gunfire > GUNFIRE_THRESHOLD);
        // Nobody can shoot in an armistice zone, but ships bump into things there.
        let attacked = attacked && !working && !in_armistice(frame);
        let wounded = vehicle.is_none() && lost >= HIT_HEALTH_LOSS;
        warned || firing || attacked || wounded
    }
}

fn is_lit(state: AnnunciatorState) -> bool {
    !matches!(
        state,
        AnnunciatorState::Unspecified | AnnunciatorState::Nominal | AnnunciatorState::Off
    )
}

/// Health from 0.0 to 1.0.
fn health(frame: &TelemetryStreamResponse) -> Option<f32> {
    let health = frame.actor.as_ref()?.vitals.as_ref()?.health.as_ref()?;
    (health.max > 0.0).then(|| health.current / health.max)
}

fn in_armistice(frame: &TelemetryStreamResponse) -> bool {
    let state = frame.actor.as_ref().and_then(|actor| actor.state.as_ref());
    state.and_then(|state| state.location.as_ref()).is_some_and(|location| location.armistice_zone)
}

fn activity(actor: Option<&ActorFrame>) -> Option<Activity> {
    let mode = actor?.state.as_ref()?.operator_mode?;
    match ActorOperatorMode::try_from(mode).ok()? {
        ActorOperatorMode::Mining => Some(Activity::Mining),
        ActorOperatorMode::Salvage => Some(Activity::Salvage),
        ActorOperatorMode::Refuel => Some(Activity::Refueling),
        _ => None,
    }
}

fn read_vehicle(vehicle: &VehicleState, snapshot: &mut Snapshot) {
    snapshot.piloting = true;
    snapshot.in_cockpit = true;
    snapshot.quantum_travel = vehicle
        .quantum_travel
        .as_ref()
        .is_some_and(|quantum| quantum.state() == QuantumTravelState::Traveling);
    if let Some(flight) = &vehicle.flight {
        snapshot.landed = flight.state.as_ref().is_some_and(|state| state.is_landed);
        snapshot.in_atmosphere = flight
            .instruments
            .as_ref()
            .is_some_and(|instruments| instruments.atmospheric_density > ATMOSPHERE_DENSITY);
    }
}

fn read_actor(actor: ActorFrame, snapshot: &mut Snapshot) {
    snapshot.activity = activity(Some(&actor));
    let Some(state) = actor.state else { return };
    snapshot.movement = match state.locomotion() {
        ActorLocomotionState::OnFoot => Movement::OnFoot,
        ActorLocomotionState::Eva => Movement::Eva,
        ActorLocomotionState::Seated => Movement::Seated,
        ActorLocomotionState::Unspecified => Movement::Unknown,
    };
    // Chairs, benches and beds are seats without a crew role.
    snapshot.in_cockpit |=
        snapshot.movement == Movement::Seated && state.crew_role() != ActorCrewRole::Unspecified;
    if let Some(location) = state.location {
        snapshot.armistice = location.armistice_zone;
        snapshot.jurisdiction = location.jurisdiction.map(place);
        snapshot.places = location.hierarchy.into_iter().map(place).collect();
    }
}

fn place(name: LocationName) -> Place {
    Place { id: name.id, name: name.display_name }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ambience_core::mission::MissionCategory;
    use sc_telemetry_proto::v1::{
        ActorContract, ActorLocation, ActorState, ActorVitals, ContractDetails, ContractObjective,
        EventsFrame, ForceFeedbackFrame, GameEvent, GameFrame, Gauge, VehicleAnnunciator,
        VehicleFrame, VehicleShields,
    };

    fn frame() -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            game: Some(GameFrame { state: GameState::InGame.into(), ..Default::default() }),
            actor: Some(ActorFrame { state: Some(ActorState::default()), ..Default::default() }),
            ..Default::default()
        }
    }

    fn actor(frame: &mut TelemetryStreamResponse) -> &mut ActorState {
        frame.actor.as_mut().and_then(|actor| actor.state.as_mut()).expect("has an actor")
    }

    fn with_health(share: f32) -> TelemetryStreamResponse {
        let mut frame = frame();
        frame.actor.as_mut().expect("has an actor").vitals = Some(ActorVitals {
            health: Some(Gauge { current: share * 100.0, max: 100.0 }),
            ..Default::default()
        });
        frame
    }

    fn with_event(kind: GameEventType) -> TelemetryStreamResponse {
        let mut frame = frame();
        frame.events = Some(EventsFrame { events: vec![GameEvent { r#type: kind.into() }] });
        frame
    }

    #[test]
    fn the_menu_hides_everything_else() {
        let mut tracker = Tracker::default();
        let mut menu = frame();
        menu.game.as_mut().expect("has a game").state = GameState::FrontEnd.into();
        actor(&mut menu).location =
            Some(ActorLocation { armistice_zone: true, ..Default::default() });
        let snapshot = tracker.absorb(menu, Instant::now());
        assert_eq!(snapshot, Snapshot { session: Session::MainMenu, ..Snapshot::default() });
    }

    #[test]
    fn location_and_seat_are_read() {
        let name = |id: &str, name: &str| LocationName { id: id.into(), display_name: name.into() };
        let mut input = frame();
        actor(&mut input).location = Some(ActorLocation {
            hierarchy: vec![name("Stanton", "Stanton"), name("Stanton2c", "Yela")],
            jurisdiction: Some(name("CRU", "Crusader Industries")),
            armistice_zone: true,
        });
        actor(&mut input).operator_mode = Some(ActorOperatorMode::Mining.into());
        actor(&mut input).locomotion = ActorLocomotionState::Seated.into();
        let snapshot = Tracker::default().absorb(input, Instant::now());
        assert_eq!(snapshot.places[1], Place { id: "Stanton2c".into(), name: "Yela".into() });
        assert_eq!(snapshot.jurisdiction.expect("has law").name, "Crusader Industries");
        assert_eq!(snapshot.activity, Some(Activity::Mining));
        assert_eq!(snapshot.movement, Movement::Seated);
        assert!(snapshot.armistice);
    }

    #[test]
    fn a_crew_seat_is_a_cockpit_but_a_chair_is_not() {
        let cockpit = |role: ActorCrewRole| {
            let mut input = frame();
            actor(&mut input).locomotion = ActorLocomotionState::Seated.into();
            actor(&mut input).crew_role = role.into();
            Tracker::default().absorb(input, Instant::now()).in_cockpit
        };
        assert!(cockpit(ActorCrewRole::Pilot));
        assert!(cockpit(ActorCrewRole::Gunner));
        assert!(cockpit(ActorCrewRole::Crew));
        assert!(!cockpit(ActorCrewRole::Unspecified));

        let mut flying = frame();
        flying.vehicle = Some(VehicleFrame { state: Some(VehicleState::default()) });
        assert!(Tracker::default().absorb(flying, Instant::now()).in_cockpit);
    }

    #[test]
    fn a_missile_warning_starts_a_fight_that_ends_after_a_while() {
        let mut tracker = Tracker::default();
        let start = Instant::now();
        let mut warning = frame();
        warning.vehicle = Some(VehicleFrame {
            state: Some(VehicleState {
                annunciators: Some(VehicleAnnunciator {
                    misl: AnnunciatorState::MajorFlashing.into(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        });
        assert!(tracker.absorb(warning, start).in_combat);
        assert!(tracker.absorb(frame(), start + COMBAT_HOLD / 2).in_combat);
        assert!(!tracker.absorb(frame(), start + COMBAT_HOLD).in_combat);
    }

    #[test]
    fn firing_is_a_fight_but_a_mining_laser_is_not() {
        let mut firing = frame();
        firing.force_feedback = Some(ForceFeedbackFrame { gunfire: 0.5, ..Default::default() });
        let mut mining = firing.clone();
        actor(&mut mining).operator_mode = Some(ActorOperatorMode::Mining.into());
        assert!(Tracker::default().absorb(firing, Instant::now()).in_combat);
        assert!(!Tracker::default().absorb(mining, Instant::now()).in_combat);
    }

    #[test]
    fn falling_shields_are_a_fight_but_not_while_mining_or_in_an_armistice_zone() {
        let fights = |change: &dyn Fn(&mut ActorState)| {
            let mut tracker = Tracker::default();
            let start = Instant::now();
            let with_shields = |level| {
                let mut input = frame();
                change(actor(&mut input));
                let shields = Some(VehicleShields { level, ..Default::default() });
                let state = Some(VehicleState { shields, ..Default::default() });
                input.vehicle = Some(VehicleFrame { state });
                input
            };
            for seconds in [0, 9] {
                let now = start + Duration::from_secs(seconds);
                assert!(!tracker.absorb(with_shields(1.0), now).in_combat);
            }
            let hit = start + Duration::from_secs(10);
            let fight = tracker.absorb(with_shields(0.8), hit).in_combat;
            assert!(!tracker.absorb(with_shields(0.8), hit + COMBAT_HOLD).in_combat);
            fight
        };
        assert!(fights(&|_| {}));
        assert!(!fights(&|actor| actor.operator_mode = Some(ActorOperatorMode::Mining.into())));
        assert!(!fights(&|actor| {
            actor.location = Some(ActorLocation { armistice_zone: true, ..Default::default() });
        }));
    }

    #[test]
    fn a_sudden_wound_is_a_fight_but_slow_loss_is_not() {
        let mut tracker = Tracker::default();
        let now = Instant::now();
        for health in [1.0, 0.99, 0.97, 0.95] {
            assert!(!tracker.absorb(with_health(health), now).in_combat);
        }
        assert!(tracker.absorb(with_health(0.8), now).in_combat);
    }

    #[test]
    fn downed_ends_with_new_health_and_death_ends_with_a_respawn() {
        let mut tracker = Tracker::default();
        let now = Instant::now();
        assert_eq!(tracker.absorb(with_event(GameEventType::ActorDowned), now).life, Life::Downed);
        assert_eq!(tracker.absorb(with_health(0.05), now).life, Life::Downed);
        assert_eq!(tracker.absorb(with_health(0.5), now).life, Life::Alive);

        assert_eq!(tracker.absorb(with_event(GameEventType::ActorDead), now).life, Life::Dead);
        assert_eq!(tracker.absorb(with_health(1.0), now).life, Life::Dead);
        assert_eq!(tracker.absorb(with_event(GameEventType::ActorRespawn), now).life, Life::Alive);
    }

    #[test]
    fn a_contract_turns_into_a_fight_on_arrival() {
        let fight = |objective: &str, objectives_completed, objectives_total| {
            let mut input = frame();
            actor(&mut input).tracked_contract = Some(ActorContract {
                revision: 1,
                details: Some(ContractDetails {
                    title: "Neutralize UEE Threat".into(),
                    current_objective: Some(ContractObjective { text: objective.into() }),
                    objectives_completed,
                    objectives_total,
                    ..Default::default()
                }),
            });
            let snapshot = Tracker::default().absorb(input, Instant::now());
            snapshot.mission.expect("is tracked").fight
        };
        assert!(!fight("Go to an asteroid mining base to find the Target.", 0, 1));
        assert!(!fight("Neutralize Target", 0, 2));
        assert!(fight("Neutralize Target", 1, 2));
        assert!(fight("Neutralize Target", 1, 3));
        assert!(fight("Protect the Ship", 0, 1));
        assert!(!fight("Return to Asteroid Mining Base", 1, 2));
    }

    #[test]
    fn the_mission_stays_while_only_its_revision_is_sent() {
        let mut tracker = Tracker::default();
        let contract = |details| Some(ActorContract { revision: 3, details });
        let mut first = frame();
        actor(&mut first).tracked_contract = contract(Some(ContractDetails {
            title: "Small Cargo Haul".into(),
            ..Default::default()
        }));
        let mut second = frame();
        actor(&mut second).tracked_contract = contract(None);

        tracker.absorb(first, Instant::now());
        let mission = tracker.absorb(second, Instant::now()).mission.expect("is kept");
        assert_eq!(mission.title, "Small Cargo Haul");
        assert_eq!(mission.category, MissionCategory::Hauling);
        assert_eq!(tracker.absorb(frame(), Instant::now()).mission, None);
    }
}
