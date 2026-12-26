//! The settings app of Better Ambience.
//!
//! It edits the settings file and talks to the background service. The service is a separate
//! program, so the music can go on when this window closes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod service;
mod shell;
mod song;
mod update;

use std::{
    fs, io,
    path::{Path, PathBuf},
    slice,
};

use ambience_core::{
    config::{AudioDevice, Config, Language, Trigger},
    folders,
    ipc::{self, Request, Status},
    library, paths,
    places::{CATALOG, CatalogPlace, JURISDICTIONS, VisitedPlace, VisitedPlaces},
    preset::{self, Match, Preset},
    secret,
};
use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;
use song::Song;
use tauri::{AppHandle, Manager};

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
    PresetUnreadable,
    PresetEmpty,
    PresetNotSaved,
    UpdateFailed,
    FolderFailed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Setup {
    version: &'static str,
    /// No settings were ever saved on this computer.
    first_run: bool,
    config: Config,
    settings_readable: bool,
    catalog: &'static [CatalogPlace],
    jurisdictions: &'static [&'static str],
    visited: Vec<VisitedPlace>,
    /// The presets that come with the app.
    presets: Vec<Preset>,
    passphrase_stored: bool,
    autostart: bool,
    /// The language of Windows, or English if the app doesn't speak it.
    system_language: Language,
    /// Where the music folder lies if the player has no other wish.
    music_folder: Option<PathBuf>,
}

#[tauri::command(async)]
fn load(app: AppHandle) -> Setup {
    let config = Config::load();
    Setup {
        version: ambience_core::VERSION,
        first_run: !paths::config_file().exists(),
        settings_readable: config.is_ok(),
        config: config.unwrap_or_default(),
        catalog: CATALOG,
        jurisdictions: JURISDICTIONS,
        visited: visited(),
        presets: preset::built_in(),
        passphrase_stored: secret::is_stored(),
        autostart: autostart::is_enabled(),
        system_language: Language::of_windows(),
        music_folder: app.path().audio_dir().ok().map(|music| music.join(folders::NAME)),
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
            tracks: library::tracks(slice::from_ref(&path)).len(),
            path,
        })
        .collect()
}

/// The audio files of a folder, in the order in which the player goes through them.
#[tauri::command(async)]
fn tracks(folder: PathBuf) -> Vec<PathBuf> {
    library::tracks(&[folder])
}

/// Creates the music folder with a place for every situation.
#[tauri::command(async)]
fn create_folders(root: PathBuf) -> Result<(), Failure> {
    folders::create(&root).map_err(|_| Failure::FolderFailed)
}

#[derive(Serialize)]
struct SceneFolder {
    path: PathBuf,
    /// The closest folder that exists, for windows in which the user chooses songs.
    start: Option<PathBuf>,
    tracks: usize,
}

/// The place of a situation in the music folder.
#[tauri::command(async)]
fn scene_folder(root: PathBuf, trigger: Trigger) -> SceneFolder {
    let path = root.join(folders::of(&trigger, &visited()));
    let start = path.ancestors().find(|folder| folder.is_dir()).map(Path::to_owned);
    SceneFolder { tracks: library::tracks(slice::from_ref(&path)).len(), start, path }
}

/// Shows a folder in the Explorer. Places that the player found get their folder only now.
#[tauri::command(async)]
fn open_folder(path: PathBuf) -> Result<(), Failure> {
    fs::create_dir_all(&path).map_err(|_| Failure::FolderFailed)?;
    shell::open(&path).then_some(()).ok_or(Failure::FolderFailed)
}

/// Title, artist and cover of an audio file.
#[tauri::command(async)]
fn song(path: PathBuf) -> Song {
    song::read(&path)
}

/// The devices that can play the music.
#[tauri::command(async)]
fn outputs() -> Vec<AudioDevice> {
    let Ok(devices) = cpal::default_host().output_devices() else { return Vec::new() };
    devices
        .filter_map(|device| {
            let name = device.description().ok()?.name().to_owned();
            Some(AudioDevice { id: device.id().ok()?.to_string(), name })
        })
        .collect()
}

#[tauri::command(async)]
fn read_preset(path: PathBuf) -> Result<Preset, Failure> {
    preset::read(&path).map_err(|_| Failure::PresetUnreadable)
}

#[tauri::command(async)]
fn search_preset(preset: Preset, folder: PathBuf) -> Match {
    preset.search(&folder)
}

/// Writes the saved settings as a preset.
#[tauri::command(async)]
fn save_preset(path: PathBuf, name: String) -> Result<(), Failure> {
    let config = Config::load().map_err(|_| Failure::SettingsUnreadable)?;
    let preset = Preset::from_config(&config, &name);
    if preset.scenes.is_empty() {
        return Err(Failure::PresetEmpty);
    }
    preset.save(&path).map_err(|_| Failure::PresetNotSaved)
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
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            if arguments.iter().any(|argument| argument == ambience_core::QUIT_ARGUMENT) {
                app.exit(0);
            } else if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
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
            tracks,
            song,
            outputs,
            read_preset,
            search_preset,
            save_preset,
            audio_extensions,
            create_folders,
            scene_folder,
            open_folder,
            update::find_update,
            update::install_update,
            update::open_downloads,
        ])
        .run(tauri::generate_context!());
    if result.is_err() {
        std::process::exit(1);
    }
}
