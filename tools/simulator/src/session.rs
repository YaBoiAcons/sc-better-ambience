//! The story that the simulator tells.

use std::time::Duration;

use sc_telemetry_proto::v1::{
    ActorContract, ActorFrame, ActorLocation, ActorLocomotionState, ActorOperatorMode, ActorState,
    ContractDetails, ContractObjective, GameFrame, GameState, LocationName, QuantumTravelState,
    TelemetryStreamResponse, VehicleFlight, VehicleFlightInstruments, VehicleFrame,
    VehicleQuantumTravel, VehicleShields, VehicleState, VehicleType,
};

/// The frame interval of the real game.
pub const INTERVAL: Duration = Duration::from_millis(50);

pub struct Step {
    pub name: &'static str,
    frame: TelemetryStreamResponse,
    under_fire: bool,
}

impl Step {
    /// The frame after this share of the step.
    pub fn frame_at(&self, share: f32) -> TelemetryStreamResponse {
        let mut frame = self.frame.clone();
        if let Some(vehicle) = frame.vehicle.as_mut().and_then(|vehicle| vehicle.state.as_mut()) {
            let level = if self.under_fire { 1.0 - share } else { 1.0 };
            vehicle.shields = Some(VehicleShields { level, ..Default::default() });
        }
        frame
    }
}

const HURSTON: &[(&str, &str)] = &[("Stanton", "Stanton"), ("Stanton1", "Hurston")];
const LORVILLE: &[(&str, &str)] =
    &[("Stanton", "Stanton"), ("Stanton1", "Hurston"), ("Stanton1_Lorville", "Lorville")];
const DEEP_SPACE: &[(&str, &str)] = &[("Stanton", "Stanton")];

pub fn steps() -> Vec<Step> {
    let step = |name, frame| Step { name, frame, under_fire: false };
    vec![
        step("main menu", game(GameState::FrontEnd)),
        step("loading", game(GameState::Loading)),
        step("on foot in Lorville", on_foot(LORVILLE)),
        step("flying over Hurston", flying(HURSTON, |vehicle| air(vehicle, 0.8))),
        step("flying in space", flying(DEEP_SPACE, |_| {})),
        step("preparing a jump", quantum(QuantumTravelState::Aligning)),
        step("quantum travel", quantum(QuantumTravelState::Traveling)),
        step("arrival", quantum(QuantumTravelState::Cooldown)),
        step("mining", in_mode(ActorOperatorMode::Mining)),
        step("scanning", in_mode(ActorOperatorMode::Scanning)),
        step(
            "driving on Hurston",
            flying(HURSTON, |vehicle| {
                "Tumbril Cyclone".clone_into(&mut vehicle.name);
                vehicle.r#type = VehicleType::Ground.into();
                air(vehicle, 0.8);
            }),
        ),
        step("wanted", {
            let mut frame = on_foot(HURSTON);
            state(&mut frame).crime_stat = 3;
            frame
        }),
        step("bounty, on the way", hunting(1, "Go to a wreck site to find the Target.", 0)),
        step("bounty, target found", hunting(2, "Neutralize Target", 1)),
        Step { name: "under attack", frame: flying(DEEP_SPACE, |_| {}), under_fire: true },
    ]
}

fn game(state: GameState) -> TelemetryStreamResponse {
    TelemetryStreamResponse {
        game: Some(GameFrame { state: state.into(), ..Default::default() }),
        ..Default::default()
    }
}

fn on_foot(places: &[(&str, &str)]) -> TelemetryStreamResponse {
    let hierarchy = places
        .iter()
        .map(|(id, name)| LocationName { id: (*id).into(), display_name: (*name).into() })
        .collect();
    TelemetryStreamResponse {
        actor: Some(ActorFrame {
            state: Some(ActorState {
                locomotion: ActorLocomotionState::OnFoot.into(),
                location: Some(ActorLocation { hierarchy, ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..game(GameState::InGame)
    }
}

fn flying(
    places: &[(&str, &str)],
    change: impl FnOnce(&mut VehicleState),
) -> TelemetryStreamResponse {
    let mut frame = on_foot(places);
    state(&mut frame).locomotion = ActorLocomotionState::Seated.into();
    let mut vehicle = VehicleState {
        name: "Aegis Gladius".into(),
        r#type: VehicleType::Spaceship.into(),
        ..Default::default()
    };
    change(&mut vehicle);
    frame.vehicle = Some(VehicleFrame { state: Some(vehicle) });
    frame
}

fn quantum(state: QuantumTravelState) -> TelemetryStreamResponse {
    flying(DEEP_SPACE, |vehicle| {
        vehicle.quantum_travel =
            Some(VehicleQuantumTravel { state: state.into(), ..Default::default() });
    })
}

fn in_mode(mode: ActorOperatorMode) -> TelemetryStreamResponse {
    let mut frame = flying(DEEP_SPACE, |_| {});
    state(&mut frame).operator_mode = Some(mode.into());
    frame
}

fn hunting(revision: u32, objective: &str, objectives_completed: u32) -> TelemetryStreamResponse {
    let mut frame = flying(DEEP_SPACE, |_| {});
    state(&mut frame).tracked_contract = Some(ActorContract {
        revision,
        details: Some(ContractDetails {
            title: "Bounty: Example Name".into(),
            current_objective: Some(ContractObjective { text: objective.into() }),
            objectives_completed,
            objectives_total: objectives_completed + 1,
            ..Default::default()
        }),
    });
    frame
}

fn air(vehicle: &mut VehicleState, atmospheric_density: f32) {
    vehicle.flight = Some(VehicleFlight {
        instruments: Some(VehicleFlightInstruments { atmospheric_density, ..Default::default() }),
        ..Default::default()
    });
}

fn state(frame: &mut TelemetryStreamResponse) -> &mut ActorState {
    frame.actor.get_or_insert_default().state.get_or_insert_default()
}
