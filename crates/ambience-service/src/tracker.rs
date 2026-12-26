//! Turns telemetry frames into a [`Snapshot`].

use std::time::{Duration, Instant};

use ambience_core::{
    mission,
    snapshot::{Activity, Life, Mission, Movement, Place, Session, Snapshot, Vehicle},
};
use sc_telemetry_client::ContractLatch;
use sc_telemetry_proto::v1::{
    ActorCrewRole, ActorFrame, ActorLocomotionState, ActorOperatorMode, GameState, Gauge,
    LocationName, QuantumTravelState, TelemetryStreamResponse, VehicleMasterMode, VehicleState,
    VehicleType, game_event::GameEventType, vehicle_annunciator::AnnunciatorState,
};

use crate::{ship::Ship, trip::Trip};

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

/// Health or oxygen below this share are low.
const WEAK: f32 = 0.3;
/// They are fine again above this share, so the music doesn't change back and forth.
const RECOVERED: f32 = 0.4;
/// The rate from which the game's own telemetry viewer warns of radiation.
const RADIATION: f32 = 0.3;
/// The temperatures in °C from which the telemetry viewer shows cold and heat.
const COLD: f32 = -20.0;
const HOT: f32 = 40.0;

#[derive(Default)]
pub struct Tracker {
    contract: ContractLatch,
    mission: Option<Mission>,
    combat_until: Option<Instant>,
    life: Life,
    health: Option<f32>,
    ship: Option<Ship>,
    trip: Trip,
    weak: bool,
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
            self.trip = Trip::default();
            self.weak = false;
            return Snapshot { session, ..Snapshot::default() };
        }

        self.follow_life(&frame);
        if self.is_fighting(&frame, now) {
            self.combat_until = Some(now + COMBAT_HOLD);
        }

        self.weak = is_weak(&frame, if self.weak { RECOVERED } else { WEAK });

        let vehicle = frame.vehicle.take().and_then(|vehicle| vehicle.state);
        self.trip.follow(vehicle.as_ref().and_then(|v| v.quantum_travel.as_ref()), now);
        let mut snapshot = Snapshot {
            session,
            life: self.life,
            weak: self.weak,
            in_combat: self.combat_until.is_some_and(|until| now < until),
            mission: self.mission.clone(),
            ..Snapshot::default()
        };
        snapshot.activity = activity(&frame, vehicle.as_ref());
        if let Some(vehicle) = vehicle {
            read_vehicle(vehicle, &mut snapshot);
        }
        if let Some(actor) = frame.actor.take() {
            read_actor(actor, &mut snapshot);
        }
        // Whoever lands, drives or uses a seat mode has settled in at the destination.
        if snapshot.landed || snapshot.driving || snapshot.activity.is_some() {
            self.trip.settle();
        }
        snapshot.quantum_arrival = self.trip.has_just_arrived(now);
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
        let working = activity(frame, vehicle).is_some_and(Activity::is_work);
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
    share(frame.actor.as_ref()?.vitals.as_ref()?.health.as_ref()?)
}

fn share(gauge: &Gauge) -> Option<f32> {
    (gauge.max > 0.0).then(|| gauge.current / gauge.max)
}

fn is_weak(frame: &TelemetryStreamResponse, limit: f32) -> bool {
    let vitals = frame.actor.as_ref().and_then(|actor| actor.vitals.as_ref());
    vitals.is_some_and(|vitals| {
        // An empty gauge is one that the game doesn't fill, or the player is down already.
        let low = |gauge: &Gauge| share(gauge).is_some_and(|share| share > 0.0 && share < limit);
        [&vitals.health, &vitals.oxygen].into_iter().flatten().any(low)
    })
}

fn in_armistice(frame: &TelemetryStreamResponse) -> bool {
    let state = frame.actor.as_ref().and_then(|actor| actor.state.as_ref());
    state.and_then(|state| state.location.as_ref()).is_some_and(|location| location.armistice_zone)
}

fn activity(frame: &TelemetryStreamResponse, vehicle: Option<&VehicleState>) -> Option<Activity> {
    let state = frame.actor.as_ref().and_then(|actor| actor.state.as_ref());
    let mode = match state.map(|state| state.operator_mode()) {
        Some(ActorOperatorMode::Mining) => Some(Activity::Mining),
        Some(ActorOperatorMode::Salvage) => Some(Activity::Salvage),
        Some(ActorOperatorMode::Refuel) => Some(Activity::Refueling),
        Some(ActorOperatorMode::Scanning) => Some(Activity::Scanning),
        Some(ActorOperatorMode::Turret) => Some(Activity::Turret),
        _ => None,
    };
    let gunner = frame.turret.is_some()
        || state.is_some_and(|state| state.crew_role() == ActorCrewRole::Gunner);
    let hidden = vehicle
        .and_then(|vehicle| vehicle.master_mode.as_ref())
        .is_some_and(|master| master.mode() == VehicleMasterMode::Stealth);
    mode.or(gunner.then_some(Activity::Turret)).or(hidden.then_some(Activity::Stealth))
}

