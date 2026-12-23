use crate::camera::View;
use crate::giants;
use crate::sprite::{Canvas, Sprite, folds, limb, outline, oval, plain, polygon, sleeve};
use crate::triangles::Screen;
use crate::vec3::{Basis, UP, Vec3};
use std::sync::OnceLock;

/// everyone who can be seen on the trip, drawn from the front and from the back
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    /// a man with a long coat and his hands in the pockets
    Coat,
    /// a woman in a nightdress, her hair hides her face
    Nightdress,
    /// suit and hat
    Hat,
    /// a yellow raincoat, there is nothing inside the hood
    Raincoat,
    /// overalls, he was fixing something
    Worker,
    /// an old woman with a scarf on her head
    Scarf,
    /// too tall, with arms that reach the knees and no face
    Long,
    /// a suit without a head
    Headless,
    /// a mouth too big
    Smile,
    /// the same clothes you are wearing
    You,
    /// the man of the toll, with his arms on the table
    Keeper,
    // from here they are giants, they don't appear with the others
    Elder,
    Mother,
    Hunger,
    /// in pyjamas, asleep, only the mirror of the car can see them
    Child,
}
use Who::*;

pub const ALL: [Who; 11] = [
    Coat, Nightdress, Hat, Raincoat, Worker, Scarf, Long, Headless, Smile, You, Keeper,
];
/// the ones that are as tall as a house, the last ones are the worst
pub const GIANTS: [Who; 3] = [Elder, Mother, Hunger];
/// how many of them, from the start of the list, look like normal people
pub const NORMAL: usize = 6;
/// everyone, with the child
const COUNT: usize = ALL.len() + GIANTS.len() + 1;
/// how tall they are drawn, in meters
pub const HEIGHT: f32 = 1.8;

const SKIN: u32 = 0x00C8A894;
const PALE: u32 = 0x00C4BCB4;
const HAIR: u32 = 0x00302420;
const SHOES: u32 = 0x00282028;
const INK: u32 = 0x000C080E;
const BONE: u32 = 0x00E8E4D8;

static DRAWINGS: [[OnceLock<Sprite>; 2]; COUNT] = [const { [const { OnceLock::new() }; 2] }; COUNT];

pub fn sprite(who: Who, back: bool) -> &'static Sprite {
    // a giant never turns its back
    let back = back && !GIANTS.contains(&who);
    DRAWINGS[who as usize][back as usize].get_or_init(|| draw(who, back))
}

/// painting takes a moment, so it is done before anyone has to be seen
pub fn paint_everyone() {
    std::thread::spawn(|| {
        for who in ALL.into_iter().chain(GIANTS).chain([Child]) {
            sprite(who, false);
            sprite(who, true);
        }
    });
}

/// someone standing somewhere
#[derive(Clone, Copy)]
pub struct Figure {
    pub who: Who,
    /// the ground between the feet
    pub at: Vec3,
    /// in meters
    pub height: f32,
    /// the point they look at, or nothing if they always look at you
    pub looking: Option<Vec3>,
}

impl Figure {
    pub fn draw(&self, screen: &mut Screen, view: &View) {
        let gap = view.eye - self.at;
        // a drawing has no sides, so it is always turned to the eyes
        let turn = Basis::new(gap.x.atan2(gap.z), 0.0);
        let back = self.looking.is_some_and(|target| {
            let way = target - self.at;
            way.x * gap.x + way.z * gap.z < 0.0
        });
        // seen from the front, their right is on the left
        let size = self.height / HEIGHT;
        let across = Basis {
            right: -turn.right * size,
            up: UP * size,
            forward: turn.forward,
        };
        screen.sprite(view, sprite(self.who, back), self.at, &across);
    }
}

