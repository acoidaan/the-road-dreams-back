use crate::body;
use crate::camera::View;
use crate::cast::{Figure, Who};
use crate::ground::ground_height;
use crate::light::Light;
use crate::places::{Thing, Use};
use crate::road::{road_center, road_heading};
use crate::shapes::Model;
use crate::spanish::said;
use crate::surface::{BOARDS, CLOTH, RUSTY};
use crate::triangles::{GLOW, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use crate::walls::{Wall, row};

/// where they are, in meters, always far from the places
pub const TREE_AT: f32 = 1265.0;
const BED_AT: f32 = 2360.0;
/// where the bed ends, from the middle of the road
const BED_ASIDE: Vec3 = vec3(3.4, 0.0, 0.8);
const DOOR_AT: f32 = 3390.0;
/// how many there are in a trip
pub const COUNT: usize = 3;

const WOOD: u32 = 0x005A4030;
const PALE: u32 = 0x00E8E4D8;
const DARK: u32 = 0x00201C28;
const METAL: u32 = 0x00747080;
const WARM: u32 = 0x00F6DC96;

/// a piece that goes from one place to another, both are seen from the middle of the road
struct Part {
    model: Model,
    /// where it starts and where it ends, with its heading
    from: (Vec3, f32),
    to: (Vec3, f32),
    /// what can't be crossed, as squares: x, z and size
    solid: Vec<(f32, f32, f32)>,
}

impl Part {
    fn place(&self, z: f32, moved: f32, rattle: f32) -> (Vec3, Basis) {
        let (base, turn) = spot(z);
        let t = moved * moved * (3.0 - 2.0 * moved);
        let at = self.from.0.lerp(self.to.0, t);
        let heading = self.from.1 + (self.to.1 - self.from.1) * t + rattle;
        let at = base + turn.apply(at);
        (at, turn.turn(&Basis::new(heading, 0.0)))
    }
}

/// something in the middle of the road, you have to get out to move it
pub struct Barrier {
    pub z: f32,
    pub thing: Thing,
    /// it moves while you push, the others only listen
    pub heavy: bool,
    /// how much of the work is done, from 0 to 1
    pub done_part: f32,
    /// how much it has really moved, it follows the other one
    moved: f32,
    /// it trembles after a knock
    rattle: f32,
    /// what it says while it moves, and when it is done
    pub pushing: &'static str,
    pub done: &'static [&'static str],
    /// what you see again if you leave without moving it
    pub again: &'static str,
    /// times it has made you come back
    pub returns: u32,
    /// what never moves
    still: Model,
    parts: Vec<Part>,
    walls: Vec<Wall>,
    /// someone who was on the other side
    behind: Option<Figure>,
    light: Option<Light>,
    /// someone got here before you, and lies on the first piece
    asleep: Option<Model>,
}

impl Barrier {
    pub fn all() -> [Barrier; COUNT] {
        [fallen_tree(), bed(), door()]
    }

    pub fn is_open(&self) -> bool {
        self.done_part >= 1.0
    }

    /// this time the bed is not empty
    pub fn put_sleeper(&mut self) {
        self.asleep = Some(body::asleep());
        self.pushing = "they don't wake up.";
        self.done = &[
            "they turn over. you know that face.",
            "there is room for two.",
        ];
    }

    /// it has arrived where it goes
    pub fn is_still(&self) -> bool {
        (self.moved - self.goal()).abs() < 0.01
    }

    fn goal(&self) -> f32 {
        if self.heavy || self.is_open() {
            self.done_part.min(1.0)
        } else {
            0.0
        }
    }

    /// the closest part of it, to put the hands there
    pub fn closest(&self, from: Vec3) -> Vec3 {
        let far = |x: f32, z: f32| (x - from.x).hypot(z - from.z);
        let points = self.walls.iter().map(Wall::center);
        let near = points.min_by(|a, b| far(a.0, a.1).total_cmp(&far(b.0, b.1)));
        near.map_or(self.thing.at, |(x, z)| vec3(x, self.thing.at.y, z))
    }