fn read_vehicle(vehicle: VehicleState, snapshot: &mut Snapshot) {
    snapshot.piloting = true;
    snapshot.in_cockpit = true;
    snapshot.driving =
        matches!(vehicle.r#type(), VehicleType::Ground | VehicleType::Gravlev | VehicleType::Boat);
    let quantum = vehicle.quantum_travel.as_ref().map(|quantum| quantum.state());
    snapshot.quantum_prepare = quantum == Some(QuantumTravelState::Aligning);
    snapshot.quantum_travel = quantum == Some(QuantumTravelState::Traveling);
    if let Some(flight) = &vehicle.flight {
        snapshot.landed = flight.state.as_ref().is_some_and(|state| state.is_landed);
        snapshot.in_atmosphere = flight
            .instruments
            .as_ref()
            .is_some_and(|instruments| instruments.atmospheric_density > ATMOSPHERE_DENSITY);
    }
    snapshot.vehicle = Some(Vehicle {
        name: vehicle.name,
        manufacturer: vehicle.manufacturer,
        class_name: vehicle.class_name,
    });
}

fn read_actor(actor: ActorFrame, snapshot: &mut Snapshot) {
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
    snapshot.wanted = state.crime_stat > 0;
    if let Some(environment) = actor.environment {
        snapshot.radiation = environment.ambient_radiation_rate >= RADIATION;
        // A cabin keeps the weather out, and space is always cold.
        let walking = snapshot.movement == Movement::OnFoot;
        snapshot.hot = walking && environment.external_temperature >= HOT;
        snapshot.cold = walking && environment.external_temperature <= COLD;
    }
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
        ActorContract, ActorEnvironment, ActorLocation, ActorState, ActorVitals, ContractDetails,
        ContractObjective, EventsFrame, ForceFeedbackFrame, GameEvent, GameFrame,
        VehicleAnnunciator, VehicleFlight, VehicleFlightState, VehicleFrame,
        VehicleMasterModeState, VehicleQuantumTravel, VehicleShields,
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

    fn with_vehicle(state: VehicleState) -> TelemetryStreamResponse {
        TelemetryStreamResponse { vehicle: Some(VehicleFrame { state: Some(state) }), ..frame() }
    }

    fn with_drive(state: QuantumTravelState) -> VehicleState {
        let quantum_travel =
            Some(VehicleQuantumTravel { state: state.into(), ..Default::default() });
        VehicleState { quantum_travel, ..Default::default() }
    }

    #[test]
    fn a_quantum_travel_has_a_beginning_and_an_end() {
        let mut tracker = Tracker::default();
        let now = Instant::now();
        let mut read = |state| {
            let snapshot = tracker.absorb(with_vehicle(with_drive(state)), now);
            (snapshot.quantum_prepare, snapshot.quantum_travel, snapshot.quantum_arrival)
        };
        assert_eq!(read(QuantumTravelState::Idle), (false, false, false));
        assert_eq!(read(QuantumTravelState::Aligning), (true, false, false));
        assert_eq!(read(QuantumTravelState::Traveling), (false, true, false));
        assert_eq!(read(QuantumTravelState::Cooldown), (false, false, true));
    }

    #[test]
    fn the_first_thing_to_do_ends_an_arrival_for_good() {
        let now = Instant::now();
        let idle = || with_vehicle(with_drive(QuantumTravelState::Idle));
        let returns = |event: TelemetryStreamResponse| {
            let mut tracker = Tracker::default();
            for state in [QuantumTravelState::Traveling, QuantumTravelState::Cooldown] {
                tracker.absorb(with_vehicle(with_drive(state)), now);
            }
            assert!(tracker.absorb(idle(), now).quantum_arrival);
            tracker.absorb(event, now);
            tracker.absorb(idle(), now).quantum_arrival
        };
        assert!(returns(idle()));

        let mut landed = with_drive(QuantumTravelState::Idle);
        let state = Some(VehicleFlightState { is_landed: true, ..Default::default() });
        landed.flight = Some(VehicleFlight { state, ..Default::default() });
        assert!(!returns(with_vehicle(landed)));

        let mut mining = idle();
        actor(&mut mining).operator_mode = Some(ActorOperatorMode::Mining.into());
        assert!(!returns(mining));

        let rover = VehicleState { r#type: VehicleType::Ground.into(), ..Default::default() };
        assert!(!returns(with_vehicle(rover)));
    }

    #[test]
    fn a_vehicle_is_read_with_its_name_and_kind() {
        let read = |kind: VehicleType| {
            let name = "Tumbril Cyclone".to_owned();
            let state = VehicleState { name, r#type: kind.into(), ..Default::default() };
            Tracker::default().absorb(with_vehicle(state), Instant::now())
        };
        assert_eq!(read(VehicleType::Ground).vehicle.expect("is driven").name, "Tumbril Cyclone");
        assert!(read(VehicleType::Ground).driving);
        assert!(read(VehicleType::Gravlev).driving);
        assert!(!read(VehicleType::Spaceship).driving);
        assert_eq!(Tracker::default().absorb(frame(), Instant::now()).vehicle, None);
    }

    #[test]
    fn turrets_scanning_and_stealth_are_activities_that_allow_a_fight() {
        let seat = |change: &dyn Fn(&mut ActorState), mode: VehicleMasterMode| {
            let master_mode = Some(VehicleMasterModeState { mode: mode.into(), spooled: true });
            let mut input = with_vehicle(VehicleState { master_mode, ..Default::default() });
            input.force_feedback = Some(ForceFeedbackFrame { gunfire: 0.5, ..Default::default() });
            change(actor(&mut input));
            let snapshot = Tracker::default().absorb(input, Instant::now());
            assert_eq!(snapshot.in_combat, snapshot.activity != Some(Activity::Mining));
            snapshot.activity
        };
        let mode = |mode: ActorOperatorMode| {
            move |actor: &mut ActorState| actor.operator_mode = Some(mode.into())
        };
        let (scm, stealth) = (VehicleMasterMode::Scm, VehicleMasterMode::Stealth);
        assert_eq!(seat(&|_| {}, scm), None);
        assert_eq!(seat(&|_| {}, stealth), Some(Activity::Stealth));
        assert_eq!(seat(&mode(ActorOperatorMode::Mining), stealth), Some(Activity::Mining));
        assert_eq!(seat(&mode(ActorOperatorMode::Scanning), scm), Some(Activity::Scanning));
        assert_eq!(seat(&mode(ActorOperatorMode::Turret), scm), Some(Activity::Turret));
        let gunner = |actor: &mut ActorState| actor.crew_role = ActorCrewRole::Gunner.into();
        assert_eq!(seat(&gunner, scm), Some(Activity::Turret));
    }

    #[test]
    fn weakness_starts_below_one_limit_and_ends_above_a_higher_one() {
        let mut tracker = Tracker::default();
        let now = Instant::now();
        for (health, weak) in
            [(0.5, false), (0.35, false), (0.29, true), (0.35, true), (0.41, false)]
        {
            assert_eq!(tracker.absorb(with_health(health), now).weak, weak, "{health}");
        }
        let mut breathless = with_health(1.0);
        let vitals = breathless.actor.as_mut().and_then(|actor| actor.vitals.as_mut());
        vitals.expect("has vitals").oxygen = Some(Gauge { current: 20.0, max: 100.0 });
        assert!(tracker.absorb(breathless, now).weak);
        // A gauge that the game doesn't fill says nothing.
        assert!(!Tracker::default().absorb(with_health(0.0), now).weak);
    }

    #[test]
    fn the_weather_counts_on_foot_but_radiation_counts_everywhere() {
        let read = |locomotion: ActorLocomotionState, external_temperature, rate| {
            let mut input = frame();
            actor(&mut input).locomotion = locomotion.into();
            input.actor.as_mut().expect("has an actor").environment = Some(ActorEnvironment {
                external_temperature,
                ambient_radiation_rate: rate,
                ..Default::default()
            });
            let snapshot = Tracker::default().absorb(input, Instant::now());
            (snapshot.hot, snapshot.cold, snapshot.radiation)
        };
        let (walking, seated) = (ActorLocomotionState::OnFoot, ActorLocomotionState::Seated);
        assert_eq!(read(walking, 20.0, 0.0), (false, false, false));
        assert_eq!(read(walking, 80.0, 0.0), (true, false, false));
        assert_eq!(read(walking, -60.0, 0.0), (false, true, false));
        assert_eq!(read(seated, -60.0, 0.5), (false, false, true));
        assert_eq!(read(ActorLocomotionState::Eva, -200.0, 0.0), (false, false, false));
    }

    #[test]
    fn a_crime_stat_makes_the_player_wanted() {
        let mut input = frame();
        assert!(!Tracker::default().absorb(input.clone(), Instant::now()).wanted);
        actor(&mut input).crime_stat = 2;
        assert!(Tracker::default().absorb(input, Instant::now()).wanted);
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