/// everything is in meters, 0 is the ground between the feet
fn draw(who: Who, back: bool) -> Sprite {
    let dots = match who {
        Elder => return giants::elder(),
        Mother => return giants::mother(),
        Hunger => return giants::hunger(),
        // he is seen from very close
        Keeper | Child => 230.0,
        _ => 120.0,
    };
    let mut c = Canvas::new([-0.42, 0.42, 0.0, 1.98], dots);
    let c = &mut c;
    match who {
        Coat => {
            legs(c, 0x00484450);
            long_coat(c, 0x00605448, back);
            pocket_arms(c, 0x00605448);
            head(c, SKIN, Face::Tired, back);
            short_hair(c, back);
        }
        Nightdress => {
            for side in [-1.0, 1.0] {
                c.paint(
                    limb([(side * 0.06, 0.4, 0.045), (side * 0.065, 0.08, 0.03)]),
                    0.035,
                    PALE,
                    plain,
                );
                c.paint(oval(side * 0.075, 0.035, 0.04, 0.03), 0.03, PALE, plain);
            }
            let dress = outline([
                (0.26, -0.2, 0.22),
                (0.5, -0.185, 0.19),
                (0.9, -0.16, 0.155),
                (1.1, -0.115, 0.115),
                (1.28, -0.15, 0.15),
                (1.4, -0.145, 0.145),
                (1.47, -0.06, 0.06),
            ]);
            c.paint(dress, 0.11, 0x00B4B0A8, folds(1.5, 0.93, 240));
            // mud, it has walked a lot
            c.shade(
                outline([(0.2, -0.3, 0.3), (0.4, -0.3, 0.3), (0.55, -0.3, 0.3)]),
                0.12,
                0.55,
            );
            bare_arms(c, PALE, 1.0);
            head(c, PALE, Face::Hidden, back);
            long_hair(c, back);
        }
        Hat => {
            legs(c, 0x00403C48);
            suit(c, 0x00504C5C, back);
            hanging_arms(c, 0x00504C5C, SKIN, 1.0);
            head(c, SKIN, Face::Stern, back);
            hat(c);
        }
        Raincoat => {
            legs(c, 0x00383440);
            raincoat(c, back);
        }
        Worker => {
            worker(c, back);
            head(c, SKIN, Face::Tired, back);
            c.paint(
                outline([
                    (1.68, -0.085, 0.085),
                    (1.74, -0.084, 0.084),
                    (1.79, -0.05, 0.05),
                    (1.8, -0.01, 0.01),
                ]),
                0.05,
                0x00705040,
                plain,
            );
            if !back {
                c.paint(oval(0.0, 1.685, 0.082, 0.016), 0.02, 0x00604030, plain);
            }
        }
        Scarf => scarf(c, back),
        Long => {
            c.paint(
                outline([(0.0, -0.1, -0.02), (0.5, -0.1, -0.012), (0.95, -0.12, 0.0)]),
                0.05,
                0x002C2834,
                folds(1.4, 0.95, 243),
            );
            c.paint(
                outline([(0.0, 0.02, 0.1), (0.5, 0.012, 0.1), (0.95, 0.0, 0.12)]),
                0.05,
                0x002C2834,
                folds(1.4, 0.95, 244),
            );
            let trunk = outline([
                (0.8, -0.13, 0.13),
                (1.05, -0.105, 0.105),
                (1.32, -0.15, 0.15),
                (1.43, -0.14, 0.14),
                (1.5, -0.045, 0.045),
            ]);
            c.paint(trunk, 0.1, 0x00343040, folds(1.6, 0.9, 245));
            hanging_arms(c, 0x00343040, PALE, 1.5);
            head(c, PALE, Face::Nothing, back);
        }
        Headless => {
            legs(c, 0x00403844);
            suit(c, 0x00584850, back);
            hanging_arms(c, 0x00584850, PALE, 1.0);
            // the collar is empty, and dark inside
            c.paint(oval(0.0, 1.5, 0.062, 0.022), 0.02, 0x00B4B0A8, plain);
            c.ink(oval(0.0, 1.503, 0.048, 0.013), INK);
        }
        Smile => {
            legs(c, 0x00302834);
            long_coat(c, 0x00443038, back);
            hanging_arms(c, 0x00443038, PALE, 1.22);
            head(c, PALE, Face::Smile, back);
            hat(c);
        }
        You => {
            legs(c, 0x00485068);
            jacket(c, back);
            hanging_arms(c, 0x00586450, SKIN, 1.0);
            head(c, SKIN, Face::Asleep, back);
            short_hair(c, back);
        }
        Child => child(c, back),
        Elder | Mother | Hunger => {}
        Keeper => {
            suit(c, 0x00504C5C, back);
            head(c, SKIN, Face::Stern, back);
            hat(c);
            c.lift = 0.0;
            // the arms come forward and rest on the table
            for side in [-1.0, 1.0] {
                let arm = limb([
                    (side * 0.17, 1.36, 0.053),
                    (side * 0.255, 1.12, 0.055),
                    (side * 0.13, 1.02, 0.05),
                ]);
                c.paint(sleeve(arm), 0.045, 0x00504C5C, folds(0.8, 0.4, 246));
                c.paint(
                    limb([(side * 0.125, 1.02, 0.042), (side * 0.1, 1.015, 0.042)]),
                    0.03,
                    0x00B4B0A8,
                    plain,
                );
            }
            for side in [1.0, -1.0] {
                c.paint(oval(side * 0.05, 1.015, 0.055, 0.036), 0.03, SKIN, plain);
                for i in 0..4 {
                    let y = 1.036 - i as f32 * 0.014;
                    let finger = limb([(side * 0.03, y, 0.0085), (-side * 0.02, y - 0.004, 0.007)]);
                    c.paint(finger, 0.008, SKIN, plain);
                }
            }
        }
    }
    let empty = Canvas::new([0.0, 0.0, 0.0, 0.0], 1.0);
    std::mem::replace(c, empty).finish()
}

