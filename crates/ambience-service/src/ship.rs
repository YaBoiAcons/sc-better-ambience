//! Notices from the readings of a ship that somebody attacks it.

use std::time::{Duration, Instant};

use sc_telemetry_proto::v1::{
    QuantumTravelState, VehicleComponentDeploymentState as Deployment, VehicleState, WeaponsFrame,
};

/// Losing this share of the shields within [`WINDOW`] counts as an attack.
const SHIELD_LOSS: f32 = 0.02;
/// Losing this share of the ship's health within [`WINDOW`] counts as an attack.
const HEALTH_LOSS: f32 = 0.01;
/// Slower losses, such as wear, never add up to an attack.
const WINDOW: Duration = Duration::from_secs(10);
/// Shields also fall when they lose power or when the ship changes its mode. The readings count
/// again this long after such a change.
const SETTLE: Duration = Duration::from_secs(5);

/// Follows one ship. Start with a new one when the player leaves the seat.
#[derive(Default)]
pub struct Ship {
    setup: Option<Setup>,
    settled: Option<Instant>,
    shields: Reading,
    health: Reading,
    countermeasures: Option<u32>,
}

impl Ship {
    pub fn is_attacked(
        &mut self,
        vehicle: &VehicleState,
        weapons: Option<&WeaponsFrame>,
        now: Instant,
    ) -> bool {
        let setup = Setup::of(vehicle);
        let flying = !setup.changing_mode && !setup.quantum_travel && !setup.landing;
        if self.setup.as_ref() != Some(&setup) {
            self.setup = Some(setup);
            self.settled = Some(now + SETTLE);
        }

        // Every reading is followed all the time, so nothing old counts once the ship has settled.
        let shields = vehicle.shields.as_ref().map(|shields| shields.level);
        let shot = self.shields.falls(shields, SHIELD_LOSS, now);
        let damaged = self.health.falls(vehicle.health, HEALTH_LOSS, now);
        let left = weapons.map(|weapons| weapons.countermeasures.iter().map(|c| c.amount).sum());
        let launched = matches!((self.countermeasures, left), (Some(old), Some(new)) if new < old);
        self.countermeasures = left;

        let settled = self.settled.is_some_and(|settled| now >= settled);
        flying && settled && (shot || damaged || launched)
    }
}

/// Everything that moves the readings without an attack.
#[derive(PartialEq)]
struct Setup {
    class_name: String,
    mode: i32,
    changing_mode: bool,
    shields_powered: bool,
    quantum_travel: bool,
    landing: bool,
}

impl Setup {
    fn of(vehicle: &VehicleState) -> Self {
        let mode = vehicle.master_mode.as_ref();
        let state = vehicle.flight.as_ref().and_then(|flight| flight.state.as_ref());
        Self {
            class_name: vehicle.class_name.clone(),
            mode: mode.map_or(0, |mode| mode.mode),
            changing_mode: mode.is_some_and(|mode| !mode.spooled),
            shields_powered: vehicle.power.as_ref().is_none_or(|power| {
                power.powerplants && power.shield_generators && power.shield_emitters
            }),
            quantum_travel: vehicle
                .quantum_travel
                .as_ref()
                .is_some_and(|quantum| quantum.state() == QuantumTravelState::Traveling),
            // Touching the ground costs some shields as well. Nobody fights with the gear out.
            landing: state.is_some_and(|state| {
                state.is_landed
                    || !matches!(state.gear(), Deployment::Unspecified | Deployment::Retracted)
            }),
        }
    }
}

/// A value from 0.0 to 1.0 that only matters when it falls quickly.
#[derive(Default)]
struct Reading(Option<(f32, Instant)>);

