//! The settings app of Verse Ambience.
//!
//! It edits the settings file and talks to the background service. The service is a separate
//! program, so closing this window never stops the music.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod service;

use std::{io, path::PathBuf};

use ambience_core::{
    config::Config,
    ipc::{self, Request, Status},
    library,
    places::{CATALOG, CatalogPlace, JURISDICTIONS, VisitedPlace, VisitedPlaces},
    secret,
};
use serde::Serialize;
use tauri::Manager;

/// Error codes that the user interface translates.
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum Failure {
    SettingsUnreadable,
    NotSaved,
    InvalidPassphrase,
    ServiceMissing,
    ServiceNotStarted,
    AutostartFailed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Setup {
    version: &'static str,
    config: Config,
    settings_readable: bool,
    catalog: &'static [CatalogPlace],
    jurisdictions: &'static [&'static str],
    visited: Vec<VisitedPlace>,
    passphrase_stored: bool,
    autostart: bool,
    /// Two-letter code of the Windows display language.
    system_language: String,
}

#[tauri::command(async)]
fn load() -> Setup {
    let config = Config::load();
    Setup {
        version: ambience_core::VERSION,
        settings_readable: config.is_ok(),
        config: config.unwrap_or_default(),
        catalog: CATALOG,
        jurisdictions: JURISDICTIONS,
        visited: visited(),
        passphrase_stored: secret::is_stored(),
        autostart: autostart::is_enabled(),
        system_language: service::system_language(),
    }
}

#[tauri::command(async)]
fn visited() -> Vec<VisitedPlace> {
    VisitedPlaces::load().unwrap_or_default().places
}

/// Saves the settings and returns them as they were stored.
#[tauri::command(async)]
fn save(mut config: Config) -> Result<Config, Failure> {
    // Settings that can't be read must not be replaced by a window that shows the defaults.
    Config::load().map_err(|_| Failure::SettingsUnreadable)?;
    config.save().map_err(|_| Failure::NotSaved)?;
    notify(&Request::Reload);
    Ok(config)
}

#[tauri::command(async)]
fn set_passphrase(text: String) -> Result<(), Failure> {
    let passphrase = secret::parse(&text).ok_or(Failure::InvalidPassphrase)?;
    secret::save(passphrase).map_err(|_| Failure::NotSaved)?;
    notify(&Request::Reload);
    Ok(())
}

#[tauri::command(async)]
fn clear_passphrase() -> Result<(), Failure> {
    secret::clear().map_err(|_| Failure::NotSaved)?;
    notify(&Request::Reload);
    Ok(())
}

/// Sends a request to the service. Returns `None` when the service isn't running.
#[tauri::command(async)]
fn ask(request: Request) -> Option<Status> {
    ipc::send(&request).ok()
}

#[tauri::command(async)]
fn start_service() -> Result<(), Failure> {
    service::start().map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => Failure::ServiceMissing,
        _ => Failure::ServiceNotStarted,
    })
}

#[tauri::command(async)]
fn set_autostart(enabled: bool) -> Result<(), Failure> {
    let result = if enabled {
        service::executable().and_then(|path| autostart::enable(&path))
    } else {
        autostart::disable()
    };
    result.map_err(|_| Failure::AutostartFailed)
}

#[tauri::command(async)]
fn forget_places() -> Result<(), Failure> {
    // A running service holds the list in memory and must forget it as well.
    if ipc::send(&Request::ForgetPlaces).is_ok() {
        return Ok(());
    }
    VisitedPlaces::default().save().map_err(|_| Failure::NotSaved)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MusicEntry {
    path: PathBuf,
    folder: bool,
    /// Playable files. Zero means that the entry is missing or has nothing to play.
    tracks: usize,
}

#[tauri::command(async)]
fn inspect(music: Vec<PathBuf>) -> Vec<MusicEntry> {
    music
        .into_iter()
        .map(|path| MusicEntry {
            folder: path.is_dir(),
            tracks: library::tracks(std::slice::from_ref(&path)).len(),
            path,
        })
        .collect()
}

#[tauri::command]
fn audio_extensions() -> &'static [&'static str] {
    library::EXTENSIONS
}

fn notify(request: &Request) {
    // Without a running service there is nobody to tell. It reads the files when it starts.
    let _ = ipc::send(request);
}

fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            load,
            visited,
            save,
            set_passphrase,
            clear_passphrase,
            ask,
            start_service,
            set_autostart,
            forget_places,
            inspect,
            audio_extensions,
        ])
        .run(tauri::generate_context!());
    if result.is_err() {
        std::process::exit(1);
    }
}