/// 1.15 meters tall, the others are drawn in the same scale
fn child(c: &mut Canvas, back: bool) {
    let cloth = 0x006C84A0;
    for side in [-1.0, 1.0] {
        c.paint(oval(side * 0.062, 0.026, 0.036, 0.026), 0.03, SKIN, plain);
        let leg = limb([
            (side * 0.055, 0.5, 0.062),
            (side * 0.06, 0.28, 0.052),
            (side * 0.062, 0.07, 0.045),
        ]);
        c.paint(leg, 0.045, cloth, folds(0.7, 0.8, 292 + side as i32));
    }
    let shirt = outline([
        (0.42, -0.125, 0.125),
        (0.55, -0.118, 0.118),
        (0.72, -0.11, 0.11),
        (0.82, -0.105, 0.105),
        (0.87, -0.05, 0.05),
    ]);
    c.paint(shirt, 0.08, cloth, folds(0.9, 0.85, 295));
    // small moons
    for (x, y) in [
        (-0.06, 0.52),
        (0.05, 0.6),
        (-0.045, 0.71),
        (0.065, 0.75),
        (0.0, 0.47),
    ] {
        let moon = move |px: f32, py: f32| {
            oval(x, y, 0.013, 0.013)(px, py).max(-oval(x + 0.007, y + 0.003, 0.011, 0.011)(px, py))
        };
        c.ink(moon, 0x00E0D8A8);
    }
    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.105, 0.805, 0.034),
            (side * 0.135, 0.65, 0.033),
            (side * 0.085, 0.555, 0.03),
        ]);
        c.paint(arm, 0.03, cloth, folds(0.6, 0.5, 297 + side as i32));
        c.paint(oval(side * 0.055, 0.545, 0.026, 0.021), 0.02, SKIN, plain);
    }
    if !back {
        // a toy car, the red one
        c.paint(oval(0.0, 0.56, 0.05, 0.017), 0.016, 0x00B02C2C, plain);
        c.paint(oval(-0.004, 0.577, 0.026, 0.013), 0.012, 0x00B02C2C, plain);
        for x in [-0.027, 0.027] {
            c.ink(oval(x, 0.546, 0.009, 0.009), INK);
        }
    }
    c.paint(
        limb([(0.0, 0.84, 0.034), (0.0, 0.92, 0.032)]),
        0.03,
        SKIN,
        |_, _| -0.25,
    );
    c.lift = -0.03;
    let middle = 1.0;
    face(
        c,
        (0.0, middle),
        SKIN,
        if back { Face::Nothing } else { Face::Asleep },
    );
    // slept on one side
    let low = if back { middle - 0.075 } else { middle + 0.05 };
    let hair = outline([
        (low, -0.084, 0.084),
        ((low + middle + 0.1) / 2.0, -0.092, 0.088),
        (middle + 0.1, -0.082, 0.088),
        (middle + 0.135, -0.045, 0.062),
        (middle + 0.152, 0.0, 0.03),
    ]);
    let forehead = move |x: f32, y: f32| {
        let edge = 0.018 + (x * 70.0).sin() * 0.009;
        if back {
            -1.0
        } else {
            edge - (y - middle - 0.05) - x.abs() * 0.3
        }
    };
    c.paint(
        move |x: f32, y: f32| hair(x, y).max(forehead(x, y)),
        0.04,
        0x00483428,
        strands,
    );
}

fn legs(c: &mut Canvas, color: u32) {
    for side in [-1.0f32, 1.0] {
        c.paint(oval(side * 0.095, 0.036, 0.055, 0.038), 0.04, SHOES, plain);
        // the weight is on one of them
        let k = if side < 0.0 { 1.0 } else { 1.15 };
        let leg = outline([
            (0.05, side * 0.085 * k - 0.05, side * 0.085 * k + 0.05),
            (0.28, side * 0.085 * k - 0.056, side * 0.085 * k + 0.056),
            (0.5, side * 0.082 - 0.062, side * 0.082 + 0.062),
            (0.9, side * 0.075 - 0.085, side * 0.075 + 0.085),
        ]);
        c.paint(leg, 0.05, color, folds(0.9, 0.75, 250 + side as i32));
    }
}

/// shirt and tie, seen through the opening of the clothes
fn shirt(c: &mut Canvas) {
    c.paint(
        polygon([(-0.052, 1.5), (0.052, 1.5), (0.0, 1.2)]),
        0.02,
        0x00B4B0A8,
        plain,
    );
    let tie = polygon([
        (-0.014, 1.485),
        (0.014, 1.485),
        (0.02, 1.3),
        (0.0, 1.22),
        (-0.02, 1.3),
    ]);
    c.paint(tie, 0.012, 0x00802C30, plain);
}

fn long_coat(c: &mut Canvas, color: u32, back: bool) {
    let coat = outline([
        (0.34, -0.225, 0.235),
        (0.6, -0.205, 0.21),
        (0.92, -0.185, 0.185),
        (1.1, -0.16, 0.16),
        (1.3, -0.19, 0.19),
        (1.41, -0.185, 0.185),
        (1.46, -0.12, 0.12),
        (1.5, -0.055, 0.055),
    ]);
    c.paint(coat, 0.13, color, folds(1.7, 0.94, 260));
    if back {
        c.ink(limb([(0.0, 0.35, 0.002), (0.0, 0.8, 0.001)]), INK);
        c.shade(limb([(-0.15, 1.08, 0.012), (0.15, 1.08, 0.012)]), 0.01, 0.6);
        return;
    }
    shirt(c);
    // the side that closes over the other one
    c.shade(
        polygon([(0.0, 1.22), (0.03, 1.2), (0.06, 0.34), (0.03, 0.34)]),
        0.02,
        0.5,
    );
    for side in [-1.0, 1.0] {
        let lapel = polygon([
            (side * 0.05, 1.5),
            (side * 0.11, 1.42),
            (side * 0.085, 1.36),
            (side * 0.1, 1.34),
            (0.0, 1.17),
        ]);
        c.paint(lapel, 0.02, color, |_, _| 0.12);
    }
    for i in 0..4 {
        c.ink(oval(-0.035, 1.1 - i as f32 * 0.13, 0.009, 0.009), INK);
    }
}

