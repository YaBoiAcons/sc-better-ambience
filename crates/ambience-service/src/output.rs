//! The audio device that the music goes to.

use ambience_core::config::AudioDevice;
use rodio::{
    DeviceSinkBuilder, MixerDeviceSink,
    cpal::{
        self, Device, ErrorKind,
        traits::{DeviceTrait, HostTrait},
    },
    mixer::Mixer,
};
use tokio::sync::mpsc::UnboundedSender;

use crate::audio::Event;

pub struct Output {
    sink: MixerDeviceSink,
    /// The wanted device is missing, so the default one plays the music for now.
    substitute: bool,
}

impl Output {
    /// Opens the wanted device, or the default one of Windows.
    pub fn open(wanted: Option<&AudioDevice>, events: &UnboundedSender<Event>) -> Option<Self> {
        let chosen = wanted
            .and_then(find)
            .and_then(|device| open(DeviceSinkBuilder::from_device(device).ok()?, events.clone()));
        let substitute = wanted.is_some() && chosen.is_none();
        let sink = match chosen {
            Some(sink) => sink,
            None => open(DeviceSinkBuilder::from_default_device().ok()?, events.clone())?,
        };
        Some(Self { sink, substitute })
    }

    pub fn mixer(&self) -> &Mixer {
        self.sink.mixer()
    }

    /// Whether the wanted device came back and should take over.
    pub fn is_outdated(&self, wanted: Option<&AudioDevice>) -> bool {
        self.substitute && wanted.and_then(find).is_some()
    }
}

fn find(wanted: &AudioDevice) -> Option<Device> {
    let devices: Vec<_> = cpal::default_host().output_devices().ok()?.collect();
    let same_id = |device: &Device| device.id().is_ok_and(|id| id.to_string() == wanted.id);
    let same_name = |device: &Device| device.description().is_ok_and(|d| d.name() == wanted.name);
    let index = devices.iter().position(same_id).or_else(|| devices.iter().position(same_name))?;
    devices.into_iter().nth(index)
}

fn open(builder: DeviceSinkBuilder, events: UnboundedSender<Event>) -> Option<MixerDeviceSink> {
    let mut sink = builder
        .with_error_callback(move |error: cpal::Error| {
            let harmless = matches!(
                error.kind(),
                ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied | ErrorKind::Xrun
            );
            if !harmless {
                let _ = events.send(Event::DeviceLost);
            }
        })
        .open_stream()
        .ok()?;
    sink.log_on_drop(false);
    Some(sink)
}
