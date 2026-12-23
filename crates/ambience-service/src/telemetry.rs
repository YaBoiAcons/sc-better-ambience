//! Follows the telemetry service of the game.

use std::time::{Duration, Instant};

use ambience_core::{ipc::Connection, snapshot::Snapshot};
use sc_telemetry_client::{
    ClientError, Passphrase, connect, list_triggerable_actions, service_client,
};
use sc_telemetry_proto::v1::TelemetryStreamRequest;
use tokio::{sync::mpsc::UnboundedSender, task::JoinHandle, time::sleep};

use crate::tracker::Tracker;

const RETRY_FIRST: Duration = Duration::from_secs(2);
const RETRY_LAST: Duration = Duration::from_secs(15);

#[derive(Debug, PartialEq)]
pub enum Event {
    Connection(Connection),
    Snapshot(Box<Snapshot>),
}

/// A running connection. Dropping it closes the connection.
pub struct Telemetry(JoinHandle<()>);

impl Drop for Telemetry {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Telemetry {
    /// Connects and stays connected. Snapshots are sent only when something changed.
    pub fn start(address: String, passphrase: Passphrase, events: UnboundedSender<Event>) -> Self {
        Self(tokio::spawn(async move {
            let mut delay = RETRY_FIRST;
            loop {
                let mut connected = false;
                let result = follow(&address, &passphrase, &events, &mut connected).await;
                // The game may be gone, so nothing of the old situation is certain any more.
                let _ = events.send(Event::Snapshot(Box::default()));
                if let Err(ClientError::Unauthenticated) = result {
                    // Trying again with the same passphrase can only fail again.
                    let _ = events.send(Event::Connection(Connection::PassphraseRejected));
                    return;
                }
                let _ = events.send(Event::Connection(Connection::Connecting));
                if connected {
                    delay = RETRY_FIRST;
                }
                sleep(delay).await;
                delay = (delay * 2).min(RETRY_LAST);
            }
        }))
    }
}

async fn follow(
    address: &str,
    passphrase: &Passphrase,
    events: &UnboundedSender<Event>,
    connected: &mut bool,
) -> Result<(), ClientError> {
    let link = connect(address, Some(passphrase)).await?;
    // A stream opens even with a wrong passphrase and fails later. This harmless query is answered
    // only when the passphrase is right.
    list_triggerable_actions(&link).await?;
    let mut frames =
        service_client(&link).telemetry_stream(TelemetryStreamRequest {}).await?.into_inner();
    *connected = true;
    let _ = events.send(Event::Connection(Connection::Connected));

    let mut tracker = Tracker::default();
    let mut last = Snapshot::default();
    while let Some(frame) = frames.message().await? {
        let snapshot = tracker.absorb(frame, Instant::now());
        if snapshot != last {
            last.clone_from(&snapshot);
            let _ = events.send(Event::Snapshot(Box::new(snapshot)));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ambience_core::snapshot::Session;
    use sc_telemetry_mock::MockServer;
    use sc_telemetry_proto::v1::{GameFrame, GameState, TelemetryStreamResponse};
    use tokio::sync::mpsc;

    fn frame(state: GameState) -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            game: Some(GameFrame { state: state.into(), ..Default::default() }),
            ..Default::default()
        }
    }

    fn passphrase(text: &str) -> Passphrase {
        Passphrase::parse(text).expect("is valid").expect("is not empty")
    }

    async fn next(events: &mut mpsc::UnboundedReceiver<Event>) -> Event {
        tokio::time::timeout(Duration::from_secs(5), events.recv())
            .await
            .expect("arrives in time")
            .expect("the task runs")
    }

    #[tokio::test]
    async fn equal_frames_give_one_snapshot() {
        let game = MockServer::builder()
            .frames([GameState::FrontEnd, GameState::FrontEnd, GameState::InGame].map(frame))
            .passphrase("secret")
            .start()
            .await;
        let (sender, mut events) = mpsc::unbounded_channel();
        let _telemetry = Telemetry::start(game.addr().to_string(), passphrase("secret"), sender);

        assert_eq!(next(&mut events).await, Event::Connection(Connection::Connected));
        for expected in [Session::MainMenu, Session::InGame] {
            let Event::Snapshot(snapshot) = next(&mut events).await else {
                panic!("expected a snapshot");
            };
            assert_eq!(snapshot.session, expected);
        }
    }

    #[tokio::test]
    async fn a_wrong_passphrase_is_tried_once() {
        let game = MockServer::builder().passphrase("secret").start().await;
        let (sender, mut events) = mpsc::unbounded_channel();
        let telemetry = Telemetry::start(game.addr().to_string(), passphrase("wrong"), sender);

        assert_eq!(next(&mut events).await, Event::Snapshot(Box::default()));
        assert_eq!(next(&mut events).await, Event::Connection(Connection::PassphraseRejected));
        assert!(events.recv().await.is_none(), "the task has ended");
        drop(telemetry);
    }
}
