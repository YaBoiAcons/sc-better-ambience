//! Messages between the settings app and the background service.
//!
//! The service listens on a named pipe that only the current Windows user can open. A client
//! sends one JSON request per line and reads one JSON [`Status`] per line.

use std::{
    fs::OpenOptions,
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{config::Trigger, places, snapshot::Snapshot};

/// Longest accepted request.
pub const MAX_REQUEST_BYTES: u64 = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Request {
    Status,
    /// Read settings and passphrase again.
    Reload,
    /// Play a scene now, whatever happens in the game.
    Preview {
        trigger: Trigger,
        /// Begins with this file and goes on in the order of the list.
        #[serde(default)]
        track: Option<PathBuf>,
    },
    StopPreview,
    NextTrack,
    /// Start the track again, or go to the one before it if it has only just begun.
    PreviousTrack,
    /// Go on from another position of the track.
    Seek {
        position_ms: u64,
    },
    /// Pause or continue what plays at the moment, which can be a preview.
    SetPaused {
        paused: bool,
    },
    /// Forget all visited places.
    ForgetPlaces,
    /// End the service.
    Quit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    /// The game is not running.
    #[default]
    WaitingForGame,
    /// No passphrase is stored.
    PassphraseMissing,
    /// The game runs but its telemetry service does not answer (yet).
    Connecting,
    /// The game refused the passphrase.
    PassphraseRejected,
    Connected,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub version: String,
    pub connection: Connection,
    pub snapshot: Snapshot,
    pub scene: Option<Trigger>,
    pub previewing: bool,
    pub paused: bool,
    /// File name of the current track without its folder.
    pub track: Option<String>,
    /// The current track with its folder.
    pub path: Option<PathBuf>,
    pub position_ms: u64,
    /// Not every file tells how long it is.
    pub duration_ms: Option<u64>,
    /// The last problem worth showing, for example a file that can't be played.
    pub problem: Option<Problem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    UnreadableSettings,
    UnreadableTrack { name: String },
    NoPlayableTrack,
    NoAudioDevice,
}

/// The pipe name contains the user name, because all users of a computer share one namespace.
pub fn pipe_name() -> String {
    let suffix = std::env::var("BETTER_AMBIENCE_PIPE")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    format!(r"\\.\pipe\better-ambience-{}", places::fold(&suffix))
}

const ERROR_PIPE_BUSY: i32 = 231;

/// Sends one request and waits for the answer. Fails with [`io::ErrorKind::NotFound`] when the
/// service isn't running.
pub fn send(request: &Request) -> io::Result<Status> {
    let mut pipe = {
        let mut attempts = 0;
        loop {
            match OpenOptions::new().read(true).write(true).open(pipe_name()) {
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) && attempts < 20 => {
                    attempts += 1;
                    thread::sleep(Duration::from_millis(25));
                }
                result => break result?,
            }
        }
    };
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    pipe.write_all(&line)?;
    let mut answer = String::new();
    BufReader::new(pipe).read_line(&mut answer)?;
    Ok(serde_json::from_str(&answer)?)
}
