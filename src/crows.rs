use crate::biome::{Biome, biome};
use crate::camera::View;
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::random::salted;
use crate::road::road_center;
use crate::scarecrows::Scarecrows;
use crate::shapes::{Model, Slice};
use crate::triangles::Screen;
use crate::vec3::{Basis, UP, Vec3, vec3};
use std::f32::consts::TAU;

/// there can be some crows in each piece of road, this is how long it is in meters
const SPACING: f32 = 34.0;
/// further than this they are not built, in meters
const VISIBLE: f32 = 90.0;
/// they fly away when something comes closer than this, in meters
const SCARED: f32 = 13.0;
/// seconds until they are lost in the sky
const FLIGHT: f32 = 7.0;
/// from here on some of them forget how to fall
const FROZEN: f32 = 0.5;

const BLACK: u32 = 0x00181620;
const BEAK: u32 = 0x00302C34;
const EYE: u32 = 0x00B0A898;

struct Crow {
    at: Vec3,
    heading: f32,
    /// seconds flying, below 0 it still has to notice
    flying: Option<f32>,
    /// stopped in the middle of the air
    frozen: bool,
    /// each one moves at its own time
    phase: f32,
}

struct Flock {
    index: i32,
    crows: Vec<Crow>,
}

pub struct Crows {
    near: Vec<Flock>,
    /// body, body with the wings closed, and one wing
    body: Model,
    folded: Model,
    wing: Model,
}

impl Crows {
    pub fn new() -> Crows {
        let mut folded = body();
        for side in [-1.0, 1.0] {
            let wing = [
                Slice {
                    at: vec3(side * 0.055, 0.16, 0.08),
                    half: (0.012, 0.03),
                },
                Slice {
                    at: vec3(side * 0.068, 0.15, -0.04),
                    half: (0.014, 0.05),
                },
                Slice {
                    at: vec3(side * 0.03, 0.12, -0.24),
                    half: (0.008, 0.012),
                },
            ];
            folded.body(&wing, UP, 0.2, 6, BLACK);
        }
        for side in [-0.025, 0.025] {
            folded.stick(
                vec3(side, 0.08, 0.0),
                vec3(side, 0.0, 0.02),
                (0.006, 0.006),
                3,
                BEAK,
            );
        }
        Crows {
            near: Vec::new(),
            body: body(),
            folded,
            wing: wing(),
        }
    }

    /// true when one of them starts to fly
    pub fn update(&mut self, view: &View, scarecrows: &Scarecrows, dt: f32) -> bool {
        let z = view.eye.z;
        let first = ((z - VISIBLE) / SPACING).ceil() as i32;
        let last = ((z + VISIBLE) / SPACING).floor() as i32;
        self.near.retain(|one| (first..=last).contains(&one.index));
        for index in first..=last {
            if !self.near.iter().any(|one| one.index == index) {
                self.near.push(flock(index, scarecrows));
            }
        }

        let mut noise = false;
        for crow in self.near.iter_mut().flat_map(|flock| &mut flock.crows) {
            let gap = crow.at - view.eye;
            match &mut crow.flying {
                Some(time) => {
                    let before = *time;
                    *time += dt;
                    noise |= before < 0.0 && *time >= 0.0;
                }
                // the first one warns the others
                None if gap.length() < SCARED && !crow.frozen => {
                    crow.flying = Some(-0.05 - crow.phase * 0.7);
                    // away from you
                    crow.heading = gap.x.atan2(gap.z) + (crow.phase - 0.5) * 1.4;
                }
                None => {}
            }
        }
        for flock in &mut self.near {
            flock
                .crows
                .retain(|crow| crow.flying.is_none_or(|time| time < FLIGHT));
        }
        noise
    }

    pub fn draw(&self, screen: &mut Screen, view: &View, time: f32) {
        for crow in self.near.iter().flat_map(|flock| &flock.crows) {
            let air = crow.flying.filter(|&time| time > 0.0);
            if air.is_none() && !crow.frozen {
                // they look at one side and the other, and sometimes at the ground
                let beat = ((time + crow.phase * 9.0) * 0.8).floor() as i32;
                let turn = (salted(beat, 350) - 0.5) * 0.9;
                let nod = if salted(beat, 351) < 0.3 { -0.6 } else { 0.0 };
                let turn = Basis::new(crow.heading + turn, nod);
                screen.model(view, &self.folded.triangles, crow.at, &turn);
                continue;
            }
            let air = air.unwrap_or(0.0);
            let turn = Basis::new(crow.heading, 0.35);
            let flat = vec3(turn.forward.x, 0.0, turn.forward.z);
            let up = air * 1.9 + air * air * 0.12;
            let at = crow.at + flat * (air * (2.5 + air)) + UP * up;
            // the ones that are frozen have the wings open forever
            let beat = if crow.frozen {
                0.5
            } else {
                (air * 24.0 + crow.phase * 6.0).sin() * 0.95 + 0.15
            };
            screen.model(view, &self.body.triangles, at, &turn);
            for side in [-1.0, 1.0] {
                let (sin, cos) = beat.sin_cos();
                let wing = Basis {
                    right: turn.right * (side * cos) + turn.up * sin,
                    up: turn.up * cos - turn.right * (side * sin),
                    forward: turn.forward,
                };
                let shoulder = at + turn.apply(vec3(side * 0.04, 0.15, 0.03));
                screen.model(view, &self.wing.triangles, shoulder, &wing);
            }
        }
    }
}

