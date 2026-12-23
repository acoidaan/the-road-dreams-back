use crate::synth::{Shared, Synth};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::error::Error;
use std::sync::Arc;

/// start playing, the sound lasts as long as the stream is kept
pub fn start(shared: Arc<Shared>) -> Result<Stream, Box<dyn Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("there is no audio output")?;
    let config = device.default_output_config()?;
    let format = config.sample_format();
    let config: StreamConfig = config.into();

    let stream = match format {
        SampleFormat::I16 => open::<i16>(&device, config, shared)?,
        SampleFormat::I32 => open::<i32>(&device, config, shared)?,
        // most systems use this one or convert it on their own
        _ => open::<f32>(&device, config, shared)?,
    };
    stream.play()?;
    Ok(stream)
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    shared: Arc<Shared>,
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
        |error| eprintln!("audio: {error}"),
        None,
    )?;
    Ok(stream)
}