fn suit(c: &mut Canvas, color: u32, back: bool) {
    let jacket = outline([
        (0.78, -0.185, 0.185),
        (0.92, -0.175, 0.175),
        (1.1, -0.15, 0.15),
        (1.3, -0.19, 0.19),
        (1.41, -0.19, 0.19),
        (1.46, -0.12, 0.12),
        (1.5, -0.055, 0.055),
    ]);
    c.paint(jacket, 0.11, color, folds(1.5, 0.85, 262));
    if back {
        c.ink(limb([(0.0, 0.78, 0.002), (0.0, 0.95, 0.001)]), INK);
        return;
    }
    shirt(c);
    c.shade(
        polygon([(-0.005, 1.2), (0.01, 1.2), (0.03, 0.78), (0.005, 0.78)]),
        0.01,
        0.45,
    );
    for side in [-1.0, 1.0] {
        let lapel = polygon([
            (side * 0.045, 1.5),
            (side * 0.1, 1.41),
            (side * 0.075, 1.37),
            (side * 0.088, 1.35),
            (0.0, 1.15),
        ]);
        c.paint(lapel, 0.018, color, |_, _| 0.1);
        c.ink(
            limb([(side * 0.08, 0.98, 0.002), (side * 0.14, 0.985, 0.002)]),
            INK,
        );
    }
    c.ink(oval(-0.01, 1.09, 0.008, 0.008), INK);
    c.ink(
        polygon([
            (0.085, 1.335),
            (0.125, 1.345),
            (0.125, 1.355),
            (0.085, 1.345),
        ]),
        BONE,
    );
}

fn jacket(c: &mut Canvas, back: bool) {
    let shape = outline([
        (0.86, -0.17, 0.17),
        (0.92, -0.18, 0.18),
        (1.1, -0.165, 0.165),
        (1.3, -0.195, 0.195),
        (1.41, -0.185, 0.185),
        (1.46, -0.11, 0.11),
        (1.51, -0.065, 0.065),
    ]);
    c.paint(shape, 0.1, 0x00586450, folds(1.1, 0.7, 264));
    c.shade(limb([(-0.17, 0.885, 0.02), (0.17, 0.885, 0.02)]), 0.01, 0.7);
    if !back {
        c.paint(
            polygon([(-0.045, 1.5), (0.045, 1.5), (0.0, 1.38)]),
            0.02,
            0x009A9490,
            plain,
        );
        c.ink(limb([(0.0, 1.38, 0.002), (0.004, 0.86, 0.002)]), 0x00B4B0A8);
        for side in [-1.0, 1.0] {
            let collar = polygon([
                (side * 0.06, 1.52),
                (side * 0.1, 1.43),
                (0.005 * side, 1.37),
            ]);
            c.paint(collar, 0.015, 0x00586450, |_, _| 0.1);
            c.shade(
                limb([(side * 0.07, 1.04, 0.004), (side * 0.12, 0.96, 0.004)]),
                0.004,
                0.4,
            );
        }
    }
}

fn worker(c: &mut Canvas, back: bool) {
    let blue = 0x00505C78;
    legs(c, blue);
    let shirt_shape = outline([
        (0.9, -0.165, 0.165),
        (1.1, -0.16, 0.16),
        (1.3, -0.195, 0.195),
        (1.41, -0.185, 0.185),
        (1.46, -0.11, 0.11),
        (1.5, -0.055, 0.055),
    ]);
    let checks = |x: f32, y: f32| {
        let line = |v: f32| ((v * 28.0).rem_euclid(1.0) < 0.35) as i32 as f32;
        folds(1.0, 0.7, 266)(x, y) - (line(x) + line(y)) * 0.14
    };
    c.paint(shirt_shape, 0.1, 0x00904848, checks);
    let sleeves = 0x00904848;
    for side in [-1.0, 1.0] {
        // the sleeves are rolled up
        let arm = limb([(side * 0.17, 1.365, 0.05), (side * 0.225, 1.16, 0.05)]);
        c.paint(sleeve(arm), 0.045, sleeves, checks);
        let bare = limb([(side * 0.226, 1.13, 0.038), (side * 0.215, 0.93, 0.028)]);
        c.paint(bare, 0.03, SKIN, plain);
        hang_hand(c, SKIN, (side * 0.213, 0.9), side, 1.0);
    }
    let bib = polygon([
        (-0.105, 1.28),
        (0.105, 1.28),
        (0.14, 0.95),
        (0.17, 0.86),
        (-0.17, 0.86),
        (-0.14, 0.95),
    ]);
    c.paint(bib, 0.05, blue, folds(1.0, 0.8, 267));
    for side in [-1.0, 1.0] {
        let end = if back {
            (0.0, 1.25)
        } else {
            (side * 0.085, 1.26)
        };
        c.paint(
            limb([(end.0, end.1, 0.016), (side * 0.11, 1.45, 0.016)]),
            0.012,
            blue,
            plain,
        );
        c.ink(oval(side * 0.085, 1.255, 0.007, 0.007), 0x00C88A3A);
    }
    if !back {
        c.shade(
            polygon([(-0.05, 1.2), (0.05, 1.2), (0.045, 1.1), (-0.045, 1.1)]),
            0.006,
            0.78,
        );
    }
    // oil
    c.shade(oval(0.05, 1.0, 0.05, 0.035), 0.02, 0.5);
    c.shade(oval(-0.09, 0.62, 0.035, 0.06), 0.02, 0.6);
}

