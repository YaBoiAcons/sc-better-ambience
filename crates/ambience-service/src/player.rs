//! Plays the music of one scene at a time and crossfades between scenes.
//!
//! The audio device is open only while something can be heard.

use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    path::{Path, PathBuf},
    time::Duration,
};

use ambience_core::{
    config::{AudioDevice, Scene, Trigger},
    ipc::Problem,
    library,
    loudness::{Level, Loudness},
};
use rodio::Source;
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    audio::{self, Control, Event, Voice},
    meter::Meter,
    output::Output,
};

/// A track that ends sooner than this probably could not be decoded.
const SUSPICIOUSLY_SHORT: Duration = Duration::from_millis(500);
/// Going back leads to the start of the track after this time, and to the track before it until then.
const JUST_BEGUN: Duration = Duration::from_secs(3);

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

    /// Whether the folders still hold the same songs. The player may have added some.
    fn is_current(&self) -> bool {
        let (mut now, mut known) = (library::tracks(&self.music), self.tracks.clone());
        now.sort();
        known.sort();
        now == known
    }

    fn select(&mut self, track: &Path) {
        self.offset = Duration::ZERO;
        self.index = self.tracks.iter().position(|other| other == track).unwrap_or(0);
    }

    /// The track after the current one, as far as the order is known.
    fn upcoming(&self) -> Option<&PathBuf> {
        self.tracks.get(self.index + 1)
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

    /// Goes to the track before the current one. The last one comes before the first one. In a
    /// mixed list, that is the track that played before the list was mixed again.
    fn go_back(&mut self) {
        self.offset = Duration::ZERO;
        self.index = self.index.checked_sub(1).unwrap_or(self.tracks.len().saturating_sub(1));
    }

    fn rewind(&mut self) {
        self.offset = Duration::ZERO;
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
    level: Level,
    /// The current track can be played. It has no voice while the music is paused.
    ready: bool,
    duration: Option<Duration>,
    voice: Option<(u64, Control)>,
}

impl Playing {
    fn position(&self) -> Duration {
        let played = self.voice.as_ref().map(|(_, control)| control.played());
        let position = self.playlist.offset + played.unwrap_or_default();
        self.duration.map_or(position, |duration| position.min(duration))
    }

    /// Ends the voice and remembers its position. Returns whether there was one.
    fn silence(&mut self, fade: Duration) -> bool {
        let Some((_, control)) = self.voice.take() else { return false };
        self.playlist.offset += control.played();
        control.stop(fade);
        true
    }

    /// The volume for the current track. A track that isn't measured yet counts as a typical one,
    /// and [`Event::Measured`] corrects that a moment later.
    fn volume(&self, meter: &mut Meter) -> f32 {
        let mut loudness = None;
        if self.level.target.is_some() {
            loudness = meter.loudness(&self.playlist.tracks[self.playlist.index]);
            // One after the other: the next track is measured while this one plays.
            if loudness.is_some()
                && let Some(track) = self.playlist.upcoming()
            {
                meter.loudness(track);
            }
        }
        self.level.volume_for(loudness.unwrap_or(Loudness::TYPICAL))
    }
}

pub struct Player {
    meter: Meter,
    events: UnboundedSender<Event>,
    output: Option<Output>,
    /// Where the music should play. `None` stands for the default device of Windows.
    device: Option<AudioDevice>,
    /// Voices that can still be heard, including those that fade out.
    audible: Vec<(u64, Control)>,
    last_voice: u64,
    playing: Option<Playing>,
    paused: bool,
    /// Lets a scene continue where it was interrupted.
    interrupted: HashMap<Trigger, Playlist>,
    failures: usize,
    problem: Option<Problem>,
}

impl Player {
    pub fn new(events: UnboundedSender<Event>) -> Self {
        Self {
            meter: Meter::new(events.clone()),
            events,
            output: None,
            device: None,
            audible: Vec::new(),
            last_voice: 0,
            playing: None,
            paused: false,
            interrupted: HashMap::new(),
            failures: 0,
            problem: None,
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    fn ready(&self) -> Option<&Playing> {
        self.playing.as_ref().filter(|playing| playing.ready)
    }

    /// The file that plays, or that goes on after the pause.
    pub fn track(&self) -> Option<&Path> {
        let playlist = &self.ready()?.playlist;
        playlist.tracks.get(playlist.index).map(PathBuf::as_path)
    }

    pub fn position(&self) -> Duration {
        self.ready().map(Playing::position).unwrap_or_default()
    }

    pub fn duration(&self) -> Option<Duration> {
        self.ready()?.duration
    }

    /// Switches to a scene. If it is already there, only its volume and the pause are updated.
    pub fn play(&mut self, scene: &Scene, level: Level, fade: Duration, paused: bool) {
        if let Some(playing) = &mut self.playing
            && playing.trigger == scene.trigger
            && playing.playlist.fits(scene)
        {
            playing.level = level;
            self.update_volume();
            self.set_paused(paused);
            return;
        }
        self.stop(fade);
        self.paused = paused;
        let playlist = self
            .interrupted
            .remove(&scene.trigger)
            .filter(|playlist| playlist.fits(scene) && playlist.is_current())
            .unwrap_or_else(|| Playlist::new(scene));
        self.start(scene, playlist, level, fade);
    }

    /// Plays one track of a scene at once and goes on with the tracks behind it.
    pub fn play_track(&mut self, scene: &Scene, level: Level, track: &Path) {
        self.stop(Duration::ZERO);
        self.paused = false;
        let mut playlist = Playlist::new(scene);
        playlist.select(track);
        self.start(scene, playlist, level, Duration::ZERO);
    }

    fn start(&mut self, scene: &Scene, playlist: Playlist, level: Level, fade: Duration) {
        self.playing = Some(Playing {
            trigger: scene.trigger.clone(),
            playlist,
            level,
            ready: false,
            duration: None,
            voice: None,
        });
        self.problem = None;
        self.failures = 0;
        self.start_track(fade);
    }

    fn update_volume(&mut self) {
        if let Some(playing) = &self.playing
            && let Some((_, control)) = &playing.voice
        {
            control.set_volume(playing.volume(&mut self.meter));
        }
    }

    /// Fades the music out. The scene continues from the same position next time.
    ///
    /// Without a fade it is silent at once, so earlier music that still fades out ends as well.
    pub fn stop(&mut self, fade: Duration) {
        if fade.is_zero() {
            self.silence_all();
        }
        let Some(mut playing) = self.playing.take() else { return };
        playing.silence(fade);
        self.interrupted.insert(playing.trigger, playing.playlist);
    }

    fn silence_all(&self) {
        self.audible.iter().for_each(|(_, control)| control.stop(Duration::ZERO));
    }

    fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        if paused {
            self.silence_all();
            if let Some(playing) = &mut self.playing {
                playing.silence(Duration::ZERO);
            }
        } else {
            self.failures = 0;
            self.start_track(Duration::ZERO);
        }
    }

    /// Goes to the next track and plays it, even after a pause.
    pub fn next_track(&mut self) {
        self.skip(Playlist::advance, Playlist::advance);
    }

    /// Plays the track from its start, or the one before it if it has only just begun.
    pub fn previous_track(&mut self) {
        if self.position() < JUST_BEGUN {
            self.skip(Playlist::go_back, Playlist::go_back);
        } else {
            self.skip(Playlist::rewind, Playlist::advance);
        }
    }

    fn skip(&mut self, step: fn(&mut Playlist), past_unreadable: fn(&mut Playlist)) {
        let Some(playing) = &mut self.playing else { return };
        playing.silence(Duration::ZERO);
        step(&mut playing.playlist);
        self.paused = false;
        self.failures = 0;
        self.find_track(Duration::ZERO, past_unreadable);
    }

    /// Goes on from another position of the track.
    pub fn seek(&mut self, position: Duration) {
        let Some(playing) = &mut self.playing else { return };
        playing.silence(Duration::ZERO);
        playing.playlist.offset = position;
        self.failures = 0;
        self.start_track(Duration::ZERO);
    }

    /// Chooses where the music plays. It moves to the other device at once.
    pub fn set_device(&mut self, device: Option<AudioDevice>) {
        if self.device != device {
            self.device = device;
            self.reopen();
            self.recover();
        }
    }

    /// Opens the audio device again and goes on where the music was.
    fn reopen(&mut self) {
        self.output = None;
        self.audible.clear();
        if self.playing.as_mut().is_some_and(|playing| playing.silence(Duration::ZERO)) {
            self.start_track(Duration::ZERO);
        }
    }

    /// Forgets positions, for example because the settings changed.
    pub fn forget_positions(&mut self) {
        self.interrupted.clear();
    }

    /// Looks again for an audio device that was missing. Call it from time to time.
    pub fn recover(&mut self) {
        if self.problem == Some(Problem::NoAudioDevice) {
            self.start_track(Duration::ZERO);
        } else if self.output.as_ref().is_some_and(|o| o.is_outdated(self.device.as_ref())) {
            self.reopen();
        }
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Ended { voice } => {
                self.forget_voice(voice);
                self.track_ended(voice);
            }
            Event::Silenced { voice } => self.forget_voice(voice),
            Event::Measured { track, loudness } => {
                self.meter.learn(track, loudness);
                self.update_volume();
            }
            Event::DeviceLost => self.reopen(),
        }
        if self.audible.is_empty() {
            self.output = None;
        }
    }

    fn forget_voice(&mut self, voice: u64) {
        self.audible.retain(|(audible, _)| *audible != voice);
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
        self.find_track(fade, Playlist::advance);
    }

    /// Starts the current track. `past_unreadable` leads on from a file that can't be read.
    fn find_track(&mut self, fade: Duration, past_unreadable: fn(&mut Playlist)) {
        let Some(playing) = &mut self.playing else { return };
        playing.ready = false;
        while self.failures < playing.playlist.tracks.len() {
            let playlist = &mut playing.playlist;
            let path = &playlist.tracks[playlist.index];
            let Ok(mut source) = audio::open(path) else {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.problem = Some(Problem::UnreadableTrack { name });
                self.failures += 1;
                past_unreadable(playlist);
                continue;
            };
            playing.duration = source.total_duration();
            if !playlist.offset.is_zero() && source.try_seek(playlist.offset).is_err() {
                // A track that can't be continued starts from the beginning.
                playlist.offset = Duration::ZERO;
            }
            if self.paused {
                playing.ready = true;
                return;
            }
            if self.output.is_none() {
                self.output = Output::open(self.device.as_ref(), &self.events);
            }
            let Some(output) = &self.output else {
                self.problem = Some(Problem::NoAudioDevice);
                return;
            };
            self.last_voice += 1;
            let volume = playing.volume(&mut self.meter);
            let (voice, control) =
                Voice::new(self.last_voice, source, volume, fade, self.events.clone());
            output.mixer().add(voice);
            self.audible.push((self.last_voice, control.clone()));
            playing.voice = Some((self.last_voice, control));
            playing.ready = true;
            if self.problem == Some(Problem::NoAudioDevice) {
                self.problem = None;
            }
            return;
        }
        self.problem = Some(Problem::NoPlayableTrack);
    }
}

#[cfg(test)]
mod tests {
    use rodio::source::SineWave;

    use super::*;
    use crate::meter::tests::sine;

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
    fn new_songs_in_a_folder_are_noticed() {
        let folder = std::env::temp_dir().join(format!("ambience-new-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("creates the folder");
        let write = |name: &str| std::fs::write(folder.join(name), b"").expect("writes the file");
        write("a.mp3");
        write("b.mp3");
        let playlist = Playlist::new(&Scene::new(Trigger::Combat, vec![folder.clone()]));
        let before = playlist.is_current();
        write("c.mp3");
        let after = playlist.is_current();
        std::fs::remove_dir_all(&folder).expect("removes the folder");
        assert!(before && !after);
    }

    #[test]
    fn a_picked_track_is_followed_by_the_one_below_it() {
        let mut playlist = playlist(&["a", "b", "c"], false);
        playlist.select(Path::new("b"));
        assert_eq!(playlist.tracks[playlist.index], Path::new("b"));
        playlist.advance();
        assert_eq!(playlist.tracks[playlist.index], Path::new("c"));
        playlist.select(Path::new("gone"));
        assert_eq!(playlist.index, 0);
    }

    #[test]
    fn going_back_leads_to_the_track_that_played_before() {
        let mut playlist = playlist(&["a", "b", "c"], true);
        for _ in 0..20 {
            let before = playlist.tracks[playlist.index].clone();
            playlist.advance();
            playlist.offset = Duration::from_secs(1);
            playlist.go_back();
            assert_eq!(playlist.tracks[playlist.index], before);
            assert!(playlist.offset.is_zero());
            playlist.advance();
        }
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
    fn stopping_without_a_fade_also_ends_music_that_fades_out() {
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let mut player = Player::new(events.clone());
        let long = Duration::from_secs(10);
        let (mut voice, control) = Voice::new(1, SineWave::new(440.0), 1.0, Duration::ZERO, events);
        voice.by_ref().take(1_000).for_each(drop);
        control.stop(long);
        player.audible.push((1, control));
        player.stop(long);
        assert_eq!(voice.by_ref().take(5_000).count(), 5_000, "it still fades out");
        player.stop(Duration::ZERO);
        assert!(voice.take(5_000).count() < 1_000);
    }

    #[test]
    fn a_scene_without_readable_files_reports_a_problem() {
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let mut player = Player::new(events);
        let scene = Scene::new(Trigger::Combat, vec!["does-not-exist.mp3".into()]);
        let level = Level { volume: 1.0, target: None, boost: 0.0 };
        player.play(&scene, level, Duration::ZERO, false);
        assert_eq!(player.problem(), Some(&Problem::NoPlayableTrack));
        assert_eq!(player.track(), None);
    }

    #[test]
    fn a_paused_track_can_be_seen_and_moved() {
        let path = std::env::temp_dir().join(format!("ambience-player-{}.wav", std::process::id()));
        sine(&path, 0.1, 10);
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let mut player = Player::new(events);
        let scene = Scene::new(Trigger::Combat, vec![path.clone()]);
        let level = Level { volume: 1.0, target: None, boost: 0.0 };

        player.play(&scene, level, Duration::ZERO, true);
        assert_eq!(player.track(), Some(path.as_path()));
        assert_eq!(player.duration(), Some(Duration::from_secs(10)));
        assert_eq!(player.position(), Duration::ZERO);
        player.seek(Duration::from_secs(4));
        assert_eq!(player.position(), Duration::from_secs(4));

        // The volume changes and another scene comes in between.
        player.play(&scene, Level { volume: 0.5, ..level }, Duration::ZERO, true);
        assert_eq!(player.position(), Duration::from_secs(4));
        let other = Scene::new(Trigger::Space, vec!["does-not-exist.mp3".into()]);
        player.play(&other, level, Duration::ZERO, true);
        assert_eq!((player.track(), player.duration()), (None, None));
        player.play(&scene, level, Duration::ZERO, true);
        assert_eq!(player.position(), Duration::from_secs(4));

        player.seek(Duration::from_secs(60));
        assert_eq!(player.position(), Duration::from_secs(10), "it stays within the track");
        assert!(player.output.is_none(), "silence needs no audio device");
        std::fs::remove_file(&path).expect("removes the file");
    }
}
