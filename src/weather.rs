use crate::biome::{Biome, blend};
use crate::camera::View;
use crate::random::salted;
use crate::shapes::Model;
use crate::triangles::Screen;
use crate::vec3::{Basis, Vec3, vec3};

/// things in the air at once, in the land that has the most
const MOST: i32 = 420;
/// they live in a box around the eyes, this long on each side, in meters
const BOX: f32 = 26.0;
const HIGH: f32 = 11.0;
/// closer than this they would be inside the car, in meters
const CLOSE: f32 = 2.4;

/// what falls in a land: how much of it, from 0 to 1, its speed, its size and its color
fn falling(land: Biome) -> Option<(f32, f32, f32, u32)> {
    match land {
        Biome::Frost => Some((1.0, 1.1, 0.028, 0x00E8E8F4)),
        Biome::Ash => Some((0.4, 0.45, 0.024, 0x00585058)),
        // petals, they go up
        Biome::Bloom => Some((0.3, -0.3, 0.034, 0x00D868A8)),
        _ => None,
    }
}

/// nothing is stored: each flake repeats its fall forever, and the box moves with the eyes.
/// covered says where there is a roof
pub fn draw(screen: &mut Screen, view: &View, time: f32, covered: impl Fn(f32, f32) -> bool) {
    let blend = blend(view.eye.z);
    for land in [Biome::Frost, Biome::Ash, Biome::Bloom] {
        let Some((many, speed, size, color)) = falling(land) else {
            continue;
        };
        let amount = blend.mix(|other| (other == land) as i32 as f32);
        let count = (MOST as f32 * many * amount) as i32;
        let mut flakes = Model::default();
        for i in 0..count {
            let random = |salt| salted(i, salt);
            let own = random(920) * std::f32::consts::TAU;
            let wind = vec3(
                time * 0.5 + (time * 0.9 + own).sin() * 0.5,
                -time * speed * (0.7 + 0.6 * random(921)),
                (time * 0.7 + own * 2.0).cos() * 0.5,
            );
            // the closest copy of the flake to the eyes
            let wrap = |at: f32, eye: f32, size: f32| (at - eye).rem_euclid(size) - size / 2.0;
            let gap = vec3(
                wrap(random(922) * BOX + wind.x, view.eye.x, BOX),
                wrap(random(923) * HIGH + wind.y, view.eye.y, HIGH) + 2.0,
                wrap(random(924) * BOX + wind.z, view.eye.z, BOX),
            );
            if gap.length() < CLOSE || gap.dot(view.basis.forward) < 0.0 {
                continue;
            }
            let at = view.eye + gap;
            if covered(at.x, at.z) {
                continue;
            }
            // far away they would be smaller than a pixel, and they would blink
            let size = size.max(gap.length() * 0.0052);
            let (right, up) = (view.basis.right * size, view.basis.up * size);
            flakes.triangle([at - right, at + up, at + right], color);
            flakes.triangle([at - right, at + right, at - up], color);
        }
        let still = Basis::new(0.0, 0.0);
        screen.model(view, &flakes.triangles, Vec3::default(), &still);
    }
}