fn scarf(c: &mut Canvas, back: bool) {
    for side in [-1.0, 1.0] {
        c.paint(
            limb([(side * 0.06, 0.4, 0.045), (side * 0.065, 0.08, 0.036)]),
            0.03,
            0x00685850,
            plain,
        );
        c.paint(oval(side * 0.075, 0.034, 0.048, 0.034), 0.03, SHOES, plain);
    }
    let skirt = outline([
        (0.27, -0.2, 0.2),
        (0.5, -0.2, 0.2),
        (0.85, -0.18, 0.18),
        (1.0, -0.15, 0.15),
    ]);
    c.paint(skirt, 0.1, 0x00483C4C, folds(1.3, 0.96, 270));
    let knitted = |x: f32, y: f32| {
        folds(1.0, 0.7, 271)(x, y) + ((x * 210.0).sin() * (y * 210.0).sin()) * 0.08
    };
    let wool = outline([
        (0.86, -0.19, 0.19),
        (1.05, -0.175, 0.175),
        (1.22, -0.19, 0.19),
        (1.34, -0.175, 0.175),
        (1.4, -0.11, 0.11),
        (1.44, -0.05, 0.05),
    ]);
    c.paint(wool, 0.11, 0x00786050, knitted);
    if !back {
        c.shade(limb([(0.0, 1.4, 0.004), (0.0, 0.86, 0.004)]), 0.004, 0.45);
    }
    for side in [-1.0, 1.0] {
        let hands = if back { side * 0.17 } else { side * 0.05 };
        let arm = limb([
            (side * 0.155, 1.3, 0.05),
            (side * 0.215, 1.08, 0.052),
            (hands, 0.97, 0.042),
        ]);
        c.paint(sleeve(arm), 0.045, 0x00786050, knitted);
    }
    if !back {
        // one hand holds the other
        c.paint(oval(0.012, 0.965, 0.042, 0.032), 0.025, SKIN, plain);
        for i in 0..4 {
            let y = 0.985 - i as f32 * 0.013;
            c.paint(
                limb([(0.03, y, 0.008), (-0.022, y - 0.006, 0.007)]),
                0.007,
                SKIN,
                plain,
            );
        }
    }
    // a bit shorter than the others
    let down = -0.07;
    face(
        c,
        (0.0, 1.645 + down),
        SKIN,
        if back { Face::Nothing } else { Face::Old },
    );
    let cloth = 0x00904038;
    let around = outline([
        (1.42, -0.075, 0.075),
        (1.5, -0.1, 0.1),
        (1.6, -0.103, 0.103),
        (1.67, -0.085, 0.085),
        (1.715, -0.03, 0.03),
    ]);
    let hole = oval(0.0, 1.57, 0.066, 0.092);
    let dotted = |x: f32, y: f32| {
        let spot = ((x * 34.0).sin() * (y * 34.0).sin() > 0.72) as i32 as f32;
        folds(0.7, 0.5, 272)(x, y) + spot * 0.35
    };
    if back {
        c.paint(around, 0.06, cloth, dotted);
    } else {
        c.paint(
            move |x: f32, y: f32| around(x, y).max(-hole(x, y)),
            0.03,
            cloth,
            dotted,
        );
        c.paint(
            polygon([(-0.045, 1.455), (0.045, 1.455), (0.02, 1.38), (-0.02, 1.38)]),
            0.02,
            cloth,
            dotted,
        );
    }
}

fn raincoat(c: &mut Canvas, back: bool) {
    let yellow = 0x00C89838;
    let wet = |x: f32, y: f32| {
        // long drops
        let drop = crate::random::noise(x * 60.0, y * 7.0, 275);
        folds(1.8, 0.92, 274)(x, y) + if drop > 0.8 { 0.2 } else { 0.0 }
    };
    let shape = outline([
        (0.42, -0.24, 0.24),
        (0.7, -0.215, 0.215),
        (1.0, -0.185, 0.185),
        (1.3, -0.195, 0.195),
        (1.41, -0.175, 0.175),
        (1.47, -0.11, 0.11),
        (1.5, -0.08, 0.08),
    ]);
    c.paint(shape, 0.12, yellow, wet);
    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.165, 1.355, 0.055),
            (side * 0.235, 1.12, 0.058),
            (side * 0.235, 0.9, 0.056),
        ]);
        c.paint(sleeve(arm), 0.05, yellow, wet);
        c.ink(oval(side * 0.236, 0.855, 0.038, 0.012), INK);
    }
    let hood = outline([
        (1.42, -0.09, 0.09),
        (1.5, -0.115, 0.115),
        (1.62, -0.118, 0.118),
        (1.72, -0.095, 0.095),
        (1.8, -0.04, 0.04),
        (1.825, -0.004, 0.004),
    ]);
    c.paint(hood, 0.07, yellow, wet);
    if back {
        return;
    }
    c.ink(limb([(0.0, 1.45, 0.002), (0.004, 0.43, 0.002)]), 0x00604018);
    for i in 0..5 {
        c.ink(
            oval(0.022, 1.36 - i as f32 * 0.17, 0.008, 0.008),
            0x00604018,
        );
    }
    c.ink(
        outline([
            (1.5, -0.04, 0.04),
            (1.57, -0.072, 0.072),
            (1.68, -0.07, 0.07),
            (1.755, -0.02, 0.02),
        ]),
        INK,
    );
    // two eyes that give the light back, like an animal
    for side in [-1.0, 1.0] {
        c.shine(oval(side * 0.026, 1.645, 0.004, 0.004), 0x00F6DC96);
    }
}

