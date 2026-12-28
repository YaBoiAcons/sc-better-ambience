//! Connects the parts: game, telemetry, rules, music and settings app.

use std::{
    future, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use ambience_core::{
    config::{Config, Scene, Trigger},
    director::Director,
    ipc::{Connection, Problem, Request, Status},
    places::VisitedPlaces,
    secret,
    snapshot::Snapshot,
};
use sc_telemetry_client::Passphrase;
use tokio::{
    sync::mpsc,
    time::{MissedTickBehavior, interval, sleep_until},
};

use crate::{
    pipe,
    player::Player,
    process,
    telemetry::{self, Telemetry},
    tray::{self, Tray},
};

const CHECK_GAME_EVERY: Duration = Duration::from_secs(5);
/// A preview ends when the settings app has not asked for this long, so it can't be left behind.
const PREVIEW_TIMEOUT: Duration = Duration::from_secs(10);

/// Music that the user listens to in the settings app.
struct Preview {
    trigger: Trigger,
    /// The user picked a track from the list, so the next one is the one below it.
    in_order: bool,
    /// The preview has a pause of its own, so the music of the game goes on as before after it.
    paused: bool,
    until: Instant,
}

struct Service<'a> {
    game: &'a str,
    config: Config,
    visited: VisitedPlaces,
    director: Director,
    player: Player,
    telemetry: Option<Telemetry>,
    telemetry_events: mpsc::UnboundedSender<telemetry::Event>,
    connection: Connection,
    snapshot: Snapshot,
    preview: Option<Preview>,
    settings_unreadable: bool,
}

/// Runs until the user ends the service. Fails when the service already runs.
pub async fn run(game: &str) -> io::Result<()> {
    let (call_sender, mut calls) = mpsc::channel(4);
    pipe::listen(call_sender)?;
    let (audio_sender, mut audio_events) = mpsc::unbounded_channel();
    let (telemetry_sender, mut telemetry_events) = mpsc::unbounded_channel();
    let (tray_sender, mut choices) = mpsc::unbounded_channel();
    // The music doesn't depend on the icon.
    let tray = Tray::new(tray_sender).ok();

    let mut service = Service {
        game,
        config: Config::default(),
        visited: VisitedPlaces::load().unwrap_or_default(),
        director: Director::default(),
        player: Player::new(audio_sender),
        telemetry: None,
        telemetry_events: telemetry_sender,
        connection: Connection::WaitingForGame,
        snapshot: Snapshot::default(),
        preview: None,
        settings_unreadable: false,
    };
    service.reload();

    let mut check = interval(CHECK_GAME_EVERY);
    check.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        if let Some(tray) = &tray {
            tray.update(service.tray_state());
        }
        let deadline = service.director.deadline();
        tokio::select! {
            _ = check.tick() => service.check(),
            Some(event) = telemetry_events.recv() => service.follow(event),
            Some(event) = audio_events.recv() => service.player.handle(event),
            Some((request, answer)) = calls.recv() => {
                let quit = service.handle(request);
                let _ = answer.send(service.status());
                if quit {
                    // Give the answer time to reach the settings app.
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    return Ok(());
                }
            }
            Some(request) = choices.recv() => {
                if service.handle(request) {
                    return Ok(());
                }
            }
            () = wait_until(deadline) => service.direct(),
        }
    }
}

async fn wait_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline.into()).await,
        None => future::pending().await,
    }
}

fn name(track: &Path) -> Option<String> {
    Some(track.file_name()?.to_string_lossy().into_owned())
}

fn millis(time: Duration) -> u64 {
    time.as_millis().try_into().unwrap_or(u64::MAX)
}

