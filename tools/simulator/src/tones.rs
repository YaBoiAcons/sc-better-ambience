//! Writes simple tones as WAV files, so the demo needs no music.

use std::{f32::consts::TAU, fs, io, path::Path};

const RATE: u32 = 44_100;
const SECONDS: u32 = 60;

/// A soft tone that starts at its full volume and dips a little every four seconds, 16 bit mono.
/// Nobody should take the tone itself for a fade of the player.
pub fn write(path: &Path, frequency: f32) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let samples = RATE * SECONDS;
    let data_bytes = samples * 2;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + data_bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(data_bytes.to_le_bytes());
    for index in 0..samples {
        let time = index as f32 / RATE as f32;
        let swell = 0.85 + 0.15 * (time * TAU / 4.0).cos();
        let value = (time * frequency * TAU).sin() * swell * 0.4;
        wav.extend(((value * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    fs::write(path, wav)
}