/// some crows that live together
fn flock(index: i32, scarecrows: &Scarecrows) -> Flock {
    let random = |salt| salted(index, salt);
    let z = (index as f32 + random(352) * 0.5) * SPACING;
    let strange = strangeness(z);
    let chance = match biome(z) {
        Biome::Fields => 0.8,
        Biome::Ash => 0.5,
        Biome::Wires => 0.35,
        Biome::Marsh => 0.25,
        Biome::Woods => 0.2,
        Biome::Frost => 0.3,
        Biome::Bloom => 0.1,
    };
    if random(353) > chance {
        return Flock {
            index,
            crows: Vec::new(),
        };
    }

    let count = 2 + (random(354) * 5.0) as i32;
    let side = if random(355) < 0.5 { -1.0 } else { 1.0 };
    let frozen = strange > FROZEN && random(356) < 0.5;
    let mut crows: Vec<Crow> = (0..count)
        .map(|i| {
            let own = |salt| salted(index * 16 + i, salt);
            let z = z + (own(357) - 0.5) * 4.5;
            // near the road, some of them are eating on it
            let x = road_center(z) + side * (1.2 + own(358) * 3.4);
            let high = if frozen { 1.2 + own(359) * 3.5 } else { 0.0 };
            Crow {
                at: vec3(x, ground_height(x, z) + high, z),
                heading: own(360) * TAU,
                flying: None,
                frozen,
                phase: own(361),
            }
        })
        .collect();

    // nobody is afraid of a scarecrow
    let near = |at: Vec3| (at.z - (index as f32 + 0.5) * SPACING).abs() < SPACING / 2.0;
    for one in scarecrows.near.iter().filter(|one| near(one.at)) {
        crows.push(Crow {
            at: one.at + UP * (1.92 * one.size),
            heading: random(362) * TAU,
            flying: None,
            frozen: false,
            phase: random(363),
        });
    }
    Flock { index, crows }
}

fn body() -> Model {
    let mut model = Model::default();
    let slices = [
        (-0.27, 0.115, 0.03, 0.006),
        (-0.16, 0.125, 0.026, 0.014),
        (-0.06, 0.135, 0.05, 0.05),
        (0.04, 0.155, 0.055, 0.058),
        (0.11, 0.185, 0.036, 0.04),
    ]
    .map(|(z, y, wide, high)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, high),
    });
    model.body(&slices, UP, 0.0, 8, BLACK);
    model.ball(vec3(0.0, 0.215, 0.135), vec3(0.034, 0.036, 0.042), 6, BLACK);
    model.stick(
        vec3(0.0, 0.212, 0.165),
        vec3(0.0, 0.198, 0.235),
        (0.014, 0.002),
        5,
        BEAK,
    );
    for side in [-1.0, 1.0] {
        let at = vec3(side * 0.03, 0.225, 0.15);
        model.ball(at, vec3(0.006, 0.006, 0.006), 3, EYE);
    }
    model
}

/// one wing that goes to +x, with its feathers separated at the end
fn wing() -> Model {
    let mut model = Model::default();
    let p = |x: f32, z: f32| vec3(x, 0.0, z);
    model.quad(
        [p(0.0, 0.07), p(0.0, -0.1), p(0.22, -0.12), p(0.2, 0.09)],
        BLACK,
    );
    for i in 0..5 {
        let k = i as f32 / 5.0;
        let root = p(0.2, 0.09 - k * 0.19);
        let next = p(0.2, 0.09 - (k + 0.2) * 0.19);
        let tip = p(0.46 - k * 0.1, 0.08 - k * 0.3);
        model.triangle([root, next, tip], BLACK);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_fly_away_and_do_not_come_back() {
        let mut crows = Crows::new();
        let scarecrows = Scarecrows::new(false);
        let mut view = View {
            eye: vec3(0.0, 1.2, 0.0),
            basis: Basis::new(0.0, 0.0),
            bend: 0.0,
        };
        let mut flights = 0;
        for i in 0..3000 {
            let z = 800.0 + i as f32 * 0.15;
            view.eye = vec3(road_center(z), 1.2, z);
            flights += crows.update(&view, &scarecrows, 1.0 / 30.0) as i32;
            let here = crows.near.iter().flat_map(|flock| &flock.crows);
            let sitting = here.filter(|crow| crow.flying.is_none() && !crow.frozen);
            for crow in sitting {
                assert!((crow.at - view.eye).length() > 1.0);
            }
        }
        assert!(flights > 3);
    }
}