impl Service<'_> {
    /// Looks after everything that has no event of its own.
    fn check(&mut self) {
        if process::is_running(self.game) {
            if self.connection == Connection::WaitingForGame {
                self.connect();
            }
        } else if self.connection != Connection::WaitingForGame {
            self.telemetry = None;
            self.connection = Connection::WaitingForGame;
            self.snapshot = Snapshot::default();
            self.direct();
        }
        if self.preview.as_ref().is_some_and(|preview| preview.until <= Instant::now()) {
            self.preview = None;
            self.apply();
        }
        self.player.recover();
    }

    fn connect(&mut self) {
        let passphrase =
            secret::load().ok().flatten().and_then(|text| Passphrase::parse(&text).ok().flatten());
        let Some(passphrase) = passphrase else {
            self.telemetry = None;
            self.connection = Connection::PassphraseMissing;
            return;
        };
        self.connection = Connection::Connecting;
        self.telemetry = Some(Telemetry::start(
            self.config.address.clone(),
            passphrase,
            self.telemetry_events.clone(),
        ));
    }

    fn follow(&mut self, event: telemetry::Event) {
        if self.telemetry.is_none() {
            // A late message of a connection that was already closed.
            return;
        }
        match event {
            telemetry::Event::Connection(connection) => self.connection = connection,
            telemetry::Event::Snapshot(snapshot) => {
                if snapshot.places != self.snapshot.places && self.visited.record(&snapshot.places)
                {
                    // Losing the list is harmless, it fills again while playing.
                    let _ = self.visited.save();
                }
                self.snapshot = *snapshot;
                self.direct();
            }
        }
    }

    /// Lets the rules decide and plays the result.
    fn direct(&mut self) {
        if self.director.update(&self.config, &self.snapshot, Instant::now()) {
            self.apply();
        }
    }

    fn wanted(&self) -> Option<&Trigger> {
        match &self.preview {
            Some(preview) => Some(&preview.trigger),
            None => self.director.current(),
        }
    }

    /// Whether the music that is wanted at the moment is paused.
    fn is_paused(&self) -> bool {
        self.preview.as_ref().map_or(self.director.is_paused(), |preview| preview.paused)
    }

    fn set_paused(&mut self, paused: bool) {
        match &mut self.preview {
            Some(preview) => preview.paused = paused,
            None => self.director.set_paused(paused),
        }
    }

    /// Music changes with a crossfade in the game. Whatever the user does by hand works at once.
    fn apply(&mut self) {
        let fade = if self.preview.is_some() { 0 } else { self.config.fade_ms.into() };
        self.switch(Duration::from_millis(fade));
    }

    fn switch(&mut self, fade: Duration) {
        match self.scene() {
            Some(scene) => {
                let level = self.config.level_of(&scene);
                self.player.play(&scene, level, fade, self.is_paused());
            }
            None => self.player.stop(fade),
        }
    }

    /// The scene that should play, if it has music.
    fn scene(&self) -> Option<Scene> {
        let scene = self.config.scene(self.wanted()?).filter(|scene| !scene.music.is_empty())?;
        let in_order = self.preview.as_ref().is_some_and(|preview| preview.in_order);
        Some(Scene { shuffle: scene.shuffle && !in_order, ..scene.clone() })
    }

    fn preview(&mut self, trigger: Trigger, track: Option<PathBuf>) {
        let until = Instant::now() + PREVIEW_TIMEOUT;
        self.preview = Some(Preview { trigger, in_order: track.is_some(), paused: false, until });
        match (self.scene(), track) {
            (Some(scene), Some(track)) => {
                self.player.play_track(&scene, self.config.level_of(&scene), &track);
            }
            _ => {
                // The same scene can still be fading in for the game. The preview starts at once.
                self.player.stop(Duration::ZERO);
                self.apply();
            }
        }
    }

    fn stop_preview(&mut self) {
        if self.preview.take().is_some() {
            self.player.stop(Duration::ZERO);
            // The music of the game comes back.
            self.apply();
        }
    }

    fn reload(&mut self) {
        match Config::load() {
            Ok(config) => {
                let moved = config.address != self.config.address;
                self.config = config;
                self.settings_unreadable = false;
                if moved || self.telemetry.is_none() || self.connection != Connection::Connected {
                    // The next check connects again if the game runs.
                    self.telemetry = None;
                    self.connection = Connection::WaitingForGame;
                }
            }
            // Keep the last good settings.
            Err(_) => self.settings_unreadable = true,
        }
        self.player.set_device(self.config.output.clone());
        self.player.forget_positions();
        self.director.reconsider(&self.config, &self.snapshot);
        self.apply();
    }

    /// Handles a request of the settings app or the icon. Returns whether the service should end.
    fn handle(&mut self, request: Request) -> bool {
        match request {
            Request::Status => {
                if let Some(preview) = &mut self.preview {
                    preview.until = Instant::now() + PREVIEW_TIMEOUT;
                }
            }
            Request::Reload => {
                self.reload();
                self.check();
            }
            Request::Preview { trigger, track } => self.preview(trigger, track),
            Request::StopPreview => self.stop_preview(),
            Request::NextTrack => {
                self.set_paused(false);
                self.player.next_track();
            }
            Request::PreviousTrack => {
                self.set_paused(false);
                self.player.previous_track();
            }
            Request::Seek { position_ms } => self.player.seek(Duration::from_millis(position_ms)),
            Request::SetPaused { paused } => {
                self.set_paused(paused);
                self.switch(Duration::ZERO);
            }
            Request::ForgetPlaces => {
                self.visited = VisitedPlaces::default();
                let _ = self.visited.save();
            }
            Request::Quit => return true,
        }
        false
    }

    fn tray_state(&self) -> tray::State {
        tray::State {
            language: self.config.language,
            track: self.player.track().and_then(name),
            paused: self.is_paused(),
        }
    }

    fn status(&self) -> Status {
        Status {
            version: ambience_core::VERSION.to_owned(),
            connection: self.connection.clone(),
            snapshot: self.snapshot.clone(),
            scene: self.wanted().cloned(),
            previewing: self.preview.is_some(),
            paused: self.is_paused(),
            track: self.player.track().and_then(name),
            path: self.player.track().map(Path::to_owned),
            position_ms: millis(self.player.position()),
            duration_ms: self.player.duration().map(millis),
            problem: if self.settings_unreadable {
                Some(Problem::UnreadableSettings)
            } else {
                self.player.problem().cloned()
            },
        }
    }
}