/// the hands are inside the pockets
fn pocket_arms(c: &mut Canvas, color: u32) {
    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.17, 1.36, 0.052),
            (side * 0.25, 1.13, 0.052),
            (side * 0.185, 0.945, 0.046),
        ]);
        c.paint(
            sleeve(arm),
            0.045,
            color,
            folds(0.8, 0.45, 280 + side as i32),
        );
        // edge of the pocket
        let flap = limb([(side * 0.125, 0.93, 0.013), (side * 0.215, 0.9, 0.013)]);
        c.paint(flap, 0.012, color, |_, _| -0.1);
    }
}

fn hanging_arms(c: &mut Canvas, color: u32, skin: u32, long: f32) {
    for side in [-1.0, 1.0] {
        let y = |down: f32| 1.375 - down * long;
        let arm = limb([
            (side * 0.17, 1.36, 0.05),
            (side * 0.222, y(0.24), 0.048),
            (side * 0.215, y(0.44), 0.04),
        ]);
        c.paint(
            sleeve(arm),
            0.045,
            color,
            folds(0.8, 0.5, 282 + side as i32),
        );
        hang_hand(c, skin, (side * 0.213, y(0.475)), side, long);
        c.shade(
            limb([
                (side * 0.19, y(0.455), 0.007),
                (side * 0.24, y(0.455), 0.007),
            ]),
            0.005,
            0.45,
        );
    }
}

fn bare_arms(c: &mut Canvas, skin: u32, long: f32) {
    for side in [-1.0, 1.0] {
        let y = |down: f32| 1.36 - down * long;
        let arm = limb([
            (side * 0.15, 1.36, 0.036),
            (side * 0.185, y(0.25), 0.027),
            (side * 0.18, y(0.45), 0.019),
        ]);
        c.paint(sleeve(arm), 0.03, skin, plain);
        c.paint(
            limb([(side * 0.145, 1.375, 0.045), (side * 0.158, 1.31, 0.045)]),
            0.03,
            0x00B4B0A8,
            folds(0.7, 0.8, 284),
        );
        hang_hand(c, skin, (side * 0.179, y(0.47)), side, long * 0.95);
    }
}

/// a relaxed hand seen from its side: the thumb in front and the fingers together, a bit bent
fn hang_hand(c: &mut Canvas, skin: u32, (x, y): (f32, f32), side: f32, long: f32) {
    let palm = limb([(x, y, 0.02), (x + side * 0.004, y - 0.05, 0.026)]);
    c.paint(palm, 0.022, skin, plain);
    let fingers = limb([
        (x + side * 0.008, y - 0.06, 0.022),
        (x + side * 0.004, y - 0.095 * long, 0.017),
        (x - side * 0.008, y - 0.13 * long, 0.009),
    ]);
    c.paint(fingers, 0.018, skin, plain);
    for i in 0..2 {
        let gap = x + side * (0.002 + i as f32 * 0.011);
        let line = limb([
            (gap, y - 0.075, 0.001),
            (gap - side * 0.007, y - 0.12 * long, 0.001),
        ]);
        c.shade(line, 0.001, 0.55);
    }
    let thumb = limb([
        (x - side * 0.016, y - 0.025, 0.011),
        (x - side * 0.021, y - 0.075, 0.007),
    ]);
    c.paint(thumb, 0.01, skin, plain);
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Tired,
    Stern,
    Old,
    Asleep,
    /// only shadows under the hair
    Hidden,
    Nothing,
    Smile,
}

fn head(c: &mut Canvas, skin: u32, kind: Face, back: bool) {
    c.paint(
        outline([
            (1.44, -0.062, 0.062),
            (1.49, -0.045, 0.045),
            (1.57, -0.043, 0.043),
        ]),
        0.04,
        skin,
        |_, y| {
            // the shadow of the chin
            -0.35 * ((y - 1.46) * 14.0).clamp(0.0, 1.0)
        },
    );
    // what comes next goes on the head, a bit closer to the shoulders
    c.lift = -0.03;
    face(
        c,
        (0.0, 1.645),
        skin,
        if back { Face::Nothing } else { kind },
    );
}

