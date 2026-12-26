//! Plays a fake game session, so Better Ambience can be tried without the game.
//!
//! ```text
//! ambience-simulator run      # serve the session, set up a demo folder on first use
//! ambience-simulator status   # print what the background service is doing
//! ambience-simulator quit     # end the background service
//! ```
//!
//! Set `BETTER_AMBIENCE_HOME` to a scratch folder before you use it, and start the service with
//! the same variable and `BETTER_AMBIENCE_GAME=ambience-simulator.exe`.

mod session;
mod tones;

use std::{error::Error, time::Duration};

use ambience_core::{
    config::{Config, Scene, Trigger},
    ipc::{self, Request},
    mission::MissionCategory,
    paths, secret,
    snapshot::{Activity, Place},
};
use sc_telemetry_mock::MockServer;

const PASSPHRASE: &str = "simulator";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if std::env::var_os(paths::HOME_VARIABLE).is_none() {
        return Err(format!("set {} to a scratch folder first", paths::HOME_VARIABLE).into());
    }
    match std::env::args().nth(1).as_deref() {
        Some("run") => run().await,
        Some("status") => print(&Request::Status),
        Some("quit") => print(&Request::Quit),
        _ => Err("usage: ambience-simulator run | status | quit".into()),
    }
}

fn print(request: &Request) -> Result<(), Box<dyn Error>> {
    println!("{}", serde_json::to_string_pretty(&ipc::send(request)?)?);
    Ok(())
}

async fn run() -> Result<(), Box<dyn Error>> {
    let seconds = std::env::args().nth(2).and_then(|text| text.parse().ok()).unwrap_or(12);
    let steps = session::steps();
    let frames = steps.iter().flat_map(|step| {
        let count = seconds * 1_000 / session::INTERVAL.as_millis() as usize;
        (0..count).map(move |index| step.frame_at(index as f32 / count as f32))
    });
    let game = MockServer::builder()
        .frames(frames)
        .interval(session::INTERVAL)
        .passphrase(PASSPHRASE)
        .start()
        .await;
    prepare_home(&game.addr().to_string())?;
    println!("telemetry at {}, waiting for the service", game.addr());

    game.wait_for_stream_opens(1, Duration::from_secs(600)).await;
    for step in &steps {
        println!("{}", step.name);
        tokio::time::sleep(Duration::from_secs(seconds as u64)).await;
    }
    println!("end of the session, press Ctrl+C");
    tokio::signal::ctrl_c().await?;
    Ok(())
}

/// Points the settings at the simulator and adds demo music where there is none.
fn prepare_home(address: &str) -> Result<(), Box<dyn Error>> {
    let mut config = Config::load()?;
    config.address = address.to_owned();
    if config.scenes.is_empty() {
        let place = |name: &str| Trigger::Place {
            place: Place { name: name.to_owned(), ..Place::default() },
            system: None,
        };
        let triggers = [
            Trigger::MainMenu,
            place("Lorville"),
            Trigger::Cockpit,
            Trigger::QuantumTravel,
            Trigger::Activity { activity: Activity::Mining },
            Trigger::Mission { category: MissionCategory::Bounty },
            Trigger::Combat,
        ];
        for (index, trigger) in triggers.into_iter().enumerate() {
            let file = paths::data_folder().join("music").join(format!("tone-{index}.wav"));
            tones::write(&file, 220.0 * 2f32.powf(index as f32 / 6.0))?;
            config.scenes.push(Scene::new(trigger, vec![file]));
        }
        config.volume = 0.3;
    }
    config.save()?;
    secret::save(PASSPHRASE)?;
    Ok(())
}
