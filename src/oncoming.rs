use crate::car::Car;
use crate::light::Light;
use crate::mood::strangeness;
use crate::random::salted;
use crate::road::STRETCH;
use crate::vec3::vec3;

/// you could meet another car every so many meters
const SPACING: f32 = STRETCH * 2.0;
/// how close it gets before it is not there anymore, in meters
const SHY: f32 = 46.0;
/// further than this the fog hides it, in meters
const VISIBLE: f32 = 170.0;

/// headlights that come towards you and never arrive
///
/// the other car is your reflection: it is as far from the meeting point as you are,
/// so it moves when you move and it waits when you wait
pub fn lights(z: f32) -> Option<[Light; 2]> {
    let index = (z / SPACING).floor() as i32;
    let meeting = (index as f32 + 0.95) * SPACING;
    if index < 1 || salted(index, 140) > 0.2 + 0.35 * strangeness(z) {
        return None;
    }
    let there = 2.0 * meeting - z;
    if !(SHY..VISIBLE).contains(&(there - z)) {
        return None;
    }

    let (at, heading) = Car::resting_on_road(there);
    let (sin, cos) = heading.sin_cos();
    Some([-0.6, 0.6].map(|side| Light {
        at: at + vec3(cos * side, 0.65, -sin * side),
        color: vec3(1.6, 1.5, 1.2),
        reach: 9.0,
        beam: None,
        haze: 1.5,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_car_never_arrives() {
        let mut seen = 0;
        for i in 0..50_000 {
            let z = i as f32 * 0.1;
            if let Some([left, _]) = lights(z) {
                assert!(left.at.z - z > SHY - 3.0);
                seen += 1;
            }
        }
        assert!(seen > 1000, "{seen}");
    }
}
