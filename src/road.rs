use crate::random::salted;

pub const ROAD_HALF_WIDTH: f32 = 2.0;
/// distance between the points where the road decides where to go next, in meters
pub const STRETCH: f32 = 130.0;
/// how far the road drifts to each side, in meters
const CURVE_SIZE: f32 = 27.0;
/// how much it goes up and down, in meters
const HILL_SIZE: f32 = 5.5;
/// there is a place to stop every so many stretches
pub const PLACE_EVERY: i32 = 4;
/// part of the stretch that stays straight and flat next to a place, from 0 to 1
const STRAIGHT: f32 = 0.2;

/// the stretch a point of the trip is in, and how much of it is already done, from 0 to 1
fn stretch(z: f32) -> (i32, f32) {
    let index = (z / STRETCH).floor();
    let margin = |i: i32| {
        if i.rem_euclid(PLACE_EVERY) == 0 {
            STRAIGHT
        } else {
            0.0
        }
    };
    let index_int = index as i32;
    let (start, end) = (margin(index_int), margin(index_int + 1));
    let t = ((z / STRETCH - index - start) / (1.0 - start - end)).clamp(0.0, 1.0);

    // this curve has no slope and no bend at its ends, so the stretches join without a jerk
    (index_int, t * t * t * (t * (t * 6.0 - 15.0) + 10.0))
}

/// follow random values that change once per stretch
fn wander(z: f32, salt: i32, size: f32) -> f32 {
    let (index, t) = stretch(z);
    let value = |i| (salted(i, salt) * 2.0 - 1.0) * size;
    value(index) + (value(index + 1) - value(index)) * t
}

/// sideways position of the road center at a given point of the trip, in meters
pub fn road_center(z: f32) -> f32 {
    wander(z, 10, CURVE_SIZE)
}

/// height of the road, in meters
pub fn road_height(z: f32) -> f32 {
    wander(z, 11, HILL_SIZE)
}

/// direction of the road, in radians, 0 is straight along the trip
pub fn road_heading(z: f32) -> f32 {
    (road_center(z + 0.5) - road_center(z - 0.5)).atan()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_can_be_driven() {
        for i in -20_000..60_000 {
            let z = i as f32 * 0.25;
            assert!((road_center(z + 0.25) - road_center(z)).abs() < 0.25);
            assert!((road_height(z + 0.25) - road_height(z)).abs() < 0.07);
            // at top speed the wheel turns the car faster than the road bends
            let bend = (road_heading(z + 1.0) - road_heading(z)).abs();
            assert!(bend * 9.0 < 0.45, "too sharp at {z}: {bend}");
        }
    }

    #[test]
    fn the_road_has_real_curves() {
        let headings = (0..4000).map(|z| road_heading(z as f32).abs());
        let turning = headings.filter(|heading| *heading > 0.15).count();
        assert!(turning > 1200, "only {turning} meters of 4000");
    }

    #[test]
    fn the_road_is_straight_next_to_a_place() {
        let place = STRETCH * PLACE_EVERY as f32;
        assert_eq!(road_center(place - 20.0), road_center(place + 20.0));
        assert_eq!(road_height(place - 20.0), road_height(place + 20.0));
    }
}
