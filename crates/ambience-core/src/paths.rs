//! Where the app keeps its files.

use std::{env, path::PathBuf};

/// Overrides the data folder. Used by tests and the simulator.
pub const HOME_VARIABLE: &str = "BETTER_AMBIENCE_HOME";

pub fn data_folder() -> PathBuf {
    if let Some(home) = env::var_os(HOME_VARIABLE) {
        return PathBuf::from(home);
    }
    env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir).join("Better Ambience")
}

pub fn config_file() -> PathBuf {
    data_folder().join("config.json")
}

pub fn places_file() -> PathBuf {
    data_folder().join("places.json")
}

pub fn loudness_file() -> PathBuf {
    data_folder().join("loudness.json")
}

pub fn passphrase_file() -> PathBuf {
    data_folder().join("passphrase.bin")
}
