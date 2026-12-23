use crate::color::split;
use crate::mood::REAL;
use crate::random::{salted, smooth};
use crate::vec3::Vec3;

/// the lands of the trip, each one has its own colors, ground, plants, sights and music
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Biome {
    /// a wood at night, almost normal
    Woods,
    /// dry wheat that nobody has cut
    Fields,
    /// water on both sides, and something under it
    Marsh,
    /// red land full of poles and wires
    Wires,
    /// everything has already burnt
    Ash,
    /// snow that nobody has stepped on
    Frost,
    /// flowers as high as you, they only open at night
    Bloom,
}
use Biome::*;

pub const COUNT: usize = 7;
/// in the same order as above, not in the order of the trip
pub const ALL: [Biome; COUNT] = [Woods, Fields, Marsh, Wires, Ash, Frost, Bloom];

/// where each one starts, in meters, some of them behind something you have to move
const BORDERS: [(f32, Biome); 6] = [
    (780.0, Fields),
    (1265.0, Marsh),
    (1760.0, Frost),
    (2360.0, Wires),
    (3390.0, Bloom),
    (3900.0, Ash),
];
/// after this point they come back without any order, one every so many meters
const LOST_AT: f32 = 4420.0;
const LOST_SIZE: f32 = 780.0;
/// going backwards from the start there is only ash
const BACK_AT: f32 = -300.0;
/// how long it takes to go from one to the next, in meters to each side of the border
const BLEND: f32 = 28.0;

/// a point can be between two of them
#[derive(Clone, Copy)]
pub struct Blend {
    from: Biome,
    to: Biome,
    /// 0 is only the first one, 1 is only the second one
    t: f32,
}

impl Blend {
    /// a number that each one has different
    pub fn mix(&self, value: impl Fn(Biome) -> f32) -> f32 {
        let from = value(self.from);
        from + (value(self.to) - from) * self.t
    }

    pub fn color(&self, value: impl Fn(Biome) -> u32) -> Vec3 {
        split(value(self.from)).lerp(split(value(self.to)), self.t)
    }

    /// how much of each one there is, they add up to 1
    pub fn amounts(&self) -> [f32; COUNT] {
        ALL.map(|biome| self.mix(|other| (other == biome) as i32 as f32))
    }
}

pub fn blend(z: f32) -> Blend {
    let border = |at: f32, from: Biome, to: Biome| Blend {
        from,
        to,
        t: smooth((z - at) / BLEND * 0.5 + 0.5),
    };
    if z < REAL {
        return border(0.0, Woods, Woods);
    }
    if z < 0.0 {
        return border(BACK_AT, Ash, Woods);
    }
    if z > LOST_AT - BLEND {
        let lost = |i: i32| {
            if i < 0 {
                Ash
            } else {
                ALL[(salted(i, 170) * (COUNT as f32 - 0.01)) as usize]
            }
        };
        let i = ((z - LOST_AT) / LOST_SIZE + 0.5).floor();
        return border(LOST_AT + i * LOST_SIZE, lost(i as i32 - 1), lost(i as i32));
    }

    // the border that is closest
    let mut from = Woods;
    for (i, &(at, to)) in BORDERS.iter().enumerate() {
        if z < at + BLEND || i == BORDERS.len() - 1 {
            return border(at, from, to);
        }
        from = to;
    }
    border(0.0, Woods, Woods)
}

/// the one that fills most of a point
pub fn biome(z: f32) -> Biome {
    let blend = blend(z);
    if blend.t < 0.5 { blend.from } else { blend.to }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_come_in_order_and_without_jumps() {
        let mut seen = vec![Woods];
        let mut before = blend(0.0).amounts();
        for i in 0..44_000 {
            let z = i as f32 * 0.1;
            if *seen.last().unwrap() != biome(z) {
                seen.push(biome(z));
            }
            let now = blend(z).amounts();
            assert!((now.iter().sum::<f32>() - 1.0).abs() < 1e-4);
            let jump = (0..COUNT).map(|k| (now[k] - before[k]).abs()).sum::<f32>();
            assert!(jump < 0.02, "{jump} at {z}");
            before = now;
        }
        assert_eq!(seen, [Woods, Fields, Marsh, Frost, Wires, Bloom, Ash]);
        // and later there is always something
        for i in 0..20_000 {
            let z = 4400.0 + i as f32 * 0.5;
            let (a, b) = (blend(z).amounts(), blend(z + 0.1).amounts());
            assert!((0..COUNT).all(|k| (a[k] - b[k]).abs() < 0.02), "{z}");
        }
        assert_eq!((biome(-100.0), biome(-600.0)), (Woods, Ash));
    }
}
