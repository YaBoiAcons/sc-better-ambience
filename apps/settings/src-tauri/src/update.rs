//! Finds newer releases on GitHub and installs them.
//!
//! The updater only accepts setup files that carry the signature of this project, see
//! `tools/release/sign.sh`.

use std::env;

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{Failure, shell};

const DOWNLOADS: &str = "https://github.com/YaBoiAcons/sc-better-ambience/releases/latest";

#[derive(Serialize)]
pub struct Release {
    version: String,
    /// The portable version has no setup that could replace it.
    installable: bool,
}

async fn newest(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater()?.check().await
}

/// A newer release, if there is one. Without an answer from GitHub there is nothing to tell.
#[tauri::command]
pub async fn find_update(app: AppHandle) -> Option<Release> {
    let version = newest(&app).await.ok()??.version;
    Some(Release { version, installable: is_installed() })
}

/// Downloads the newest release and starts its setup, which ends this app and opens it again.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), Failure> {
    let update = newest(&app).await.map_err(|_| Failure::UpdateFailed)?;
    let update = update.ok_or(Failure::UpdateFailed)?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(|_| Failure::UpdateFailed)
}

/// Shows the newest release in the browser.
#[tauri::command(async)]
pub fn open_downloads() -> Result<(), Failure> {
    shell::open(DOWNLOADS).then_some(()).ok_or(Failure::UpdateFailed)
}

/// The setup puts its uninstaller next to this program.
fn is_installed() -> bool {
    env::current_exe().is_ok_and(|path| path.with_file_name("uninstall.exe").is_file())
}
