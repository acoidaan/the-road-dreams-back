use crate::camera::View;
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::random::hash;
use crate::road::{PLACE_EVERY, ROAD_HALF_WIDTH, STRETCH, road_center};
use crate::shapes::Model;
use crate::triangles::Screen;
use crate::vec3::{Basis, Vec3, vec3};
use crate::walls::Wall;

/// distance between one post and the next, in meters
const SPACING: f32 = 10.0;
/// how many posts are drawn ahead, and the same behind
const COUNT: i32 = 11;
/// from the edge of the road to the post, in meters
const GAP: f32 = 0.8;
const POST_HEIGHT: f32 = 1.1;
const POST_WIDTH: f32 = 0.14;
/// the shiny band near the top, from its bottom to its top, in meters
const BAND: (f32, f32) = (0.8, 0.95);
const POST: u32 = 0x006E6A78;
const SHINE: u32 = 0x00F6DC96;
/// how many posts are missing at the start and at the end, from 0 (none) to 1 (all)
const MISSING: (f32, f32) = (0.12, 0.6);

pub struct Posts {
    model: Model,
    /// the ones the car has knocked down: number, side, and direction they fell in
    fallen: Vec<(i32, i32, f32)>,
}

impl Posts {
    pub fn new() -> Posts {
        let mut model = Model::default();
        let size = |height| vec3(POST_WIDTH, height, POST_WIDTH);
        model.block(vec3(0.0, 0.0, 0.0), size(POST_HEIGHT), POST);
        let band = size(BAND.1 - BAND.0) + vec3(0.02, 0.0, 0.02);
        model.block(vec3(0.0, BAND.0, 0.0), band, SHINE);
        Posts {
            model,
            fallen: Vec::new(),
        }
    }

    /// draw the posts on both sides of the road around the eyes
    pub fn draw(&self, screen: &mut Screen, view: &View) {
        let nearest = post_at(view.eye.z);

        // posts are not stored anywhere, their number says where they are
        for index in nearest - COUNT..=nearest + COUNT {
            if is_missing(index) {
                continue;
            }

            for side in [-1, 1] {
                let at = foot(index, side);
                let fallen = self.fallen.iter().find(|f| (f.0, f.1) == (index, side));
                let turn = match fallen {
                    Some(&(_, _, heading)) => Basis::new(heading, -1.45),
                    // the old ones are not straight anymore
                    None => {
                        let lean = hash(index * 2 + side + 9000) - 0.5;
                        Basis::new(0.0, lean * 0.5 * strangeness(at.z))
                    }
                };
                screen.model(view, &self.model.triangles, at, &turn);
            }
        }
    }

    /// the standing posts around a point of the trip
    fn standing(&self, z: f32) -> impl Iterator<Item = (i32, i32, Vec3)> {
        let nearest = post_at(z);
        (nearest - 1..=nearest + 1)
            .filter(|&index| !is_missing(index))
            .flat_map(|index| [-1, 1].map(|side| (index, side, foot(index, side))))
            .filter(|post| !self.fallen.iter().any(|f| (f.0, f.1) == (post.0, post.1)))
    }

    /// push someone on foot out of the posts
    pub fn stay_out(&self, x: &mut f32, z: &mut f32, radius: f32) {
        for (_, _, at) in self.standing(*z) {
            Wall::new(at, POST_WIDTH, POST_WIDTH).stay_out(x, z, radius);
        }
    }

    /// the car knocks down what it touches, true if there was something
    pub fn knock(&mut self, (x, z): (f32, f32), radius: f32, heading: f32) -> bool {
        let hit: Vec<_> = self
            .standing(z)
            .filter(|(_, _, at)| (at.x - x).hypot(at.z - z) < radius)
            .map(|(index, side, _)| (index, side, heading))
            .collect();
        self.fallen.extend(&hit);
        !hit.is_empty()
    }
}

/// where a post touches the ground
fn foot(index: i32, side: i32) -> Vec3 {
    let z = index as f32 * SPACING;
    let x = road_center(z) + side as f32 * (ROAD_HALF_WIDTH + GAP);
    vec3(x, ground_height(x, z), z)
}

/// number of the last post before a point of the trip
pub fn post_at(z: f32) -> i32 {
    (z / SPACING).floor() as i32
}

/// some posts are missing, always the same ones, the music rests there
pub fn is_missing(index: i32) -> bool {
    // the way into the places is clear
    let place = STRETCH * PLACE_EVERY as f32;
    let z = index as f32 * SPACING;
    if (z - (z / place).round() * place).abs() < 15.0 {
        return true;
    }
    let strange = strangeness(index as f32 * SPACING);
    hash(index) < MISSING.0 + (MISSING.1 - MISSING.0) * strange
}