impl Reading {
    /// Compares the value with a mark that sinks by `limit` within [`WINDOW`]. A new mark is set
    /// after each loss, so a long fight is noticed again and again and ends with the last loss.
    fn falls(&mut self, value: Option<f32>, limit: f32, now: Instant) -> bool {
        let Some(value) = value else {
            self.0 = None;
            return false;
        };
        let mark = self.0.map_or(value, |(mark, before)| {
            let passed = now.saturating_duration_since(before);
            (mark - limit * passed.as_secs_f32() / WINDOW.as_secs_f32()).max(value)
        });
        let falls = mark - value >= limit;
        self.0 = Some((if falls { value } else { mark }, now));
        falls
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{
        Countermeasures, VehicleFlight, VehicleFlightState, VehicleMasterMode,
        VehicleMasterModeState, VehiclePowerState, VehicleQuantumTravel, VehicleShields,
    };

    const FRAME: Duration = Duration::from_millis(50);

    fn powered(on: bool) -> VehiclePowerState {
        VehiclePowerState {
            powerplants: true,
            shield_generators: on,
            shield_emitters: true,
            ..Default::default()
        }
    }

    fn fighter(shields: f32) -> VehicleState {
        VehicleState {
            class_name: "AEGS_Gladius".into(),
            shields: Some(VehicleShields { level: shields, ..Default::default() }),
            health: Some(1.0),
            power: Some(powered(true)),
            master_mode: Some(VehicleMasterModeState {
                mode: VehicleMasterMode::Scm.into(),
                spooled: true,
            }),
            flight: Some(VehicleFlight {
                state: Some(VehicleFlightState {
                    gear: Some(Deployment::Retracted.into()),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    fn flares(amounts: &[u32]) -> WeaponsFrame {
        let pod = |&amount| Countermeasures { amount, ..Default::default() };
        WeaponsFrame { countermeasures: amounts.iter().map(pod).collect(), ..Default::default() }
    }

    /// A flight that is long enough for the ship to settle.
    struct Flight {
        ship: Ship,
        now: Instant,
    }

    impl Flight {
        fn new(weapons: Option<&WeaponsFrame>) -> Self {
            let mut flight = Self { ship: Ship::default(), now: Instant::now() };
            assert_eq!(flight.fly(200, weapons, |_| fighter(1.0)), 0);
            flight
        }

        /// Counts the frames that show an attack.
        fn fly(
            &mut self,
            frames: u32,
            weapons: Option<&WeaponsFrame>,
            vehicle: impl Fn(f32) -> VehicleState,
        ) -> usize {
            (1..=frames)
                .filter(|frame| {
                    self.now += FRAME;
                    let share = *frame as f32 / frames as f32;
                    self.ship.is_attacked(&vehicle(share), weapons, self.now)
                })
                .count()
        }
    }

    #[test]
    fn shields_under_fire_are_an_attack_until_the_last_loss() {
        let mut flight = Flight::new(None);
        // Half of the shields within five seconds, then they come back.
        assert!(flight.fly(100, None, |share| fighter(1.0 - share / 2.0)) > 5);
        assert_eq!(flight.fly(200, None, |share| fighter(0.5 + share / 2.0)), 0);
        // One hard hit.
        assert_eq!(flight.fly(1, None, |_| fighter(0.9)), 1);
        assert_eq!(flight.fly(200, None, |_| fighter(0.9)), 0);
    }

    #[test]
    fn a_damaged_hull_is_an_attack_but_wear_is_not() {
        let hull = |health| VehicleState { health: Some(health), shields: None, ..fighter(0.0) };
        let mut flight = Flight::new(None);
        assert_eq!(flight.fly(200, None, |_| hull(1.0)), 0);
        assert_eq!(flight.fly(1, None, |_| hull(0.98)), 1);
        // Another 5 % within ten minutes.
        assert_eq!(flight.fly(12_000, None, |share| hull(0.98 - share * 0.05)), 0);
    }

    #[test]
    fn launching_countermeasures_is_an_attack_but_filling_them_up_is_not() {
        let mut flight = Flight::new(Some(&flares(&[20, 5])));
        assert_eq!(flight.fly(1, Some(&flares(&[19, 5])), |_| fighter(1.0)), 1);
        assert_eq!(flight.fly(50, Some(&flares(&[19, 5])), |_| fighter(1.0)), 0);
        assert_eq!(flight.fly(50, Some(&flares(&[20, 5])), |_| fighter(1.0)), 0);
        assert_eq!(flight.fly(50, None, |_| fighter(1.0)), 0);
        assert_eq!(flight.fly(50, Some(&flares(&[3])), |_| fighter(1.0)), 0);
    }

    #[test]
    fn shaking_readings_are_not_an_attack() {
        let mut flight = Flight::new(None);
        let shaking = |share: f32| fighter(0.99 + 0.005 * (share * 1_000.0).sin());
        assert_eq!(flight.fly(1_000, None, shaking), 0);
    }

    #[test]
    fn the_pilot_may_switch_things_off() {
        let falling = |share: f32| fighter(1.0 - share);
        // The shields fall within two seconds after the switch.
        let silent = |change: &dyn Fn(&mut VehicleState)| {
            let changed = |share| {
                let mut vehicle = falling(share);
                change(&mut vehicle);
                vehicle
            };
            Flight::new(None).fly(40, None, changed) == 0
        };
        assert!(!silent(&|_| {}), "the same loss without a reason is an attack");
        assert!(silent(&|vehicle| vehicle.power = Some(powered(false))));
        assert!(silent(&|vehicle| {
            vehicle.master_mode = Some(VehicleMasterModeState {
                mode: VehicleMasterMode::Stealth.into(),
                spooled: true,
            });
        }));
        assert!(silent(&|vehicle| vehicle.class_name = "AEGS_Sabre".into()));
    }

    #[test]
    fn landing_and_quantum_travel_are_not_an_attack() {
        let mut landing = fighter(1.0);
        landing.flight = Some(VehicleFlight {
            state: Some(VehicleFlightState {
                gear: Some(Deployment::Deployed.into()),
                ..Default::default()
            }),
            ..Default::default()
        });
        let mut travelling = fighter(1.0);
        travelling.quantum_travel = Some(VehicleQuantumTravel {
            state: QuantumTravelState::Traveling.into(),
            ..Default::default()
        });
        for calm in [landing, travelling] {
            let mut flight = Flight::new(None);
            assert_eq!(flight.fly(200, None, |_| calm.clone()), 0);
            let bumped = |share: f32| VehicleState {
                shields: Some(VehicleShields { level: 1.0 - share, ..Default::default() }),
                ..calm.clone()
            };
            assert_eq!(flight.fly(40, None, bumped), 0);
        }
    }
}
