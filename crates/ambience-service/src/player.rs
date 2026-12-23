//! Plays the music of one scene at a time and crossfades between scenes.
//!
//! The audio device is open only while something can be heard.

use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    path::PathBuf,
    time::Duration,
};

use ambience_core::{
    config::{Scene, Trigger},
    ipc::Problem,
    library,
};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, cpal::ErrorKind};
use tokio::sync::mpsc::UnboundedSender;

use crate::audio::{self, Control, Event, Voice};

/// A track that ends sooner than this probably could not be decoded.
const SUSPICIOUSLY_SHORT: Duration = Duration::from_millis(500);

/// The tracks of a scene in playing order, and where to continue.
struct Playlist {
    music: Vec<PathBuf>,
    shuffle: bool,
    tracks: Vec<PathBuf>,
    index: usize,
    offset: Duration,
}

impl Playlist {
    fn new(scene: &Scene) -> Self {
        let mut tracks = library::tracks(&scene.music);
        if scene.shuffle {
            shuffle(&mut tracks);
        }
        Self {
            music: scene.music.clone(),
            shuffle: scene.shuffle,
            tracks,
            index: 0,
            offset: Duration::ZERO,
        }
    }

    fn fits(&self, scene: &Scene) -> bool {
        self.shuffle == scene.shuffle && self.music == scene.music
    }

    fn advance(&mut self) {
        self.offset = Duration::ZERO;
        self.index += 1;
        if self.index < self.tracks.len() {
            return;
        }
        self.index = 0;
        if self.shuffle && self.tracks.len() > 1 {
            let last = self.tracks.pop();
            shuffle(&mut self.tracks);
            // The track that just ended must not come first again.
            self.tracks.extend(last);
        }
    }
}

/// Fisher-Yates with the randomness of the standard library, which is plenty for music.
fn shuffle(tracks: &mut [PathBuf]) {
    let random = RandomState::new();
    for end in (1..tracks.len()).rev() {
        let other = random.hash_one(end) as usize % (end + 1);
        tracks.swap(end, other);
    }
}

struct Playing {
    trigger: Trigger,
    playlist: Playlist,
    volume: f32,
    voice: Option<(u64, Control)>,
}

pub struct Player {
    events: UnboundedSender<Event>,
    output: Option<MixerDeviceSink>,
    /// Voices that can still be heard, including those that fade out.
    audible: Vec<u64>,
    last_voice: u64,
    playing: Option<Playing>,
    /// Lets a scene continue where it was interrupted.
    interrupted: HashMap<Trigger, Playlist>,
    failures: usize,
    problem: Option<Problem>,
}

