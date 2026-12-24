//! One playing track: decoding, volume and fades.

use std::{
    f32::consts::FRAC_PI_2,
    fs::File,
    io::{self, BufReader},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

use ambience_core::loudness::Loudness;
use rodio::{ChannelCount, Decoder, Sample, SampleRate, Source, source::SeekError};
use tokio::sync::mpsc::UnboundedSender;

/// Large enough to bridge a short stall of the disk.
const READ_BUFFER_BYTES: usize = 128 * 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The track played to its end.
    Ended { voice: u64 },
    /// The track was faded out.
    Silenced { voice: u64 },
    /// The output device is gone or changed its format.
    DeviceLost,
    /// The loudness of a track is known now.
    Measured { track: u64, loudness: Loudness },
}

/// Opens an audio file. Files without a readable audio track give an error.
pub fn open(path: &Path, start: Duration) -> io::Result<Decoder<BufReader<File>>> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
    let mut decoder = Decoder::builder()
        .with_data(BufReader::with_capacity(READ_BUFFER_BYTES, file))
        .with_byte_len(length)
        .with_seekable(true)
        .with_hint(&extension)
        .with_coarse_seek(true)
        .build()
        .map_err(io::Error::other)?;
    if !start.is_zero() {
        // A track that can't be continued starts from the beginning.
        let _ = decoder.try_seek(start);
    }
    Ok(decoder)
}

/// The side of a [`Voice`] that the main thread keeps.
#[derive(Clone)]
pub struct Control {
    volume: Arc<AtomicU32>,
    /// How far the fade-out goes with every frame. Zero while the voice plays on.
    fall: Arc<AtomicU32>,
    frames: Arc<AtomicU64>,
    rate: SampleRate,
}

impl Control {
    pub fn set_volume(&self, volume: f32) {
        self.volume.store(volume.to_bits(), Relaxed);
    }

    /// Fades out and then ends the voice.
    pub fn stop(&self, fade: Duration) {
        self.fall.store(fade_step(fade, self.rate).to_bits(), Relaxed);
    }

    /// How much was played since the voice started.
    pub fn played(&self) -> Duration {
        Duration::from_secs_f64(self.frames.load(Relaxed) as f64 / f64::from(self.rate.get()))
    }
}

/// How far a fade of this length goes with every frame. Even without a fade, a few milliseconds
/// prevent a click.
fn fade_step(fade: Duration, rate: SampleRate) -> f32 {
    1.0 / (fade.max(Duration::from_millis(10)).as_secs_f32() * rate.get() as f32)
}

/// Plays a source with a volume that changes smoothly, sample by sample.
pub struct Voice<S> {
    id: u64,
    source: S,
    control: Control,
    events: UnboundedSender<Event>,
    /// Position in the fade, 0.0 to 1.0.
    level: f32,
    step: f32,
    /// Smoothed volume, which avoids clicks when the player moves a slider.
    volume: f32,
    gain: f32,
    channel: u16,
    frames: u64,
    finished: bool,
}

/// How often the shared values are read and written, in frames.
const SYNC_FRAMES: u64 = 256;
/// Time for the volume to follow a slider from one end to the other.
const VOLUME_GLIDE_SECONDS: f32 = 0.25;

impl<S: Source> Voice<S> {
    pub fn new(
        id: u64,
        source: S,
        volume: f32,
        fade: Duration,
        events: UnboundedSender<Event>,
    ) -> (Self, Control) {
        let rate = source.sample_rate();
        let control = Control {
            volume: Arc::new(AtomicU32::new(volume.to_bits())),
            fall: Arc::default(),
            frames: Arc::default(),
            rate,
        };
        let voice = Self {
            id,
            source,
            control: control.clone(),
            events,
            level: 0.0,
            step: fade_step(fade, rate),
            volume,
            gain: 0.0,
            channel: 0,
            frames: 0,
            finished: false,
        };
        (voice, control)
    }

