use crate::camera::View;
use crate::labels::{self, Label};
use crate::shapes::Model;
use crate::triangles::{GLOW, PAINT, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use std::f32::consts::PI;
use std::sync::OnceLock;

// what they sell on the islands, and the dinosaur that sells it. The drawings are in labels.rs,
// here they get a body. Each piece stands on y = 0 and looks to +z

const RED: u32 = 0x00A01818;
const PURPLE: u32 = 0x00641070;
const WHITE: u32 = 0x00F0ECE4;
const STEEL: u32 = 0x00585460;
pub const GREEN: u32 = 0x00187048;
pub const GOLD: u32 = 0x00F0C030;

/// smaller than this on the screen nobody knows what it is, in pixels
const TINY: f32 = 2.0;

#[derive(Clone, Copy)]
pub enum Print {
    Munchitos,
    Ambrosias,
    Ambrosia,
    Clipper,
    /// the one in the fridge, with the light behind
    ColdClipper,
    Dino,
    Name,
}

const PRINTS: [Print; 7] = [
    Print::Munchitos,
    Print::Ambrosias,
    Print::Ambrosia,
    Print::Clipper,
    Print::ColdClipper,
    Print::Dino,
    Print::Name,
];

static LABELS: [OnceLock<Label>; PRINTS.len()] = [const { OnceLock::new() }; PRINTS.len()];

impl Print {
    fn label(self) -> &'static Label {
        LABELS[self as usize].get_or_init(|| match self {
            Print::Munchitos => labels::munchitos(),
            Print::Ambrosias => labels::ambrosias(),
            Print::Ambrosia => labels::ambrosia(),
            Print::Clipper => labels::clipper(),
            Print::ColdClipper => labels::clipper().lit(1.0),
            Print::Dino => labels::dino().lit(1.15),
            Print::Name => labels::hiperdino().lit(1.0),
        })
    }
}

/// they take longer than people, so it is also done before anyone sees a shop
pub fn print_everything() {
    for print in PRINTS {
        std::thread::spawn(move || print.label());
    }
}

/// a flat drawing on something
#[derive(Clone, Copy)]
pub struct Picture {
    print: Print,
    /// middle of its bottom
    at: Vec3,
    /// as long as what one meter of the drawing takes
    basis: Basis,
    /// something round looks the same from every side
    round: bool,
}

impl Picture {
    pub fn moved(&self, at: Vec3, basis: &Basis) -> Picture {
        Picture {
            at: at + basis.apply(self.at),
            basis: basis.turn(&self.basis),
            ..*self
        }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View) {
        let gap = view.eye - self.at;
        let size = self.basis.up.length();
        let dots = screen.focal / gap.length().max(0.1);
        let label = self.print.label();
        let high = size * label.high();
        // beside the eyes it would be looked for in the whole screen
        if dots * high < TINY || !screen.sees(view, self.at, high * 2.2) {
            return;
        }
        let basis = if self.round {
            let turn = Basis::new(gap.x.atan2(gap.z), 0.0);
            Basis {
                right: -turn.right * size,
                up: UP * size,
                forward: turn.forward,
            }
        } else if gap.dot(self.basis.forward) > 0.0 {
            self.basis
        } else {
            return;
        };
        screen.sprite(view, label.seen_with(dots * size), self.at, &basis);
    }
}

/// a point as you see it from the front, x goes to your right
fn seen(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(-x, y, z)
}

fn print(m: &mut Model, print: Print, at: Vec3, size: f32) {
    m.pictures.push(Picture {
        print,
        at,
        basis: Basis {
            right: seen(size, 0.0, 0.0),
            up: UP * size,
            forward: vec3(0.0, 0.0, 1.0),
        },
        round: false,
    });
}

/// a bag full of crisps and air
pub fn munchitos() -> Model {
    let mut m = Model::default();
    let deep = 0.022;
    let (columns, rows) = (2, 4);
    let point = |i: i32, j: i32, side: f32| {
        let x = i as f32 / columns as f32 * 2.0 - 1.0;
        let y = j as f32 / rows as f32;
        let puff = deep * (1.0 - x.powi(4)) * (y * PI).sin().max(0.0).sqrt();
        let half = 0.084 * (1.0 - 0.13 * (y * PI).sin());
        let at = seen(x * half, 0.002 + y * 0.294, side * (puff + 0.001));
        let normal = seen(x.powi(3) * 1.6, (y - 0.5).powi(3) * 7.0, side);
        (at, normal.normalized())
    };
    for side in [-1.0, 1.0] {
        for i in 0..columns {
            for j in 0..rows {
                let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                m.round_quad(corners.map(|(i, j)| point(i, j, side)), PAINT | RED);
            }
        }
    }
    print(&mut m, Print::Munchitos, seen(0.0, 0.0, deep + 0.003), 1.0);
    m
}