    /// the way to the part you look at, among the ones that the hands reach
    pub fn ahead(&self, eye: Vec3, look: Vec3, reach: f32) -> Vec3 {
        let ways = self.walls.iter().map(|wall| {
            let (x, z) = wall.center();
            // up and down don't matter
            vec3(x - eye.x, look.y, z - eye.z)
        });
        ways.filter(|way| way.x.hypot(way.z) < reach)
            .max_by(|a, b| {
                let aim = |way: &Vec3| way.normalized().dot(look);
                aim(a).total_cmp(&aim(b))
            })
            .unwrap_or(self.thing.at - eye)
    }

    pub fn walls(&self) -> &[Wall] {
        &self.walls
    }

    /// use the hands on it, true if it opens now
    pub fn push(&mut self, amount: f32) -> bool {
        let before = self.is_open();
        self.done_part += amount;
        if !self.heavy {
            self.rattle = 1.0;
        }
        self.is_open() && !before
    }

    pub fn update(&mut self, dt: f32) {
        let was = self.moved;
        // slow enough to walk behind it
        let speed = if self.heavy { 0.25 } else { 0.8 };
        let gap = self.goal() - self.moved;
        self.moved += gap.clamp(-speed * dt, speed * dt);
        self.rattle = (self.rattle - dt * 2.5).max(0.0);
        if self.moved != was {
            self.settle();
        }
    }

    /// put the walls where the pieces are
    fn settle(&mut self) {
        self.walls.clear();
        for part in &self.parts {
            // an open door is as thin as nothing
            if !self.heavy && self.moved > 0.0 {
                continue;
            }
            let (at, turn) = part.place(self.z, self.moved, 0.0);
            if self.heavy {
                (self.thing.at.x, self.thing.at.z) = (at.x, at.z);
            }
            self.walls.extend(
                part.solid
                    .iter()
                    .map(|&(x, z, size)| Wall::new(at + turn.apply(vec3(x, 0.0, z)), size, size)),
            );
        }
        if !self.heavy {
            let (at, turn) = spot(self.z);
            for side in [-1.0, 1.0] {
                let (near, far) = (
                    at + turn.right * (side * 2.1),
                    at + turn.right * (side * 13.0),
                );
                self.walls.extend(row(near, far, 0.4));
            }
        }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View) {
        if (self.z - view.eye.z).abs() > 150.0 {
            return;
        }
        let still = Basis::new(0.0, 0.0);
        screen.model(view, &self.still, Vec3::default(), &still);
        for (i, part) in self.parts.iter().enumerate() {
            let side = if i == 0 { 1.0 } else { -1.0 };
            let rattle = (self.rattle * 40.0).sin() * self.rattle * 0.03 * side;
            let (at, turn) = part.place(self.z, self.moved, rattle);
            screen.model(view, &part.model, at, &turn);
            if let Some(sleeper) = self.asleep.as_ref().filter(|_| i == 0) {
                // over the blanket, with the head on the pillow
                let lying = Basis {
                    right: turn.right,
                    up: -turn.forward,
                    forward: turn.up,
                };
                let feet = at + turn.apply(vec3(-0.34, 0.79, 0.88));
                screen.model(view, sleeper, feet, &lying);
            }
        }
        if let Some(figure) = self.behind.filter(|_| self.is_open()) {
            figure.draw(screen, view);
        }
    }

    pub fn light(&self, z: f32) -> Option<Light> {
        // the lamp goes with what it is on
        let part = self.parts.first()?;
        let (from, was) = part.place(self.z, 0.0, 0.0);
        let (to, turn) = part.place(self.z, self.moved, 0.0);
        self.light
            .filter(|_| (self.z - z).abs() < 150.0)
            .map(|light| {
                let gap = light.at - from;
                let own = vec3(gap.dot(was.right), gap.dot(was.up), gap.dot(was.forward));
                Light {
                    at: to + turn.apply(own),
                    ..light
                }
            })
    }
}

