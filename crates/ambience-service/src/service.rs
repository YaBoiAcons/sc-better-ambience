//! Connects the parts: game, telemetry, rules, music and settings app.

use std::{
    future, io,
    time::{Duration, Instant},
};

use ambience_core::{
    config::{Config, Trigger},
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
    paused: bool,
    preview: Option<(Trigger, Instant)>,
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
        paused: false,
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
        if self.preview.as_ref().is_some_and(|(_, until)| *until <= Instant::now()) {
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
            Some((trigger, _)) => Some(trigger),
            None if self.paused => None,
            None => self.director.current(),
        }
    }

    fn apply(&mut self) {
        let scene = self
            .wanted()
            .and_then(|trigger| self.config.scene(trigger))
            .filter(|scene| !scene.music.is_empty())
            .cloned();
        match scene {
            Some(scene) => {
                let fade = Duration::from_millis(self.config.fade_ms.into());
                self.player.play(&scene, scene.volume * self.config.volume, fade);
            }
            None => self.player.stop(),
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
        self.player.forget_positions();
        self.direct();
        self.apply();
    }

    /// Handles a request of the settings app or the icon. Returns whether the service should end.
    fn handle(&mut self, request: Request) -> bool {
        match request {
            Request::Status => {
                if let Some((_, until)) = &mut self.preview {
                    *until = Instant::now() + PREVIEW_TIMEOUT;
                }
            }
            Request::Reload => {
                self.reload();
                self.check();
            }
            Request::Preview { trigger } => {
                self.preview = Some((trigger, Instant::now() + PREVIEW_TIMEOUT));
                self.apply();
            }
            Request::StopPreview => {
                self.preview = None;
                self.apply();
            }
            Request::NextTrack => self.player.next_track(),
            Request::SetPaused { paused } => {
                self.paused = paused;
                self.apply();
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
            track: self.player.track(),
            paused: self.paused,
        }
    }

    fn status(&self) -> Status {
        Status {
            version: ambience_core::VERSION.to_owned(),
            connection: self.connection.clone(),
            snapshot: self.snapshot.clone(),
            scene: self.wanted().cloned(),
            previewing: self.preview.is_some(),
            paused: self.paused,
            track: self.player.track(),
            problem: if self.settings_unreadable {
                Some(Problem::UnreadableSettings)
            } else {
                self.player.problem().cloned()
            },
        }
    }
}