/// a box of bars, with its name on the front and on the back
pub fn ambrosias() -> Model {
    let mut m = Model::default();
    m.block(Vec3::default(), vec3(0.245, 0.129, 0.08), PAINT | PURPLE);
    print(&mut m, Print::Ambrosias, seen(0.0, 0.0, 0.042), 1.0);
    m
}

/// one of them, lying on something. Somebody has already tried it
pub fn ambrosia() -> Model {
    let mut m = Model::default();
    m.block(seen(-0.012, 0.0, 0.0), vec3(0.12, 0.016, 0.034), PURPLE);
    print(&mut m, Print::Ambrosia, vec3(0.0, 0.018, 0.022), 1.0);
    let basis = &mut m.pictures[0].basis;
    (basis.up, basis.forward) = (vec3(0.0, 0.0, -1.0), UP);
    m
}

/// strawberry, the only flavour that there is in a dream. Cold is for the ones in the fridge
pub fn clipper(cold: bool) -> Model {
    let mut m = Model::default();
    let one = if cold {
        Print::ColdClipper
    } else {
        Print::Clipper
    };
    print(&mut m, one, Vec3::default(), 1.0);
    m.pictures[0].round = true;
    m
}

/// a dinosaur cut out of a sheet of metal, high is in meters
pub fn dino(high: f32) -> Model {
    let mut m = Model::default();
    print(&mut m, Print::Dino, Vec3::default(), high);
    // what keeps it standing
    for x in [-0.12, 0.16] {
        let top = seen(x * high, high * 0.5, -0.03);
        m.stick(seen(x * high, 0.0, -0.03), top, (0.03, 0.03), 5, STEEL);
        m.stick(seen(x * high, 0.0, -0.8), top, (0.03, 0.03), 5, STEEL);
    }
    m
}

/// the name of the shop on white panels, over a yellow line. High is the one of the letters
pub fn name(high: f32) -> Model {
    let mut m = Model::default();
    let long = high * 4.7;
    m.block(
        seen(0.0, -0.08 * high, -0.04),
        vec3(long, high * 1.12, 0.06),
        GLOW | 0x00DCD8CC,
    );
    m.block(
        seen(0.0, -0.08 * high, -0.005),
        vec3(long, high * 0.13, 0.02),
        GLOW | 0x00E8B030,
    );
    print(&mut m, Print::Name, seen(0.0, 0.0, 0.02), high);
    m
}

/// a shelf only for them
pub fn stand() -> Model {
    let mut m = Model::default();
    let still = Basis::new(0.0, 0.0);
    m.block(seen(0.0, 0.0, 0.0), vec3(1.24, 0.12, 0.42), PAINT | GREEN);
    m.block(seen(0.0, 0.0, -0.2), vec3(1.24, 1.72, 0.03), WHITE);
    for x in [-0.61, 0.61] {
        m.block(seen(x, 0.0, 0.0), vec3(0.03, 1.4, 0.42), PAINT | GREEN);
    }
    for (row, y) in [0.14, 0.62, 1.0].into_iter().enumerate() {
        if row > 0 {
            m.block(seen(0.0, y - 0.025, 0.0), vec3(1.2, 0.025, 0.4), 0x00A8A8A0);
        }
        m.block(seen(0.0, y - 0.03, 0.205), vec3(1.2, 0.045, 0.012), GOLD);
    }
    for i in 0..6 {
        let x = -0.475 + i as f32 * 0.19;
        for z in [-0.08, 0.08] {
            m.add(&munchitos(), seen(x, 0.62, z), &still);
        }
    }
    for i in 0..4 {
        let x = -0.435 + i as f32 * 0.29;
        for k in 0..2 {
            m.add(&ambrosias(), seen(x, 1.0 + k as f32 * 0.132, 0.1), &still);
        }
    }
    for i in 0..12 {
        for z in [-0.06, 0.08] {
            m.add(
                &clipper(false),
                seen(-0.52 + i as f32 * 0.094, 0.14, z),
                &still,
            );
        }
    }
    m.add(&name(0.24), seen(0.0, 1.46, -0.14), &still);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_print_can_be_seen_from_near_and_far() {
        for print in PRINTS {
            let label = print.label();
            for sprite in &label.sizes {
                let inked = sprite.pixels.iter().filter(|&&pixel| pixel != 0).count();
                assert!(inked * 5 > sprite.pixels.len());
            }
            let (near, far) = (label.seen_with(1e6), label.seen_with(0.1));
            assert!(near.height > far.height * 8);
            // they all take the same room
            assert!((near.edges()[3] / far.edges()[3] - 1.0).abs() < 0.01);
        }
    }

    #[test]
    fn a_picture_goes_with_its_model() {
        let mut shop = Model::default();
        shop.add(&ambrosias(), vec3(3.0, 1.0, 2.0), &Basis::new(PI, 0.0));
        let picture = shop.pictures[0];
        // turned around, its front looks the other way
        assert!((picture.at - vec3(3.0, 1.0, 1.958)).length() < 1e-4);
        assert!(picture.basis.forward.z < -0.99);
    }
}
