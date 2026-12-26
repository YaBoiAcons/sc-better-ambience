//! Shared logic of Better Ambience.
//!
//! This crate knows nothing about the game's network protocol, audio output or user interface:
//!
//! - [`snapshot`] describes what the player is doing right now.
//! - [`config`] holds the settings, including the scenes and their music.
//! - [`director`] decides which scene should play for a snapshot.
//! - [`folders`] gives every situation its place in the music folder.
//! - [`loudness`] makes tracks equally loud.
//! - [`mission`] guesses the kind of a contract from its texts.
//! - [`places`] lists well-known places and remembers the ones the player visits.
//! - [`preset`] shares scenes with other players and finds their songs in a folder.
//! - [`ipc`] defines the messages between the settings app and the background service.
//! - [`secret`] stores the telemetry passphrase encrypted for the current Windows user.

pub mod config;
pub mod director;
pub mod folders;
pub mod ipc;
pub mod library;
pub mod loudness;
pub mod mission;
pub mod paths;
pub mod places;
pub mod preset;
pub mod secret;
pub mod snapshot;
pub mod store;

/// Asks the settings app to end. The player passes it on when the user quits from its icon.
pub const QUIT_ARGUMENT: &str = "--quit";

/// The version of this build. Release builds set `BETTER_AMBIENCE_VERSION`.
pub const VERSION: &str = match option_env!("BETTER_AMBIENCE_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};