fn face(c: &mut Canvas, (x, y): (f32, f32), skin: u32, kind: Face) {
    for side in [-1.0, 1.0] {
        c.paint(
            oval(x + side * 0.076, y - 0.008, 0.013, 0.027),
            0.012,
            skin,
            |_, _| -0.1,
        );
    }
    let skull = outline([
        (y - 0.12, x - 0.018, x + 0.018),
        (y - 0.106, x - 0.036, x + 0.036),
        (y - 0.065, x - 0.057, x + 0.057),
        (y - 0.01, x - 0.072, x + 0.072),
        (y + 0.045, x - 0.077, x + 0.077),
        (y + 0.09, x - 0.06, x + 0.06),
        (y + 0.118, x - 0.012, x + 0.012),
    ]);
    c.paint(skull, 0.055, skin, plain);
    if kind == Face::Nothing {
        // something is under the skin where the eyes should be
        for side in [-1.0, 1.0] {
            c.shade(oval(x + side * 0.03, y + 0.008, 0.02, 0.014), 0.014, 0.8);
        }
        return;
    }

    for side in [-1.0, 1.0] {
        let eye = x + side * 0.031;
        c.shade(oval(eye, y + 0.006, 0.026, 0.02), 0.014, 0.5);
        // under the bones of the face
        c.shade(oval(x + side * 0.052, y - 0.05, 0.018, 0.034), 0.016, 0.72);
        match kind {
            Face::Hidden => {}
            Face::Asleep => {
                let lid = limb([
                    (eye - 0.013, y + 0.003, 0.0016),
                    (eye, y - 0.001, 0.0018),
                    (eye + 0.013, y + 0.003, 0.0016),
                ]);
                c.ink(lid, 0x00402820);
            }
            _ => {
                let open = if kind == Face::Smile { 0.0085 } else { 0.0052 };
                c.ink(oval(eye, y + 0.004, 0.0125, open), 0x00B8B0A4);
                let look = if kind == Face::Smile { 0.0025 } else { 0.0045 };
                c.ink(oval(eye, y + 0.004, look, look), INK);
                let lid = limb([
                    (eye - 0.014, y + 0.005, 0.0014),
                    (eye, y + 0.0105, 0.0016),
                    (eye + 0.014, y + 0.005, 0.0014),
                ]);
                c.ink(lid, 0x00302020);
                // bags under the eyes
                c.shade(
                    limb([
                        (eye - 0.011, y - 0.009, 0.003),
                        (eye + 0.011, y - 0.009, 0.003),
                    ]),
                    0.003,
                    0.75,
                );
            }
        }
        if kind != Face::Hidden {
            let angry = if kind == Face::Stern { 0.007 } else { -0.003 };
            let brow = limb([
                (eye - side * 0.015, y + 0.021 - angry, 0.0032),
                (eye + side * 0.017, y + 0.024, 0.002),
            ]);
            c.ink(
                brow,
                if kind == Face::Old {
                    0x00989088
                } else {
                    0x00382820
                },
            );
        }
    }
    // the light comes from the left, so the nose is a shadow on its right
    c.shade(
        polygon([
            (x + 0.001, y + 0.012),
            (x + 0.008, y + 0.006),
            (x + 0.017, y - 0.036),
            (x + 0.002, y - 0.04),
        ]),
        0.004,
        0.66,
    );
    c.shade(oval(x + 0.001, y - 0.041, 0.015, 0.0045), 0.003, 0.5);

    if kind == Face::Smile {
        let mouth = |grow: f32| {
            limb([
                (x - 0.055, y - 0.035, 0.004 + grow),
                (x - 0.03, y - 0.066, 0.01 + grow),
                (x, y - 0.074, 0.012 + grow),
                (x + 0.03, y - 0.066, 0.01 + grow),
                (x + 0.055, y - 0.035, 0.004 + grow),
            ])
        };
        c.ink(mouth(0.003), 0x00401418);
        c.ink(mouth(-0.002), BONE);
        for i in -5..=5 {
            let tooth = x + i as f32 * 0.0088;
            let middle = y - 0.073 + (tooth - x).abs().powi(2) * 11.0;
            c.ink(
                limb([
                    (tooth, middle - 0.011, 0.0002),
                    (tooth, middle + 0.011, 0.0002),
                ]),
                0x00604040,
            );
        }
        return;
    }
    let droop = if kind == Face::Hidden { 0.0 } else { 0.003 };
    let mouth = limb([
        (x - 0.021, y - 0.066 - droop, 0.0014),
        (x, y - 0.064, 0.0022),
        (x + 0.021, y - 0.066 - droop, 0.0014),
    ]);
    c.ink(mouth, 0x00482428);
    c.shade(oval(x, y - 0.079, 0.016, 0.005), 0.004, 0.7);
    if kind == Face::Old {
        for side in [-1.0, 1.0] {
            let wrinkle = limb([
                (x + side * 0.018, y - 0.04, 0.001),
                (x + side * 0.031, y - 0.07, 0.001),
            ]);
            c.shade(wrinkle, 0.001, 0.6);
        }
        c.shade(
            limb([(x - 0.03, y + 0.045, 0.001), (x + 0.03, y + 0.046, 0.001)]),
            0.001,
            0.75,
        );
    }
    if matches!(kind, Face::Tired | Face::Stern) {
        // two days without shaving
        let beard = outline([
            (y - 0.12, x - 0.03, x + 0.03),
            (y - 0.08, x - 0.055, x + 0.055),
            (y - 0.045, x - 0.066, x + 0.066),
        ]);
        c.shade(beard, 0.03, 0.72);
    }
}

