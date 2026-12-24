use crate::biome::Biome;
use crate::biome::blend;
use crate::camera::View;
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::random::salted;
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::shapes::Model;
use crate::surface::BOARDS;
use crate::triangles::Screen;
use crate::vec3::{Basis, Vec3, vec3};
use crate::walls::Wall;

/// distance between poles, in meters
const SPACING: f32 = 26.0;
/// where the first one is, so none of them is in front of a sight, in meters
const FIRST: f32 = 6.5;
/// from the middle of the road, in meters
const AWAY: f32 = 5.6;
const HEIGHT: f32 = 7.4;
/// how many are drawn to each side
const COUNT: i32 = 5;
const WOOD: u32 = BOARDS | 0x00443430;
const WIRE: u32 = 0x00141018;

/// wooden poles joined by wires, the red land is full of them
pub struct Poles {
    model: Model,
}

impl Poles {
    pub fn new() -> Poles {
        let mut model = Model::default();
        model.stick(
            Vec3::default(),
            vec3(0.0, HEIGHT, 0.0),
            (0.14, 0.09),
            7,
            WOOD,
        );
        for (y, wide) in [(6.9, 1.1), (6.1, 0.8)] {
            model.soft_block(vec3(0.0, y, 0.08), vec3(wide * 2.0, 0.12, 0.1), 0.02, WOOD);
            for side in [-1.0, 1.0] {
                let cup = [(0.05, 0.0), (0.03, 0.05), (0.06, 0.07), (0.0, 0.13)];
                model.turned(
                    vec3(side * (wide - 0.1), y + 0.12, 0.08),
                    &cup,
                    6,
                    0x00747080,
                );
                model.stick(
                    vec3(side * wide * 0.6, y, 0.05),
                    vec3(0.0, y - 0.55, 0.05),
                    (0.025, 0.025),
                    4,
                    0x00302C38,
                );
            }
        }
        Poles { model }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View) {
        let nearest = closest(view.eye.z);
        for index in nearest - COUNT..=nearest + COUNT {
            let Some((at, turn)) = pole(index) else {
                continue;
            };
            screen.model(view, &self.model.triangles, at, &turn);

            // the wires hang to the next one
            let Some((next, next_turn)) = pole(index + 1) else {
                continue;
            };
            for (x, y) in [(-1.0, 7.1), (1.0, 7.1), (-0.7, 6.3), (0.7, 6.3)] {
                let tie = vec3(x, y, 0.08);
                let (from, to) = (at + turn.apply(tie), next + next_turn.apply(tie));
                let sag = 0.7 + salted(index, 215) * 0.6;
                let point = |t: f32| from.lerp(to, t) - vec3(0.0, sag * 4.0 * t * (1.0 - t), 0.0);
                let mut wire = Model::default();
                for i in 0..6 {
                    let (a, b) = (point(i as f32 / 6.0), point((i + 1) as f32 / 6.0));
                    // thinner than a pixel it would be dashed
                    let thick = |p: Vec3| ((p - view.eye).length() * 0.6 / screen.focal).max(0.012);
                    wire.stick(a, b, (thick(a), thick(b)), 3, WIRE);
                }
                let still = Basis::new(0.0, 0.0);
                screen.model(view, &wire.triangles, Vec3::default(), &still);
            }
        }
    }
}

/// push a circle out of the poles, true if it touches one
pub fn stay_out(x: &mut f32, z: &mut f32, radius: f32) -> bool {
    match pole(closest(*z)) {
        Some((at, _)) => Wall::new(at, 0.24, 0.24).stay_out(x, z, radius),
        None => false,
    }
}

/// number of the closest pole
fn closest(z: f32) -> i32 {
    ((z - FIRST) / SPACING).round() as i32
}

/// where a pole is and how it leans, if it exists
fn pole(index: i32) -> Option<(Vec3, Basis)> {
    let z = index as f32 * SPACING + FIRST;
    let wires = blend(z).mix(|land| (land == Biome::Wires) as i32 as f32);
    let place = STRETCH * PLACE_EVERY as f32;
    let to_place = (z - (z / place).round() * place).abs();
    if wires < 0.5 || to_place < 25.0 {
        return None;
    }
    let x = road_center(z) + AWAY;
    let lean = (salted(index, 216) - 0.5) * 0.35 * strangeness(z);
    let mut turn = Basis::new((salted(index, 217) - 0.5) * 0.3, lean);
    turn.right.y += lean * 0.5;
    Some((vec3(x, ground_height(x, z) - 0.1, z), turn))
}
