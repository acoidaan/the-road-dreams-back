use crate::synth::{Shared, Synth};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// seconds between one try and the next
const RETRY: f32 = 3.0;

/// what plays the sound, it lasts as long as this is kept
pub struct Speakers {
    shared: Arc<Shared>,
    stream: Option<Stream>,
    /// the audio thread writes here that it has nowhere to play
    lost: Arc<AtomicBool>,
    /// seconds until it can try again
    wait: f32,
}

impl Speakers {
    /// without sound the game is still playable
    pub fn new(shared: Arc<Shared>) -> Speakers {
        let mut speakers = Speakers {
            shared,
            stream: None,
            lost: Arc::default(),
            wait: 0.0,
        };
        speakers.start();
        speakers
    }

    fn start(&mut self) {
        // the old one has to leave before
        self.stream = None;
        self.lost.store(false, Ordering::Relaxed);
        self.shared.forget();
        self.stream = start(self.shared.clone(), self.lost.clone())
            .inspect_err(|error| eprintln!("no sound: {error}"))
            .ok();
    }

    /// headphones come and go, then the sound has to start again in what is left
    pub fn check(&mut self, dt: f32) {
        self.wait -= dt;
        if self.wait > 0.0 || !self.lost.load(Ordering::Relaxed) {
            return;
        }
        self.wait = RETRY;
        self.start();
        if self.stream.is_none() {
            self.lost.store(true, Ordering::Relaxed);
        }
    }
}

fn start(shared: Arc<Shared>, lost: Arc<AtomicBool>) -> Result<Stream, Box<dyn Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("there is no audio output")?;
    let config = device.default_output_config()?;
    let format = config.sample_format();
    let config: StreamConfig = config.into();

    let stream = match format {
        SampleFormat::I16 => open::<i16>(&device, config, shared, lost)?,
        SampleFormat::I32 => open::<i32>(&device, config, shared, lost)?,
        // most systems use this one or convert it on their own
        _ => open::<f32>(&device, config, shared, lost)?,
    };
    stream.play()?;
    Ok(stream)
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    shared: Arc<Shared>,
    lost: Arc<AtomicBool>,
) -> Result<Stream, Box<dyn Error>> {
    let channels = config.channels as usize;
    let mut synth = Synth::new(shared, config.sample_rate as f32);

    // this runs in the audio thread: no memory is reserved here and nobody waits
    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            for frame in data.chunks_mut(channels) {
                let (left, right) = synth.next();
                for (i, sample) in frame.iter_mut().enumerate() {
                    *sample = T::from_sample(match (channels, i) {
                        (1, _) => (left + right) / 2.0,
                        (_, 0) => left,
                        (_, 1) => right,
                        _ => 0.0,
                    });
                }
            }
        },
        move |error| {
            eprintln!("audio: {error}");
            let gone = [ErrorKind::StreamInvalidated, ErrorKind::DeviceNotAvailable];
            if gone.contains(&error.kind()) {
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )?;
    Ok(stream)
}
