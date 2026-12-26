//! The background process of Better Ambience.
//!
//! It waits for the game, follows the telemetry service and plays the matching music. Everything
//! runs on one thread; an audio thread exists only while music plays, another one waits for clicks on
//! the icon next to the clock, and a third one measures the loudness of new tracks. The process never opens the game process, never reads game
//! memory and never sends anything to the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod meter;
mod output;
mod pipe;
mod player;
mod process;
mod service;
mod ship;
mod telemetry;
mod tracker;
mod tray;
mod trip;

use std::process::ExitCode;

const GAME_EXECUTABLE: &str = "StarCitizen.exe";

fn main() -> ExitCode {
    process::lower_priority();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let Ok(runtime) = runtime else {
        return ExitCode::FAILURE;
    };
    // The simulator stands in for the game during development.
    let game = std::env::var("BETTER_AMBIENCE_GAME").unwrap_or_else(|_| GAME_EXECUTABLE.to_owned());
    match runtime.block_on(service::run(&game)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
