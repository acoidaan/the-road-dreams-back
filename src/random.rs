use std::cell::Cell;

thread_local! {
    /// the number the whole trip is born from, each thread has its own copy
    static SEED: Cell<u32> = const { Cell::new(0x5EED_1234) };
}

/// start a different trip
pub fn set_seed(seed: u32) {
    SEED.set(seed);
}

pub fn seed() -> u32 {
    SEED.get()
}

/// always the same number between 0 and 1 for the same index
pub fn hash(index: i32) -> f32 {
    mixed(index, seed())
}

fn mixed(index: i32, seed: u32) -> f32 {
    let mut x: u32 = index as u32 ^ seed;

    // stir the bits so that close indexes give unrelated numbers
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);

    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);

    x ^= x >> 16;

    x as f32 / u32::MAX as f32
}

/// another number for the same index, each salt gives an unrelated one
pub fn salted(index: i32, salt: i32) -> f32 {
    with_salt(index, salt, seed())
}

fn with_salt(index: i32, salt: i32, seed: u32) -> f32 {
    let index = index.wrapping_mul(0x2C1B_3C6D) ^ salt.wrapping_mul(0x297A_2D39);
    mixed(index, seed)
}

/// the same for a square of a grid
pub fn salted2(x: i32, z: i32, salt: i32) -> f32 {
    salted(square(x, z), salt)
}

fn square(x: i32, z: i32) -> i32 {
    x.wrapping_mul(0x0165_667B) ^ z
}

/// the whole number below. The one of the language is a slow call on processors without sse4,
/// and the game is built for all of them
pub fn floor(x: f32) -> f32 {
    let whole = x as i32 as f32;
    whole - (whole > x) as i32 as f32
}

/// go from 0 to 1 slowing down at both ends
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// random hills between 0 and 1, close points have close values
pub fn noise(x: f32, z: f32, salt: i32) -> f32 {
    let (column, row, seed) = (floor(x), floor(z), seed());
    let (tx, tz) = (smooth(x - column), smooth(z - row));
    let (column, row) = (column as i32, row as i32);
    let corner = |dx, dz| with_salt(square(column + dx, row + dz), salt, seed);

    let near = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * tx;
    let far = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * tx;
    near + (far - near) * tz
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_repeat_and_spread_evenly() {
        assert_eq!(hash(7), hash(7));
        assert_ne!(salted(7, 1), salted(7, 2));
        let average = (0..10_000).map(|i| salted(i, 3)).sum::<f32>() / 10_000.0;
        assert!((average - 0.5).abs() < 0.02, "{average}");
    }

    #[test]
    fn floor_is_the_same_as_the_slow_one() {
        for i in -9000..9000 {
            let x = i as f32 * 0.125;
            assert_eq!(floor(x), x.floor(), "{x}");
        }
    }

    #[test]
    fn noise_has_no_jumps() {
        for i in -2000..2000 {
            let x = i as f32 * 0.01;
            assert!((noise(x, 0.3, 1) - noise(x + 0.01, 0.3, 1)).abs() < 0.03);
        }
    }
}
