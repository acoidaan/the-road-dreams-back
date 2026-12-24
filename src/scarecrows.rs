use crate::barriers;
use crate::biome::{Biome, biome};
use crate::camera::View;
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::oddities;
use crate::random::salted;
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::shapes::Model;
use crate::triangles::Screen;
use crate::vec3::{Basis, UP, Vec3, vec3};
use crate::walls::{Wall, row};

/// there can be one in each piece of field, this is how long it is in meters
const SPACING: f32 = 21.0;
/// further than this the fog hides them, in meters
const VISIBLE: f32 = 95.0;
/// how much they come closer each time you stop looking, in meters
const STEP: f32 = 2.6;
/// they never leave the wheat
const EDGE: f32 = 4.6;
/// and they leave some air between you and them
const CLOSEST: f32 = 3.2;

pub struct Scarecrow {
    index: i32,
    pub at: Vec3,
    /// where its face looks, it only changes when nobody sees it
    heading: f32,
    /// compared with a normal one
    pub size: f32,
    /// which of the models it is
    model: usize,
    /// this one doesn't stay in its place
    walks: bool,
    seen: bool,
}

/// the color of their coats, the last one wears yours
const COATS: [u32; 4] = [0x00503C38, 0x00404858, 0x00685840, 0x00586450];

pub struct Scarecrows {
    pub near: Vec<Scarecrow>,
    models: Vec<Model>,
    /// some of them have your clothes, and your face
    pub yours: bool,
}

impl Scarecrows {
    pub fn new(yours: bool) -> Scarecrows {
        let last = COATS.len() - 1;
        let model = |(i, &coat): (usize, &u32)| oddities::scarecrow(coat, i == last);
        Scarecrows {
            near: Vec::new(),
            models: COATS.iter().enumerate().map(model).collect(),
            yours,
        }
    }

    pub fn update(&mut self, view: &View) {
        let z = view.eye.z;
        let first = ((z - VISIBLE) / SPACING).ceil() as i32;
        let last = ((z + VISIBLE) / SPACING).floor() as i32;
        self.near.retain(|one| (first..=last).contains(&one.index));
        for index in first..=last {
            if !self.near.iter().any(|one| one.index == index) {
                let mut one = scarecrow(index);
                if let Some(one) = &mut one
                    && self.yours
                    && salted(index, 347) < 0.4
                {
                    one.model = COATS.len() - 1;
                }
                self.near.extend(one);
            }
        }

        for one in &mut self.near {
            let gap = one.at - view.eye;
            let visible = gap.normalized().dot(view.basis.forward) > 0.35;
            if one.seen && !visible && one.walks {
                one.step(view.eye);
            }
            one.seen = visible;
        }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View) {
        for one in &self.near {
            let turn = Basis::new(one.heading, 0.0);
            let turn = Basis {
                right: turn.right * one.size,
                up: UP * one.size,
                forward: turn.forward * one.size,
            };
            screen.model(view, &self.models[one.model], one.at, &turn);
        }
    }

    pub fn walls(&self) -> impl Iterator<Item = Wall> {
        // the arms too, they are open
        self.near.iter().flat_map(|one| {
            let arm = Basis::new(one.heading, 0.0).right * (0.8 * one.size);
            row(one.at - arm, one.at + arm, 0.2)
        })
    }
}

impl Scarecrow {
    /// a bit closer to you, but always inside the field
    fn step(&mut self, eye: Vec3) {
        let at = self.at;
        let gap = vec3(eye.x - at.x, 0.0, eye.z - at.z);
        let long = gap.length();
        // when you look again, it is looking at you
        self.heading = gap.x.atan2(gap.z);
        if long < CLOSEST + STEP {
            return;
        }
        let to = at + gap * (STEP / long);
        if (to.x - road_center(to.z)).abs() > EDGE {
            self.at = vec3(to.x, ground_height(to.x, to.z), to.z);
        }
    }
}

fn scarecrow(index: i32) -> Option<Scarecrow> {
    let random = |salt| salted(index, salt);
    let z = (index as f32 + random(340) * 0.6) * SPACING;
    let place = STRETCH * PLACE_EVERY as f32;
    let to_place = (z - (z / place).round() * place).abs();
    if biome(z) != Biome::Fields || random(341) > 0.62 || to_place < 26.0 || barriers::is_near(z) {
        return None;
    }
    let side = if random(342) < 0.5 { -1.0 } else { 1.0 };
    let x = road_center(z) + side * (6.0 + random(343) * 11.0);
    Some(Scarecrow {
        index,
        at: vec3(x, ground_height(x, z), z),
        // most of them guard the field, not the road
        heading: if random(345) < 0.6 {
            side * std::f32::consts::FRAC_PI_2 + random(405) - 0.5
        } else {
            -side * std::f32::consts::FRAC_PI_2 + random(405) - 0.5
        },
        size: 1.0 + random(344) * 0.2,
        model: (random(406) * (COATS.len() as f32 - 1.01)) as usize,
        walks: random(346) < 0.25 + strangeness(z),
        seen: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Basis;

    #[test]
    fn they_only_move_when_nobody_looks() {
        let mut field = Scarecrows::new(false);
        let z = 1100.0;
        let mut view = View {
            eye: vec3(road_center(z), 1.6, z),
            basis: Basis::new(0.0, 0.0),
            bend: 0.0,
        };
        let places =
            |field: &Scarecrows| -> Vec<Vec3> { field.near.iter().map(|one| one.at).collect() };
        field.update(&view);
        assert!(!field.near.is_empty());
        let before = places(&field);
        for _ in 0..50 {
            field.update(&view);
        }
        assert!(places(&field) == before);
        for i in 0..200 {
            view.basis = Basis::new(
                if i % 2 == 0 {
                    std::f32::consts::PI
                } else {
                    0.0
                },
                0.0,
            );
            field.update(&view);
        }
        assert!(places(&field) != before);
        for at in places(&field) {
            assert!((at.x - road_center(at.z)).abs() > EDGE);
            assert!((at.x - view.eye.x).hypot(at.z - view.eye.z) > CLOSEST);
        }
    }
}
