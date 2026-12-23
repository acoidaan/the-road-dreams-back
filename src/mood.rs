use crate::biome::{Biome, blend};
use crate::color::split;
use crate::vec3::Vec3;

/// how many meters it takes for the strangeness to be complete
const FULL_AT: f32 = 4400.0;
/// nothing is strange until here, in meters
const CALM: f32 = 150.0;

/// before this point the road is the real one, nothing is strange there, in meters
pub const REAL: f32 = -10_000.0;

/// how strange a point of the trip is, from 0 (almost normal) to 1
pub fn strangeness(z: f32) -> f32 {
    if z < REAL {
        return 0.0;
    }
    // nobody was supposed to go backwards
    if z < 0.0 {
        return ((-z - CALM) / 900.0).clamp(0.0, 0.45);
    }
    ((z - CALM) / (FULL_AT - CALM)).clamp(0.0, 1.0)
}

/// the colors of everything that is not an object
#[derive(Clone, Copy)]
pub struct Mood {
    pub strange: f32,
    /// the highest part of the sky
    pub top: Vec3,
    /// the sky next to the ground, the fog has this color too
    pub fog: Vec3,
    pub moon: Vec3,
    /// what can be seen without any lamp, from 0 to 1
    pub ambient: Vec3,
}

/// top of the sky, fog, moon and light without lamps of each biome
fn colors(biome: Biome) -> [u32; 4] {
    match biome {
        Biome::Woods => [0x00141030, 0x00505C2E, 0x00C8CC98, 0x005C6068],
        Biome::Fields => [0x00101C38, 0x00906420, 0x00F0D080, 0x00706048],
        Biome::Marsh => [0x00100A34, 0x00286870, 0x00B8E8D8, 0x0048607C],
        Biome::Wires => [0x002C0414, 0x00A02828, 0x00FFD8A8, 0x00643848],
        Biome::Ash => [0x00080408, 0x00A8A090, 0x00100810, 0x00504C50],
        Biome::Frost => [0x00101830, 0x008090B8, 0x00E8F0FF, 0x007C88AC],
        Biome::Bloom => [0x00140630, 0x00903078, 0x00FFC0DC, 0x00644464],
    }
}

impl Mood {
    /// the real night: dawn goes from 0 to 1, and dream is how much the eyes are closing
    pub fn real(dawn: f32, dream: f32) -> Mood {
        let night = [0x00080A1C, 0x001E2A3E, 0x00D8D8D0, 0x00485068];
        let day = [0x00304468, 0x00C08870, 0x00F0D8C0, 0x00908088];
        let asleep = colors(Biome::Wires);
        let color = |i: usize| {
            let awake = split(night[i]).lerp(split(day[i]), dawn);
            awake.lerp(split(asleep[i]), dream)
        };
        Mood {
            strange: dream,
            top: color(0),
            fog: color(1),
            moon: color(2),
            ambient: color(3) * (1.3 / 255.0),
        }
    }

    pub fn at(z: f32) -> Mood {
        let blend = blend(z);
        let color = |i: usize| blend.color(|biome| colors(biome)[i]);
        Mood {
            strange: strangeness(z),
            top: color(0),
            fog: color(1),
            moon: color(2),
            ambient: color(3) * (1.3 / 255.0),
        }
    }
}