fn strands(x: f32, y: f32) -> f32 {
    let line = (x * 330.0 + (y * 23.0).sin() * 2.0).sin();
    line * 0.16 + if line > 0.85 { 0.25 } else { 0.0 }
}

fn short_hair(c: &mut Canvas, back: bool) {
    let low = if back { 1.575 } else { 1.7 };
    let cap = outline([
        (low, -0.079, 0.079),
        ((low + 1.74) / 2.0, -0.085, 0.085),
        (1.74, -0.081, 0.079),
        (1.775, -0.05, 0.055),
        (1.79, -0.01, 0.02),
    ]);
    // the line of the forehead is not straight
    let forehead = move |x: f32, _: f32| {
        if back {
            -1.0
        } else {
            0.016 + (x * 90.0).sin() * 0.004
        }
    };
    c.paint(
        move |x: f32, y: f32| cap(x, y).max(forehead(x, y) - (y - 1.7) - x.abs() * 0.35),
        0.04,
        HAIR,
        strands,
    );
    if !back {
        for side in [-1.0, 1.0] {
            c.paint(
                limb([(side * 0.074, 1.7, 0.007), (side * 0.073, 1.645, 0.005)]),
                0.006,
                HAIR,
                strands,
            );
        }
    }
}

fn long_hair(c: &mut Canvas, back: bool) {
    let hair = 0x00242028;
    let all = outline([
        (1.2, -0.05, 0.06),
        (1.3, -0.085, 0.09),
        (1.5, -0.1, 0.1),
        (1.65, -0.095, 0.095),
        (1.74, -0.082, 0.082),
        (1.785, -0.03, 0.03),
    ]);
    if back {
        c.paint(all, 0.07, hair, strands);
        return;
    }
    // only a line of the face can be seen
    let gap = outline([
        (1.15, -0.004, 0.02),
        (1.5, -0.012, 0.03),
        (1.64, -0.014, 0.026),
        (1.73, 0.0, 0.004),
    ]);
    c.paint(
        move |x: f32, y: f32| all(x, y).max(-gap(x, y)),
        0.06,
        hair,
        strands,
    );
}

fn hat(c: &mut Canvas) {
    let felt = 0x00403840;
    // the shadow of the brim on the face
    c.shade(
        outline([(1.64, -0.1, 0.1), (1.67, -0.1, 0.1), (1.72, -0.1, 0.1)]),
        0.02,
        0.5,
    );
    let crown = outline([
        (1.7, -0.088, 0.088),
        (1.76, -0.086, 0.086),
        (1.82, -0.076, 0.076),
        (1.85, -0.05, 0.045),
        (1.843, -0.02, 0.02),
    ]);
    c.paint(crown, 0.05, felt, folds(0.6, 0.6, 290));
    c.ink(
        outline([
            (1.715, -0.088, 0.088),
            (1.73, -0.088, 0.088),
            (1.745, -0.087, 0.087),
        ]),
        0x00181418,
    );
    c.paint(oval(0.0, 1.703, 0.148, 0.02), 0.018, felt, plain);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_is_drawn_with_the_feet_on_the_ground() {
        for who in ALL.into_iter().chain(GIANTS) {
            for back in [false, true] {
                let sprite = sprite(who, back);
                let filled = sprite.pixels.iter().filter(|&&p| p != 0).count();
                let part = filled as f32 / sprite.pixels.len() as f32;
                assert!((0.12..0.6).contains(&part), "{who:?} {part}");
                // nobody is cut by the edge of the paper
                let side = (0..sprite.height).all(|y| {
                    let row = &sprite.pixels[y * sprite.width..(y + 1) * sprite.width];
                    row[0] == 0 && row[sprite.width - 1] == 0
                });
                assert!(side, "{who:?}");
            }
        }
    }

    /// every drawing on one sheet
    #[test]
    #[ignore = "it only writes target/photos/cast.ppm"]
    fn sheet() {
        let k = 2;
        let mut sprites: Vec<&Sprite> = ALL.iter().map(|&who| sprite(who, false)).collect();
        sprites.push(sprite(Coat, true));
        sprites.push(sprite(Nightdress, true));
        sprites.extend(GIANTS.map(|who| sprite(who, false)));
        let width: usize = sprites.iter().map(|s| s.width).sum::<usize>() * k;
        let height = sprites.iter().map(|s| s.height).max().unwrap() * k;
        let mut bytes = format!("P6 {width} {height} 255\n").into_bytes();
        for y in 0..height {
            for sprite in &sprites {
                for x in 0..sprite.width * k {
                    let color = match sprite.pixels.get(y / k * sprite.width + x / k) {
                        Some(&pixel) if pixel != 0 => pixel,
                        _ => 0x0050_5C60,
                    };
                    bytes.extend(&color.to_be_bytes()[1..]);
                }
            }
        }
        std::fs::create_dir_all("target/photos").unwrap();
        std::fs::write("target/photos/cast.ppm", bytes).unwrap();
    }
}
