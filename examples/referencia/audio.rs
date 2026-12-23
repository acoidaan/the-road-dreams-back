use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::f32::consts::TAU;

/// Dos graves casi iguales: al desafinarse entre sí, el sonido late.
struct Drone {
    rate: f32,
    phases: [f32; 2],
}

impl Drone {
    fn next(&mut self) -> f32 {
        let mut out = 0.0;
        for (phase, hz) in self.phases.iter_mut().zip([55.0, 55.3]) {
            *phase = (*phase + hz / self.rate).fract();
            let x = *phase * TAU;
            out += x.sin() + 0.3 * (x * 2.0).sin();
        }
        out * 0.06
    }
}

pub fn start() -> Result<cpal::Stream, Box<dyn std::error::Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no hay salida de audio")?;
    let config: cpal::StreamConfig = device.default_output_config()?.into();
    let channels = config.channels as usize;
    let mut drone = Drone {
        rate: config.sample_rate as f32,
        phases: [0.0; 2],
    };

    // Este bloque corre en el hilo de audio: aquí no se reserva memoria ni se espera a nadie.
    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for frame in data.chunks_mut(channels) {
                frame.fill(drone.next());
            }
        },
        |e| eprintln!("audio: {e}"),
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drone_suena_sin_saturar() {
        let mut drone = Drone {
            rate: 48_000.0,
            phases: [0.0; 2],
        };
        let peak = (0..480_000).map(|_| drone.next().abs()).fold(0.0, f32::max);
        assert!((0.05..0.5).contains(&peak), "pico: {peak}");
    }
}
