//! Works out how loud a track has to play.

use serde::{Deserialize, Serialize};

/// How loud a track is, measured after EBU R 128.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loudness {
    /// Loudness of the whole track in LUFS.
    pub lufs: f32,
    /// The highest sample. 1.0 is the most that a file can hold without distortion.
    pub peak: f32,
}

impl Loudness {
    /// Stands in for a track that isn't measured yet. Most music is about this loud.
    pub const TYPICAL: Self = Self { lufs: -14.0, peak: 1.0 };
}

/// Keeps the noise of an almost silent recording down.
const MAX_GAIN_DB: f32 = 20.0;

/// How loud a scene should play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    /// The volume sliders together, 0.0 to 1.0.
    pub volume: f32,
    /// The loudness that every track gets, in LUFS. `None` leaves the differences as they are.
    pub target: Option<f32>,
    /// Extra loudness in decibels.
    pub boost: f32,
}

impl Level {
    /// The slider position at which this track is as loud as wanted. It goes beyond 1.0 for quiet
    /// tracks, but never so far that the track gets distorted.
    pub fn volume_for(&self, track: Loudness) -> f32 {
        let (gain, peak) = match self.target {
            Some(target) => ((target - track.lufs).min(MAX_GAIN_DB), track.peak.max(1e-3)),
            None => (0.0, 1.0),
        };
        // The player squares the slider position, so each side of this counts half.
        let volume = self.volume * 10_f32.powf((gain + self.boost) / 40.0);
        volume.min(peak.sqrt().recip())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUIET: Loudness = Loudness { lufs: -26.0, peak: 0.25 };
    const LOUD: Loudness = Loudness { lufs: -8.0, peak: 1.0 };

    /// Loudness that can be heard, in LUFS.
    fn heard(level: Level, track: Loudness) -> f32 {
        track.lufs + 40.0 * level.volume_for(track).log10()
    }

    #[test]
    fn tracks_keep_their_differences_without_a_target() {
        let level = Level { volume: 0.5, target: None, boost: 0.0 };
        assert_eq!(level.volume_for(QUIET), 0.5);
        assert_eq!(level.volume_for(LOUD), 0.5);
    }

    #[test]
    fn a_target_makes_all_tracks_equally_loud() {
        let level = Level { volume: 1.0, target: Some(-16.0), boost: 0.0 };
        assert!((heard(level, QUIET) + 16.0).abs() < 0.01);
        assert!((heard(level, LOUD) + 16.0).abs() < 0.01);
    }

    #[test]
    fn a_boost_adds_to_everything_else() {
        for target in [None, Some(-16.0)] {
            let level = Level { volume: 0.5, target, boost: 0.0 };
            let louder = Level { boost: 6.0, ..level };
            for track in [QUIET, LOUD] {
                assert!((heard(louder, track) - heard(level, track) - 6.0).abs() < 0.01);
            }
        }
    }

    #[test]
    fn nothing_gets_louder_than_a_file_can_hold() {
        for target in [None, Some(-10.0)] {
            let level = Level { volume: 1.0, target, boost: 10.0 };
            for track in [QUIET, LOUD, Loudness { lufs: -60.0, peak: 0.0 }] {
                assert!(track.peak * level.volume_for(track).powi(2) <= 1.0001);
            }
        }
    }

    #[test]
    fn silence_stays_silence() {
        let level = Level { volume: 0.0, target: Some(-10.0), boost: 10.0 };
        assert_eq!(level.volume_for(QUIET), 0.0);
    }
}
