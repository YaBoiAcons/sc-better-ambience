//! Notices the end of a quantum travel at its destination.

use std::time::{Duration, Instant};

use sc_telemetry_proto::v1::{QuantumTravelState, VehicleQuantumTravel};

/// The player has just arrived for this long.
const ARRIVAL: Duration = Duration::from_secs(60);
/// A trip that ends with more than this share of its time left was cut short, for example by
/// pirates.
const LEFT_SHARE: f32 = 0.1;
/// Short trips may end with this many seconds left.
const LEFT_SECONDS: f32 = 5.0;

#[derive(Default)]
pub struct Trip {
    traveling: bool,
    /// The longest and the last time to the arrival that the game reported on this trip.
    seconds: Option<(f32, f32)>,
    arrived: Option<Instant>,
}

impl Trip {
    /// Reads the quantum drive of the controlled ship. Leaving the controls ends a trip without an
    /// arrival, because nothing is known about its end.
    pub fn follow(&mut self, quantum: Option<&VehicleQuantumTravel>, now: Instant) {
        let traveling = quantum.is_some_and(|q| q.state() == QuantumTravelState::Traveling);
        if traveling {
            if !self.traveling {
                *self = Self::default();
            }
            if let Some(left) = quantum.and_then(|quantum| quantum.eta_seconds) {
                let longest = self.seconds.map_or(left, |(longest, _)| longest.max(left));
                self.seconds = Some((longest, left));
            }
        } else if self.traveling && quantum.is_some() && self.is_complete() {
            self.arrived = Some(now);
        }
        self.traveling = traveling;
    }

    pub fn has_just_arrived(&self, now: Instant) -> bool {
        self.arrived.is_some_and(|arrived| now.saturating_duration_since(arrived) < ARRIVAL)
    }

    /// The player does something at the destination, so the arrival is over.
    pub fn settle(&mut self) {
        self.arrived = None;
    }

    fn is_complete(&self) -> bool {
        self.seconds
            .is_none_or(|(longest, left)| left <= LEFT_SECONDS || left <= longest * LEFT_SHARE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(state: QuantumTravelState, eta_seconds: Option<f32>) -> VehicleQuantumTravel {
        VehicleQuantumTravel { state: state.into(), eta_seconds, ..Default::default() }
    }

    /// Whether the player has arrived after a trip with these times to the arrival.
    fn arrives(times: &[Option<f32>]) -> bool {
        let mut trip = Trip::default();
        let now = Instant::now();
        for time in times {
            trip.follow(Some(&drive(QuantumTravelState::Traveling, *time)), now);
            assert!(!trip.has_just_arrived(now));
        }
        trip.follow(Some(&drive(QuantumTravelState::Cooldown, None)), now);
        trip.has_just_arrived(now)
    }

    #[test]
    fn a_trip_ends_with_an_arrival_unless_it_is_cut_short() {
        assert!(arrives(&[None, Some(300.0), Some(150.0), Some(0.4), None]));
        assert!(arrives(&[Some(300.0), Some(25.0)]));
        assert!(arrives(&[Some(20.0), Some(4.0)]));
        assert!(arrives(&[None]));
        assert!(!arrives(&[Some(300.0), Some(150.0), None]));
        assert!(!arrives(&[]));
    }

    #[test]
    fn an_arrival_passes_with_time_and_with_the_next_trip() {
        let mut trip = Trip::default();
        let start = Instant::now();
        trip.follow(Some(&drive(QuantumTravelState::Traveling, None)), start);
        trip.follow(Some(&drive(QuantumTravelState::Cooldown, None)), start);
        assert!(trip.has_just_arrived(start + ARRIVAL / 2));
        assert!(!trip.has_just_arrived(start + ARRIVAL));
        // The player may leave the seat after the arrival, but not before it.
        trip.follow(None, start);
        assert!(trip.has_just_arrived(start));
        trip.follow(Some(&drive(QuantumTravelState::Traveling, None)), start);
        assert!(!trip.has_just_arrived(start));
        trip.follow(None, start);
        assert!(!trip.has_just_arrived(start));
    }
}