    /// Updates the gain at the start of a frame. Returns `false` once the fade-out is complete.
    fn begin_frame(&mut self) -> bool {
        let fall = f32::from_bits(self.control.fall.load(Relaxed));
        if fall > 0.0 {
            self.level -= fall;
            if self.level <= 0.0 {
                return false;
            }
        } else if self.level < 1.0 {
            self.level = (self.level + self.step).min(1.0);
        }
        if self.frames.is_multiple_of(SYNC_FRAMES) {
            self.control.frames.store(self.frames, Relaxed);
        }
        self.frames += 1;

        let wanted = f32::from_bits(self.control.volume.load(Relaxed));
        let glide = 1.0 / (VOLUME_GLIDE_SECONDS * self.control.rate.get() as f32);
        self.volume += (wanted - self.volume).clamp(-glide, glide);
        // A sine keeps the loudness constant while two tracks cross. The square makes the volume
        // slider feel even to the ear.
        let fade = if self.level < 1.0 { (self.level * FRAC_PI_2).sin() } else { 1.0 };
        self.gain = fade * self.volume * self.volume;
        true
    }

    fn finish(&mut self, event: Event) -> Option<Sample> {
        if !self.finished {
            self.finished = true;
            let _ = self.events.send(event);
        }
        None
    }
}

impl<S: Source> Iterator for Voice<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.finished {
            return None;
        }
        if self.channel == 0 && !self.begin_frame() {
            return self.finish(Event::Silenced { voice: self.id });
        }
        let Some(sample) = self.source.next() else {
            return self.finish(Event::Ended { voice: self.id });
        };
        self.channel = (self.channel + 1) % self.source.channels();
        Some(sample * self.gain)
    }
}

impl<S: Source> Source for Voice<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        self.source.try_seek(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZero;
    use tokio::sync::mpsc::{self, UnboundedReceiver};

    const RATE: u32 = 1_000;

    /// A constant signal of the given length in stereo.
    fn tone(frames: usize) -> rodio::buffer::SamplesBuffer {
        rodio::buffer::SamplesBuffer::new(
            NonZero::new(2).expect("not zero"),
            NonZero::new(RATE).expect("not zero"),
            vec![1.0; frames * 2],
        )
    }

    fn voice(
        frames: usize,
        volume: f32,
        fade_ms: u64,
    ) -> (Voice<rodio::buffer::SamplesBuffer>, Control, UnboundedReceiver<Event>) {
        let (sender, events) = mpsc::unbounded_channel();
        let fade = Duration::from_millis(fade_ms);
        let (voice, control) = Voice::new(7, tone(frames), volume, fade, sender);
        (voice, control, events)
    }

    #[test]
    fn it_fades_in_and_reports_its_end_once() {
        let (mut voice, control, mut events) = voice(1_000, 1.0, 100);
        let samples: Vec<_> = voice.by_ref().collect();
        assert_eq!(samples.len(), 2_000);
        assert!(samples[0] < 0.05);
        assert_eq!(samples[0], samples[1], "both channels have the same gain");
        assert!(samples.windows(2).all(|pair| pair[1] >= pair[0]));
        assert_eq!(samples[300], 1.0);
        assert!(control.played() >= Duration::from_millis(700));
        assert!(voice.next().is_none());
        assert_eq!(events.try_recv(), Ok(Event::Ended { voice: 7 }));
        assert!(events.try_recv().is_err());
    }

    #[test]
    fn stopping_fades_out_before_the_end() {
        let (mut voice, control, mut events) = voice(10_000, 1.0, 100);
        let loud = voice.by_ref().take(1_000).last();
        assert_eq!(loud, Some(1.0));
        control.stop(Duration::from_millis(200));
        let rest: Vec<_> = voice.collect();
        assert!((390..=402).contains(&rest.len()), "{} samples", rest.len());
        assert!(rest.last().expect("has samples").abs() < 0.05);
        assert_eq!(events.try_recv(), Ok(Event::Silenced { voice: 7 }));
    }

    #[test]
    fn stopping_at_once_ignores_a_long_fade_in() {
        let (mut voice, control, _events) = voice(10_000, 1.0, 1_000);
        voice.by_ref().take(4_000).for_each(drop);
        control.stop(Duration::ZERO);
        assert!(voice.count() <= 22, "10 milliseconds against the click");
    }

    #[test]
    fn volume_changes_glide() {
        let (mut voice, control, _events) = voice(10_000, 1.0, 0);
        voice.by_ref().take(200).for_each(drop);
        control.set_volume(0.0);
        let samples: Vec<_> = voice.take(1_000).collect();
        assert!(samples[0] > 0.9);
        assert!(samples.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.02));
        assert!(samples[999].abs() < 1e-3);
    }
}