/// is this point too close to one of them for anything else to be there
pub fn is_near(z: f32) -> bool {
    [TREE_AT, BED_AT, DOOR_AT]
        .iter()
        .any(|at| (at - z).abs() < 60.0)
}

/// the middle of the road, and its direction there
fn spot(z: f32) -> (Vec3, Basis) {
    let x = road_center(z);
    (
        vec3(x, ground_height(x, z), z),
        Basis::new(road_heading(z), 0.0),
    )
}

/// put the pieces in their place of the world
fn placed(model: &Model, z: f32) -> Model {
    let (at, turn) = spot(z);
    let mut placed = Model::default();
    placed.add(model, at, &turn);
    placed
}

fn thing(number: usize, z: f32, height: f32, prompt: &'static str) -> Thing {
    let (at, _) = spot(z);
    Thing {
        at: at + UP * height,
        action: Use::Move(number),
        prompt,
        model: Model::default(),
    }
}

fn barrier(z: f32, thing: Thing, heavy: bool, parts: Vec<Part>) -> Barrier {
    let mut barrier = Barrier {
        z,
        thing,
        heavy,
        done_part: 0.0,
        moved: 0.0,
        rattle: 0.0,
        pushing: "",
        done: &[],
        again: "",
        returns: 0,
        still: Model::default(),
        parts,
        walls: Vec::new(),
        behind: None,
        light: None,
        asleep: None,
    };
    barrier.settle();
    barrier
}

fn fallen_tree() -> Barrier {
    let mut trunk = Model::default();
    let path = [
        (vec3(-6.5, 0.45, 0.5), 0.5),
        (vec3(-3.0, 0.5, 0.15), 0.42),
        (vec3(0.5, 0.55, 0.0), 0.36),
        (vec3(3.5, 0.75, -0.2), 0.26),
        (vec3(6.5, 1.2, -0.1), 0.12),
        (vec3(8.5, 1.5, 0.3), 0.03),
    ];
    trunk.pipe(&path, 11, CLOTH | 0x00504038);
    // roots on one end and branches on the other
    for i in 0..9 {
        let (sin, cos) = (i as f32 * 0.7).sin_cos();
        let root = [
            (vec3(-6.4, 0.45, 0.5), 0.16),
            (vec3(-7.1, 0.5 + sin * 0.7, 0.5 + cos * 0.7), 0.09),
            (vec3(-7.2, 0.55 + sin * 1.3, 0.5 + cos * 1.2), 0.02),
        ];
        trunk.pipe(&root, 6, CLOTH | 0x00504038);
        let start = path[3].0.lerp(path[4].0, i as f32 / 9.0);
        let tip = start + vec3(1.0 + cos * 0.4, 0.8 + sin * 1.1, cos * 1.6);
        let twig = [
            (start, 0.09),
            (start.lerp(tip, 0.5) + UP * 0.2, 0.05),
            (tip, 0.01),
        ];
        trunk.pipe(&twig, 5, CLOTH | 0x00504038);
    }
    // someone cut it, and the inside is empty
    // a car can go around it, slowly
    let mut small = Model::default();
    let size = Basis {
        right: vec3(0.68, 0.0, 0.0),
        up: vec3(0.0, 0.8, 0.0),
        forward: vec3(0.0, 0.0, 0.8),
    };
    small.add(&trunk, vec3(0.5, 0.0, 0.0), &size);
    let trunk = small;
    // as thick as the trunk is at each point
    let solid = path.windows(2).take(4).flat_map(|pair| {
        let ((from, thick), (to, thin)) = (pair[0], pair[1]);
        (0..5).map(move |i| {
            let t = i as f32 / 5.0;
            let at = from.lerp(to, t);
            let size = (thick + (thin - thick) * t) * 1.6;
            (at.x * 0.68 + 0.5, at.z * 0.8, size.max(0.3))
        })
    });
    let solid = solid.collect();
    let part = Part {
        model: trunk,
        from: (Vec3::default(), 0.0),
        // along the road, just out of it
        to: (vec3(3.7, 0.0, 1.0), 1.5),
        solid,
    };
    Barrier {
        pushing: "it moves a little.",
        again: "the tree is still there. push it by hand.",
        done: &["it weighs nothing.", "the bark is painted on."],
        ..barrier(
            TREE_AT,
            thing(0, TREE_AT, 0.8, "push the tree"),
            true,
            vec![part],
        )
    }
}

