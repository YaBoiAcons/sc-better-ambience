//! Gives the program an icon and a description, so users recognise it in the task manager.

use std::{env, io};

fn main() -> io::Result<()> {
    const ICON: &str = "../../apps/settings/src-tauri/icons/icon.ico";
    println!("cargo::rerun-if-changed={ICON}");
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    winresource::WindowsResource::new()
        .set_icon(ICON)
        .set("FileDescription", "Better Ambience background player")
        .set("ProductName", "Better Ambience")
        .compile()
}
