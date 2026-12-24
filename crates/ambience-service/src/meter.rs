//! Measures how loud the tracks are, each one once, and remembers the results.
//!
//! A measurement decodes the whole track, which takes about half a second. It runs in a thread of
//! its own that gives way to the game.

use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, UNIX_EPOCH},
};

use ambience_core::{loudness::Loudness, paths, store};
use ebur128::{EbuR128, Mode};
use rodio::Source;
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    audio::{self, Event},
    process,
};

/// Far more than anybody listens to. Then the list starts over, without entries of deleted files.
const MAX_KNOWN: usize = 20_000;
/// Samples per channel that are measured at once.
const BLOCK_FRAMES: usize = 4_096;

pub struct Meter {
    known: HashMap<u64, Loudness>,
    /// Tracks that are being measured, or that can't be.
    requested: HashSet<u64>,
    events: UnboundedSender<Event>,
}

impl Meter {
    pub fn new(events: UnboundedSender<Event>) -> Self {
        // Losing the list is harmless, the tracks are measured again.
        let known = store::load(&paths::loudness_file()).ok().flatten().unwrap_or_default();
        Self { known, requested: HashSet::new(), events }
    }

    /// The loudness of a track. If it isn't known yet, [`Event::Measured`] follows.
    pub fn loudness(&mut self, path: &Path) -> Option<Loudness> {
        let track = fingerprint(path).ok()?;
        let known = self.known.get(&track).copied();
        if known.is_none() && self.requested.insert(track) {
            let (path, events) = (path.to_owned(), self.events.clone());
            // Without a thread, the track just plays with a typical loudness.
            let _ = thread::Builder::new().name("meter".to_owned()).spawn(move || {
                process::lower_priority();
                if let Some(loudness) = measure(path) {
                    let _ = events.send(Event::Measured { track, loudness });
                }
            });
        }
        known
    }

    pub fn learn(&mut self, track: u64, loudness: Loudness) {
        self.requested.remove(&track);
        if self.known.len() >= MAX_KNOWN {
            self.known.clear();
        }
        self.known.insert(track, loudness);
        let _ = store::save(&paths::loudness_file(), &self.known);
    }
}

/// Stands for a file in its current state, without giving away its name (FNV-1a).
fn fingerprint(path: &Path) -> io::Result<u64> {
    let file = fs::metadata(path)?;
    let modified = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let name = path.as_os_str().as_encoded_bytes().iter().copied();
    let bytes = name.chain(file.len().to_le_bytes()).chain(modified.to_le_bytes());
    Ok(bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    }))
}

fn measure(path: PathBuf) -> Option<Loudness> {
    let mut source = audio::open(&path, Duration::ZERO).ok()?;
    let channels = u32::from(source.channels().get());
    let rate = source.sample_rate().get();
    let mut meter = EbuR128::new(channels, rate, Mode::I | Mode::SAMPLE_PEAK).ok()?;
    let mut block = Vec::with_capacity(BLOCK_FRAMES * channels as usize);
    loop {
        block.clear();
        block.extend(source.by_ref().take(BLOCK_FRAMES * channels as usize));
        // A damaged file can end in the middle of a frame.
        block.truncate(block.len() - block.len() % channels as usize);
        if block.is_empty() {
            break;
        }
        meter.add_frames_f32(&block).ok()?;
    }
    let peaks = (0..channels).filter_map(|channel| meter.sample_peak(channel).ok());
    let lufs = meter.loudness_global().ok()? as f32;
    // Silence and very short sounds have no loudness.
    lufs.is_finite().then(|| Loudness { lufs, peak: peaks.fold(0.0, f64::max) as f32 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    /// A WAV file with a sine of 997 Hz in stereo.
    fn sine(path: &Path, amplitude: f32, seconds: u32) {
        const RATE: u32 = 48_000;
        let data = RATE * seconds * 4;
        let mut bytes = Vec::new();
        bytes.extend(b"RIFF");
        bytes.extend((36 + data).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16_u32.to_le_bytes());
        for value in [1_u16, 2] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(RATE.to_le_bytes());
        bytes.extend((RATE * 4).to_le_bytes());
        for value in [4_u16, 16] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(b"data");
        bytes.extend(data.to_le_bytes());
        for frame in 0..RATE * seconds {
            let phase = (frame * 997 % RATE) as f32 / RATE as f32;
            let sample = (amplitude * (phase * TAU).sin() * f32::from(i16::MAX)) as i16;
            bytes.extend(sample.to_le_bytes());
            bytes.extend(sample.to_le_bytes());
        }
        fs::write(path, bytes).expect("writes the file");
    }

    fn file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("ambience-meter-{}-{name}", std::process::id()))
    }

    #[test]
    fn it_measures_like_the_standard_says() {
        // EBU Tech 3341, first case: a stereo sine at -23 dBFS has -23 LUFS.
        let path = file("reference.wav");
        let amplitude = 10_f32.powf(-23.0 / 20.0);
        sine(&path, amplitude, 5);
        let loudness = measure(path.clone()).expect("is measured");
        fs::remove_file(&path).expect("removes the file");
        assert!((loudness.lufs + 23.0).abs() < 0.1, "{} LUFS", loudness.lufs);
        assert!((loudness.peak - amplitude).abs() < 0.001);
    }

    #[test]
    fn silence_and_unreadable_files_have_no_loudness() {
        let path = file("silence.wav");
        sine(&path, 0.0, 1);
        assert_eq!(measure(path.clone()), None);
        fs::write(&path, b"no music").expect("writes the file");
        assert_eq!(measure(path.clone()), None);
        fs::remove_file(&path).expect("removes the file");
        assert_eq!(measure(path), None);
    }

    #[test]
    fn a_changed_file_is_a_new_track() {
        let path = file("changed.wav");
        fs::write(&path, b"one").expect("writes the file");
        let before = fingerprint(&path).expect("exists");
        assert_eq!(before, fingerprint(&path).expect("exists"));
        fs::write(&path, b"three").expect("writes the file");
        assert_ne!(before, fingerprint(&path).expect("exists"));
        fs::remove_file(&path).expect("removes the file");
    }
}