impl Player {
    pub fn new(events: UnboundedSender<Event>) -> Self {
        Self {
            events,
            output: None,
            audible: Vec::new(),
            last_voice: 0,
            playing: None,
            interrupted: HashMap::new(),
            failures: 0,
            problem: None,
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    /// File name of the current track.
    pub fn track(&self) -> Option<String> {
        let playing = self.playing.as_ref()?;
        playing.voice.as_ref()?;
        let track = playing.playlist.tracks.get(playing.playlist.index)?;
        Some(track.file_name()?.to_string_lossy().into_owned())
    }

    /// Switches to a scene. If it already plays, only its volume is updated.
    pub fn play(&mut self, scene: &Scene, volume: f32, fade: Duration) {
        if let Some(playing) = &mut self.playing
            && playing.trigger == scene.trigger
            && playing.playlist.fits(scene)
        {
            playing.volume = volume;
            if let Some((_, control)) = &playing.voice {
                control.set_volume(volume);
            }
            return;
        }
        self.stop();
        let playlist = self
            .interrupted
            .remove(&scene.trigger)
            .filter(|playlist| playlist.fits(scene))
            .unwrap_or_else(|| Playlist::new(scene));
        self.playing =
            Some(Playing { trigger: scene.trigger.clone(), playlist, volume, voice: None });
        self.problem = None;
        self.failures = 0;
        self.start_track(fade);
    }

    /// Fades the music out. The scene continues from the same position next time.
    pub fn stop(&mut self) {
        let Some(mut playing) = self.playing.take() else { return };
        if let Some((_, control)) = &playing.voice {
            playing.playlist.offset += control.played();
            control.stop();
        }
        self.interrupted.insert(playing.trigger, playing.playlist);
    }

    pub fn next_track(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        if let Some((_, control)) = playing.voice.take() {
            control.stop();
        }
        playing.playlist.advance();
        self.failures = 0;
        self.start_track(Duration::ZERO);
    }

    /// Forgets positions, for example because the settings changed.
    pub fn forget_positions(&mut self) {
        self.interrupted.clear();
    }

    /// Tries again after the audio device was missing. Call it from time to time.
    pub fn recover(&mut self) {
        if self.problem == Some(Problem::NoAudioDevice) {
            self.start_track(Duration::ZERO);
        }
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Ended { voice } => {
                self.audible.retain(|audible| *audible != voice);
                self.track_ended(voice);
            }
            Event::Silenced { voice } => self.audible.retain(|audible| *audible != voice),
            Event::DeviceLost => {
                self.output = None;
                self.audible.clear();
                if let Some(playing) = &mut self.playing
                    && let Some((_, control)) = playing.voice.take()
                {
                    playing.playlist.offset += control.played();
                    self.start_track(Duration::ZERO);
                }
            }
        }
        if self.audible.is_empty() {
            self.output = None;
        }
    }

    fn track_ended(&mut self, voice: u64) {
        let Some(playing) = &mut self.playing else { return };
        let Some((_, control)) = playing.voice.take_if(|(id, _)| *id == voice) else { return };
        let resumed = !playing.playlist.offset.is_zero();
        if control.played() < SUSPICIOUSLY_SHORT && !resumed {
            self.failures += 1;
        } else {
            self.failures = 0;
        }
        playing.playlist.advance();
        self.start_track(Duration::ZERO);
    }

    /// Starts the current track, or the next one that can be read.
    fn start_track(&mut self, fade: Duration) {
        let Some(playing) = &mut self.playing else { return };
        while self.failures < playing.playlist.tracks.len() {
            let playlist = &mut playing.playlist;
            let path = &playlist.tracks[playlist.index];
            let Ok(source) = audio::open(path, playlist.offset) else {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.problem = Some(Problem::UnreadableTrack { name });
                self.failures += 1;
                playlist.advance();
                continue;
            };
            if self.output.is_none() {
                self.output = open_output(&self.events);
            }
            let Some(output) = &self.output else {
                self.problem = Some(Problem::NoAudioDevice);
                return;
            };
            self.last_voice += 1;
            let (voice, control) =
                Voice::new(self.last_voice, source, playing.volume, fade, self.events.clone());
            output.mixer().add(voice);
            self.audible.push(self.last_voice);
            playing.voice = Some((self.last_voice, control));
            if self.problem == Some(Problem::NoAudioDevice) {
                self.problem = None;
            }
            return;
        }
        self.problem = Some(Problem::NoPlayableTrack);
    }
}

fn open_output(events: &UnboundedSender<Event>) -> Option<MixerDeviceSink> {
    let events = events.clone();
    let mut output = DeviceSinkBuilder::from_default_device()
        .ok()?
        .with_error_callback(move |error: rodio::cpal::Error| {
            let harmless = matches!(
                error.kind(),
                ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied | ErrorKind::Xrun
            );
            if !harmless {
                let _ = events.send(Event::DeviceLost);
            }
        })
        .open_stream()
        .ok()?;
    output.log_on_drop(false);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playlist(names: &[&str], shuffle: bool) -> Playlist {
        Playlist {
            music: Vec::new(),
            shuffle,
            tracks: names.iter().map(PathBuf::from).collect(),
            index: 0,
            offset: Duration::ZERO,
        }
    }

    #[test]
    fn an_ordered_playlist_starts_over() {
        let mut playlist = playlist(&["a", "b"], false);
        let order: Vec<_> = (0..4)
            .map(|_| {
                let track = playlist.tracks[playlist.index].clone();
                playlist.advance();
                track.display().to_string()
            })
            .collect();
        assert_eq!(order, ["a", "b", "a", "b"]);
    }

    #[test]
    fn a_shuffled_playlist_plays_everything_and_never_repeats_at_once() {
        let mut playlist = playlist(&["a", "b", "c"], true);
        let mut last = None;
        for _ in 0..50 {
            let mut round = Vec::new();
            for _ in 0..3 {
                let track = playlist.tracks[playlist.index].clone();
                assert_ne!(last.as_ref(), Some(&track));
                last = Some(track.clone());
                round.push(track);
                playlist.advance();
            }
            round.sort();
            assert_eq!(round, ["a", "b", "c"].map(PathBuf::from));
        }
    }

    #[test]
    fn a_scene_without_readable_files_reports_a_problem() {
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let mut player = Player::new(events);
        let scene = Scene::new(Trigger::Combat, vec!["does-not-exist.mp3".into()]);
        player.play(&scene, 1.0, Duration::ZERO);
        assert_eq!(player.problem(), Some(&Problem::NoPlayableTrack));
        assert_eq!(player.track(), None);
    }
}