fn bed() -> Barrier {
    let mut bed = Model::default();
    let iron = RUSTY | METAL;
    for (z, high) in [(-1.05, 1.15), (1.05, 0.8)] {
        for x in [-0.75, 0.75] {
            bed.turned(
                vec3(x, 0.0, z),
                &[
                    (0.03, 0.0),
                    (0.03, high),
                    (0.05, high + 0.03),
                    (0.0, high + 0.09),
                ],
                8,
                iron,
            );
        }
        for y in [0.45, high] {
            bed.stick(vec3(-0.75, y, z), vec3(0.75, y, z), (0.022, 0.022), 6, iron);
        }
        for i in 1..7 {
            let x = -0.75 + i as f32 * 0.214;
            bed.stick(vec3(x, 0.45, z), vec3(x, high, z), (0.012, 0.012), 5, iron);
        }
    }
    bed.soft_block(
        vec3(0.0, 0.4, 0.0),
        vec3(1.45, 0.24, 2.05),
        0.06,
        CLOTH | PALE,
    );
    bed.soft_block(
        vec3(0.0, 0.62, -0.75),
        vec3(0.75, 0.16, 0.42),
        0.07,
        CLOTH | PALE,
    );
    // someone could be under the blanket
    let blanket = CLOTH | 0x00743038;
    bed.soft_block(vec3(0.0, 0.58, 0.3), vec3(1.5, 0.1, 1.4), 0.04, blanket);
    bed.ball(vec3(0.05, 0.66, 0.05), vec3(0.24, 0.16, 0.45), 8, blanket);
    bed.ball(vec3(-0.02, 0.66, 0.6), vec3(0.17, 0.11, 0.4), 7, blanket);
    // night table with a lamp that has no wire
    bed.soft_block(
        vec3(1.3, 0.0, -0.75),
        vec3(0.45, 0.55, 0.42),
        0.02,
        BOARDS | WOOD,
    );
    let foot = [
        (0.09, 0.0),
        (0.08, 0.02),
        (0.02, 0.05),
        (0.03, 0.14),
        (0.015, 0.25),
    ];
    bed.turned(vec3(1.3, 0.55, -0.75), &foot, 10, METAL);
    let shade = [(0.17, 0.2), (0.1, 0.42), (0.0, 0.42)];
    bed.turned(vec3(1.3, 0.55, -0.75), &shade, 12, GLOW | WARM);

    // it fits the bed: the mattress, and the table next to it
    let mut solid = vec![(1.3, -0.75, 0.46)];
    for x in [-0.5, 0.0, 0.5] {
        solid.extend([-0.82, -0.28, 0.28, 0.82].map(|z| (x, z, 0.56)));
    }
    let part = Part {
        model: bed,
        from: (Vec3::default(), 0.0),
        to: (BED_ASIDE, 0.5),
        solid,
    };
    let (at, turn) = spot(BED_AT);
    Barrier {
        pushing: "one of the wheels cries.",
        again: "the bed is still there. push it by hand.",
        done: &["the sheets are warm.", "that is your side of the bed."],
        light: Some(Light {
            at: at + turn.apply(vec3(1.3, 1.1, -0.95)),
            color: vec3(1.0, 0.75, 0.4),
            reach: 9.0,
            beam: None,
            haze: 0.9,
        }),
        ..barrier(
            BED_AT,
            thing(1, BED_AT, 0.8, "push the bed"),
            true,
            vec![part],
        )
    }
}

/// the bed when nobody blocks the road with it, and where the head goes
pub fn pillow() -> (Vec3, f32) {
    let (at, turn) = spot(BED_AT);
    let own = Basis::new(0.5, 0.0);
    let head = BED_ASIDE + own.apply(vec3(-0.1, 0.95, -0.75));
    (at + turn.apply(head), road_heading(BED_AT) + 0.5)
}

fn door() -> Barrier {
    let mut fence = Model::default();
    for side in [-1.0, 1.0] {
        fence.block(
            vec3(side * 7.6, 0.0, 0.0),
            vec3(11.2, 2.5, 0.08),
            BOARDS | WOOD,
        );
        for i in 0..5 {
            let x = side * (2.2 + i as f32 * 2.7);
            fence.soft_block(
                vec3(x, 0.0, -0.1),
                vec3(0.16, 2.8, 0.16),
                0.03,
                BOARDS | WOOD,
            );
        }
        fence.soft_block(vec3(side * 2.0, 0.0, 0.0), vec3(0.24, 3.0, 0.3), 0.03, PALE);
    }
    fence.soft_block(vec3(0.0, 3.0, 0.0), vec3(4.4, 0.3, 0.34), 0.04, PALE);
    fence.letters(
        said("KNOCK"),
        vec3(-0.72, 3.08, -0.18),
        vec3(1.0, 0.0, 0.0),
        UP,
        0.05,
        DARK,
    );

    let leaf = || {
        let mut leaf = Model::default();
        leaf.block(
            vec3(0.95, 0.05, 0.0),
            vec3(1.88, 2.92, 0.08),
            BOARDS | 0x00743038,
        );
        for y in [0.3, 1.65] {
            leaf.soft_block(vec3(0.95, y, -0.05), vec3(1.4, 1.1, 0.05), 0.03, 0x008A3C40);
        }
        leaf.ball(
            vec3(1.75, 1.35, -0.1),
            vec3(0.05, 0.05, 0.05),
            8,
            0x00C88A3A,
        );
        leaf
    };
    // the light of the other side comes under it
    fence.block(vec3(0.0, 0.0, -0.05), vec3(3.7, 0.05, 0.02), GLOW | WARM);
    let mut right = Model::default();
    let other_way = Basis {
        right: vec3(-1.0, 0.0, 0.0),
        up: UP,
        forward: vec3(0.0, 0.0, 1.0),
    };
    right.add(&leaf(), Vec3::default(), &other_way);
    let parts = [(leaf(), -1.9, -1.45), (right, 1.9, 1.45)].map(|(model, x, open)| {
        let hinge = vec3(x, 0.0, 0.0);
        Part {
            model,
            from: (hinge, 0.0),
            to: (hinge, open),
            solid: (0..6)
                .map(|i| (-x.signum() * (0.15 + i as f32 * 0.33), 0.0, 0.34))
                .collect(),
        }
    });
    // whoever was holding it from the other side
    let (at, turn) = spot(DOOR_AT);
    let behind = Figure {
        who: Who::Nightdress,
        at: at + turn.apply(vec3(4.4, 0.0, 15.0)),
        height: 1.75,
        looking: None,
    };

    Barrier {
        pushing: "nobody answers. someone breathes.",
        again: "the door is still there. knock.",
        done: &["it was not locked.", "it only wanted you to ask."],
        still: placed(&fence, DOOR_AT),
        behind: Some(behind),
        ..barrier(
            DOOR_AT,
            thing(2, DOOR_AT, 1.4, "knock"),
            false,
            parts.into(),
        )
    }
}
