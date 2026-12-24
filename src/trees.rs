use crate::around::Around;
use crate::barriers::TREE_AT;
use crate::biome::{Biome, biome};
use crate::camera::View;
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::random::{noise, salted, salted2};
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::shapes::Model;
use crate::surface;
use crate::triangles::{Screen, Triangle};
use crate::vec3::{Basis, UP, Vec3, vec3};

/// size of the squares where there can be one tree, in meters
const CELL: f32 = 7.0;
/// how many squares are looked at to each side
const CELLS: i32 = 17;
/// no trees closer to the road than this, in meters
const CLEAR: f32 = 6.5;
const BARK: u32 = 0x0028222C;
const PALE: u32 = 0x00807478;
const ROPE: u32 = 0x00584838;
const NAIL: u32 = 0x00302428;
/// the blood stays in the fingers
const TIPS: u32 = 0x00584850;
const VEIN: u32 = 0x00585468;
const EARTH: u32 = 0x00302830;
const GOLD: u32 = 0x00D8A040;
/// how many different trees of each kind
const VARIANTS: usize = 5;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// what a tree should look like
    Bare,
    /// all its branches point to the road
    Reaching,
    /// five fingers
    Hand,
    /// it grows down from nowhere
    Hanging,
}
const KINDS: [Kind; 4] = [Kind::Bare, Kind::Reaching, Kind::Hand, Kind::Hanging];

#[derive(Clone, Copy)]
struct Tree {
    at: Vec3,
    model: usize,
    size: f32,
    heading: f32,
}

impl Tree {
    /// from the middle of the trunk to its bark, in meters
    fn thick(&self) -> f32 {
        let hand = KINDS[self.model / VARIANTS] == Kind::Hand;
        self.size * if hand { 0.06 } else { 0.035 }
    }

    /// something else needs its place
    fn is_cut(&self, clear: &[(Vec3, f32)]) -> bool {
        clear.iter().any(|&(point, space)| {
            (point.x - self.at.x).hypot(point.z - self.at.z) < space + 0.5 + self.thick()
        })
    }
}

/// all the trees, only a few are really grown and they are repeated turned and resized
pub struct Forest {
    models: Vec<Model>,
    /// how far the branches of each one get from its foot, when it is one meter high
    reach: Vec<f32>,
    /// the same ones with less detail, from far away nobody sees the nails
    far: Vec<Model>,
    around: Around<Option<Tree>>,
}

impl Forest {
    pub fn new() -> Forest {
        let all = |far: bool| -> Vec<Model> {
            KINDS
                .iter()
                .flat_map(|&kind| (0..VARIANTS).map(move |i| grow(kind, i as i32, far)))
                .collect()
        };
        let models = all(false);
        Forest {
            reach: models.iter().map(Model::reach).collect(),
            models,
            far: all(true),
            around: Around::new(CELLS, None),
        }
    }

    pub fn follow(&mut self, eye: Vec3) {
        let square = |x: f32| (x / CELL).floor() as i32;
        self.around.follow(square(eye.x), square(eye.z), tree_in);
    }

    /// clear says where nothing grows: some points, and how much space they need.
    /// half is 0 or 1, each one draws every other tree
    pub fn draw(&self, screen: &mut Screen, view: &View, clear: &[(Vec3, f32)], half: usize) {
        let mut count = 0;
        for tree in self.around.iter().flatten() {
            let seen = screen.sees(view, tree.at, self.reach[tree.model] * tree.size);
            if !seen || tree.is_cut(clear) {
                continue;
            }
            count += 1;
            if count % 2 == half {
                let turn = Basis::new(tree.heading, 0.0);
                let sized = Basis {
                    right: turn.right * tree.size,
                    up: turn.up * tree.size,
                    forward: turn.forward * tree.size,
                };
                let far = (tree.at - view.eye).length() > tree.size * 6.0;
                let models = if far { &self.far } else { &self.models };
                screen.closed_model(view, &models[tree.model], tree.at, &sized);
            }
        }
    }
}

/// the closest hand and how tall it is
#[cfg(test)]
pub fn nearest_hand(x: f32, z: f32) -> Option<(Vec3, f32)> {
    let mut best: Option<(Vec3, f32)> = None;
    let far = |at: Vec3| (at.x - x).hypot(at.z - z);
    for_each_near(x, z, 9, &[], |tree| {
        let hand = KINDS[tree.model / VARIANTS] == Kind::Hand;
        if hand && best.is_none_or(|(at, _)| far(tree.at) < far(at)) {
            best = Some((tree.at, tree.size));
        }
    });
    best
}

/// push a circle out of the trunks, if it touches one
pub fn stay_out(x: &mut f32, z: &mut f32, radius: f32, clear: &[(Vec3, f32)]) -> bool {
    let mut touched = false;
    for_each_near(*x, *z, 1, clear, |tree| {
        let (dx, dz) = (*x - tree.at.x, *z - tree.at.z);
        let (gap, limit) = (dx.hypot(dz), radius + tree.thick());
        if gap > 0.0 && gap < limit {
            *x = tree.at.x + dx / gap * limit;
            *z = tree.at.z + dz / gap * limit;
            touched = true;
        }
    });
    touched
}

fn for_each_near(x: f32, z: f32, cells: i32, clear: &[(Vec3, f32)], mut each: impl FnMut(Tree)) {
    let (column, row) = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
    for row in row - cells..=row + cells {
        for column in column - cells..=column + cells {
            let Some(tree) = tree_in(column, row) else {
                continue;
            };
            if !tree.is_cut(clear) {
                each(tree);
            }
        }
    }
}

/// trees are not stored, their square says if there is one and how it is
fn tree_in(column: i32, row: i32) -> Option<Tree> {
    let random = |salt| salted2(column, row, salt);
    let x = (column as f32 + 0.15 + random(40) * 0.7) * CELL;
    let z = (row as f32 + 0.15 + random(41) * 0.7) * CELL;

    // woods and clearings
    let woods = noise(x / 55.0, z / 55.0, 42);
    let land = biome(z);
    let dense = match land {
        Biome::Woods => 1.5,
        Biome::Fields => 0.18,
        Biome::Marsh => 0.8,
        Biome::Wires => 0.5,
        Biome::Ash => 0.65,
        Biome::Frost => 0.6,
        Biome::Bloom => 0.25,
    };
    if random(43) > (woods - 0.25) * 1.3 * dense {
        return None;
    }
    let side = x - road_center(z);
    if side.abs() < CLEAR {
        return None;
    }
    let place = STRETCH * PLACE_EVERY as f32;
    let to_place = (z - (z / place).round() * place).abs();
    if to_place < 34.0 && side.abs() < 48.0 {
        return None;
    }

    // the car needs room to go around the fallen one
    if (z - TREE_AT).abs() < 30.0 && side.abs() < 14.0 {
        return None;
    }

    let strange = strangeness(z);
    // each land has its own way of being wrong
    let favorite = match land {
        Biome::Woods | Biome::Fields | Biome::Frost => Kind::Reaching,
        Biome::Marsh => Kind::Hanging,
        Biome::Wires | Biome::Bloom => Kind::Hand,
        Biome::Ash => KINDS[1 + (random(45) * 2.999) as usize],
    };
    let kind = if random(44) < strange * (0.45 + 0.55 * strange) {
        favorite as usize
    } else {
        0
    };
    // some of them are far too big
    let huge = if random(46) < strange * 0.35 && side.abs() > 14.0 {
        2.6
    } else {
        1.0
    };
    let heading = if KINDS[kind] == Kind::Reaching {
        // their branches grow towards +x
        if side > 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        }
    } else {
        random(47) * std::f32::consts::TAU
    };
    Some(Tree {
        at: vec3(x, ground_height(x, z) - 0.1, z),
        model: kind * VARIANTS + (random(48) * (VARIANTS as f32 - 0.01)) as usize,
        size: (5.0 + random(49) * 4.5) * huge,
        heading,
    })
}

/// grow a tree one meter high
fn grow(kind: Kind, variant: i32, far: bool) -> Model {
    let mut model = Model::default();
    let salt = 60 + kind as i32 * VARIANTS as i32 + variant;
    match kind {
        Kind::Bare => {
            let lean = vec3(salted(1, salt) - 0.5, 4.0, salted(2, salt) - 0.5).normalized();
            branch(
                &mut model,
                Vec3::default(),
                lean,
                (0.34, 0.032),
                4,
                Vec3::default(),
                (salt, 1, far),
            );
        }
        Kind::Reaching => {
            let bias = vec3(0.75, 0.05, 0.0);
            branch(
                &mut model,
                Vec3::default(),
                UP,
                (0.36, 0.036),
                4,
                bias,
                (salt, 1, far),
            );
        }
        Kind::Hand => hand(&mut model, variant as usize, far),
        Kind::Hanging => {
            let top = vec3(0.0, 1.25, 0.0);
            branch(
                &mut model,
                top,
                -UP,
                (0.38, 0.034),
                4,
                vec3(0.0, -0.05, 0.0),
                (salt, 1, far),
            );
        }
    }
    model
}

/// how much each finger bends, from the thumb to the little one, 0 is straight
const POSES: [[f32; 5]; VARIANTS] = [
    // someone who drowns
    [0.1, 0.25, 0.15, 0.2, 0.35],
    // it is going to close
    [0.75, 0.8, 0.7, 0.8, 0.95],
    // it points at the sky
    [1.2, 0.05, 1.45, 1.5, 1.5],
    // it asks for something
    [0.35, 0.3, 0.5, 0.65, 0.8],
    // it was holding something
    [0.6, 0.55, 0.75, 1.0, 1.25],
];

/// an arm that comes out of the ground, with its bones, its veins and its dirty nails.
/// The palm looks to +z
fn hand(model: &mut Model, pose: usize, far: bool) {
    let salt = 640 + pose as i32 * 20;
    let random = |k: i32| salted(k, salt) - 0.5;
    let p = |x: f32, y: f32, z: f32| vec3(x, y, z);

    // the arm, thinner at the wrist, and the bone that comes out on one side
    let arm = [
        (p(0.0, -0.05, 0.0), 0.062),
        (p(0.004, 0.08, -0.004), 0.06),
        (p(0.0, 0.2, 0.0), 0.049),
        (p(0.0, 0.31, 0.0), 0.036),
        (p(0.0, 0.36, 0.0), 0.037),
        (p(0.0, 0.41, 0.0), 0.046),
    ];
    model.pipe(&arm, if far { 8 } else { 11 }, PALE);
    let detail = |near: usize| if far { 6 } else { near };
    broken_ground(model, pose, detail(9));
    model.ball(p(0.0, 0.5, -0.004), p(0.078, 0.108, 0.03), detail(11), PALE);
    model.ball(
        p(-0.045, 0.465, 0.014),
        p(0.036, 0.062, 0.027),
        detail(8),
        PALE,
    );
    if !far {
        wrinkles(model, pose);
    }
    for (i, &bend) in POSES[pose].iter().enumerate() {
        let thumb = i == 0;
        // where it starts, how much it goes to the side, how long and how thick
        let (start, aside, long, thick) = [
            (p(-0.058, 0.47, 0.008), -0.75, 0.2, 0.021),
            (p(-0.054, 0.578, -0.002), -0.14, 0.235, 0.0175),
            (p(-0.017, 0.598, -0.004), -0.03, 0.268, 0.0185),
            (p(0.021, 0.592, -0.004), 0.08, 0.248, 0.0175),
            (p(0.056, 0.566, -0.002), 0.21, 0.19, 0.0145),
        ][i];
        let aside = aside + random(4 + i as i32) * 0.14;
        let mut from = start;
        let mut angle = bend * 0.45 - 0.08;
        let mut path = vec![
            (from - p(0.0, 0.03, 0.0), thick * 0.9),
            (from, thick * 1.12),
        ];
        for (joint, part) in [0.46, 0.31, 0.23].into_iter().enumerate() {
            let flat = vec3(aside.sin(), aside.cos(), 0.0);
            let way = flat * angle.cos() + vec3(0.0, 0.0, 1.0) * angle.sin();
            let back = flat * angle.sin() - vec3(0.0, 0.0, 1.0) * angle.cos();
            let to = from + way * (long * part);
            let size = thick * (1.0 - 0.13 * joint as f32);
            // thin in the middle of each bone, wide in the knuckles
            path.push((from.lerp(to, 0.5), size * 0.8));
            if joint < 2 {
                path.push((to, size * 0.98));
                model.ball(
                    to + back * (size * 0.45),
                    vec3(size * 0.75, size * 0.8, size * 0.7),
                    if far { 4 } else { 6 },
                    PALE,
                );
            } else {
                path.push((from.lerp(to, 0.88), size * 0.72));
                path.push((to, size * 0.3));
                // the nail grew too much
                let root = from.lerp(to, 0.52) + back * (size * 0.62);
                let end = to + way * (long * 0.075) + back * (size * 0.3);
                let nail = [
                    (root, size * 0.42),
                    (from.lerp(to, 0.9) + back * (size * 0.6), size * 0.5),
                    (end, size * 0.12),
                ];
                model.pipe(&nail, if far { 3 } else { 5 }, NAIL);
            }
            from = to;
            angle += bend * if thumb { 0.45 } else { 0.85 };
        }
        // the last bone is darker than the rest
        let last = path.len() - 3;
        model.pipe(&path[..=last], detail(8), PALE);
        model.pipe(&path[last..], detail(8), TIPS);
        if !thumb {
            let knuckle = start + p(0.0, 0.0, -0.014);
            model.ball(knuckle, p(0.017, 0.021, 0.014), detail(7), PALE);
        }
        // the tendon of each finger on the back of the hand
        let tendon = [
            (start + vec3(0.0, 0.0, -0.013), 0.006),
            (p(start.x * 0.6, 0.5, -0.034), 0.005),
            (p(start.x * 0.25, 0.41, -0.04), 0.003),
        ];
        if !thumb && !far {
            model.pipe(&tendon, 5, PALE);
        }
        // whose is it
        if pose == 3 && i == 3 {
            let at = path[1].0.lerp(path[2].0, 0.6);
            let ring: Vec<(Vec3, f32)> = (0..=9)
                .map(|k| {
                    let (sin, cos) = (k as f32 / 9.0 * std::f32::consts::TAU).sin_cos();
                    (at + vec3(cos * 0.0185, 0.0, sin * 0.0185), 0.005)
                })
                .collect();
            model.pipe(&ring, 5, GOLD);
        }
    }
}

/// what is only seen from close: the veins of the arm, a rope and the lines of the palm
/// it had to push the ground to come out
fn broken_ground(model: &mut Model, pose: usize, sides: usize) {
    let mound = [(0.15, -0.01), (0.1, 0.022), (0.066, 0.045), (0.05, 0.03)];
    model.turned(Vec3::default(), &mound, sides, EARTH);
    for i in 0..6 {
        let random = |k: i32| salted(k, 700 + pose as i32 * 20 + i) - 0.5;
        let (sin, cos) = (i as f32 * 1.05 + random(0) * 0.7).sin_cos();
        let far = 0.1 + random(1) * 0.05;
        let at = vec3(cos * far, 0.015, sin * far);
        let size = 0.018 + random(2) * 0.014;
        model.ball(at, vec3(size * 1.3, size, size), 4, EARTH);
    }
}

fn wrinkles(model: &mut Model, pose: usize) {
    let salt = 640 + pose as i32 * 20;
    let random = |k: i32| salted(k, salt) - 0.5;
    let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
    model.ball(p(0.03, 0.335, -0.012), p(0.014, 0.018, 0.014), 6, PALE);
    for (x, lean) in [(-0.011, -0.002), (0.008, 0.003)] {
        let tendon = [
            (p(x * 2.0, 0.16, 0.047), 0.004),
            (p(x, 0.3, 0.034), 0.006),
            (p(x + lean, 0.4, 0.03), 0.003),
        ];
        model.pipe(&tendon, 5, PALE);
    }
    // someone tied something there, or tried to stop it
    if pose != 0 {
        for i in 0..3 {
            let y = 0.245 + i as f32 * 0.013;
            let tilt = random(i) * 0.02;
            let ring: Vec<(Vec3, f32)> = (0..=10)
                .map(|k| {
                    let (sin, cos) = (k as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
                    (p(cos * 0.045, y + sin * tilt, sin * 0.045), 0.0062)
                })
                .collect();
            model.pipe(&ring, 5, ROPE);
        }
    }

    // the veins go up the arm and open on the back of the hand
    for (i, x) in [-0.03, -0.004, 0.026].into_iter().enumerate() {
        let bend = random(8 + i as i32) * 0.03;
        let vein = [
            (p(x * 1.3 + bend, 0.05, -0.056), 0.004),
            (p(x - bend, 0.16, -0.048), 0.006),
            (p(x * 0.7 + bend * 0.6, 0.29, -0.034), 0.005),
            (p(x * 0.8, 0.41, -0.043), 0.005),
            (p(x * 1.5, 0.51, -0.033), 0.003),
        ];
        model.pipe(&vein, 5, VEIN);
        let fork = [vein[3], (p(x * 0.8 + 0.02, 0.5, -0.034), 0.0025)];
        model.pipe(&fork, 4, VEIN);
    }
    model.ball(p(0.043, 0.46, 0.011), p(0.029, 0.064, 0.024), 8, PALE);
    // and lines that nobody could read
    for (from, knee, to) in [
        ((-0.05, 0.525), (-0.012, 0.52), (0.012, 0.43)),
        ((-0.055, 0.545), (0.0, 0.54), (0.05, 0.515)),
        ((-0.03, 0.572), (0.02, 0.552), (0.064, 0.558)),
    ] {
        let line = [from, knee, to].map(|(x, y)| {
            let inside = (1.0 - (x / 0.078f32).powi(2) - ((y - 0.5) / 0.108f32).powi(2)).max(0.0);
            (p(x, y, inside.sqrt() * 0.03 - 0.004), 0.0028)
        });
        model.pipe(&line, 4, BARK);
    }
}

/// a branch and everything that grows from it, size is its length and its thickness
fn branch(
    model: &mut Model,
    from: Vec3,
    way: Vec3,
    size: (f32, f32),
    depth: i32,
    bias: Vec3,
    (salt, name, far): (i32, i32, bool),
) {
    let (length, thick) = size;
    let to = from + way * length;
    let sides = [3, 3, 4, 6, 9][depth as usize];
    // the trunk grows wider near the ground and nothing is completely straight
    let foot = if name == 1 { 1.7 } else { 1.0 };
    let twist = |k: i32| (salted(name, salt + 500 + k) - 0.5) * length * 0.16;
    let knee = from.lerp(to, 0.45) + vec3(twist(0), 0.0, twist(1));
    if depth > 1 {
        let path = [
            (from, thick * foot),
            (from.lerp(knee, 0.35), thick * 1.02),
            (knee, thick * 0.8),
            (to, thick * 0.6),
        ];
        model.pipe(&path, sides, surface::BARK | BARK);
    } else if far && depth == 0 {
        let across = way
            .cross(bias + UP * 0.3 + vec3(0.1, 0.0, 0.2))
            .normalized()
            * thick;
        let out = across.cross(way);
        model.triangles.push(Triangle {
            corners: [from - across, from + across, to],
            // it is so thin that it has no back
            normals: [out, -out, out],
            color: BARK,
        });
    } else {
        model.stick(from, to, (thick, thick * 0.6), sides, BARK);
    }
    if depth == 0 {
        return;
    }

    let count = if salted(name, salt + 100) > 0.35 {
        3
    } else {
        2
    };
    for i in 0..count {
        let child = name * 3 + i;
        let random = |k: i32| (salted(child, salt + 200 + k) - 0.5) * 2.0;
        let bend = vec3(random(0), random(1) * 0.6 + 0.1, random(2)) * 0.85;
        let next = (way + bend + bias * 0.5).normalized();
        // the first one continues the branch and the others come out before its end
        let start = if i == 0 {
            to
        } else {
            from.lerp(to, 0.6 + 0.35 * salted(child, salt + 300))
        };
        let smaller = 0.55 + 0.25 * salted(child, salt + 400);
        let size = (length * smaller, thick * 0.58);
        branch(
            model,
            start,
            next,
            size,
            depth - 1,
            bias,
            (salt, child, far),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road::ROAD_HALF_WIDTH;

    #[test]
    fn a_hand_costs_as_much_as_a_tree() {
        let forest = Forest::new();
        let size = |i: usize| forest.models[i].triangles.len();
        assert!((0..KINDS.len() * VARIANTS).all(|i| size(i) < 5000));
        for (near, far) in forest.models.iter().zip(&forest.far) {
            let (near, far) = (near.triangles.len(), far.triangles.len());
            assert!(far <= near && far < 2300, "{near} {far}");
        }
    }

    #[test]
    fn nothing_grows_where_there_is_something_else() {
        let mut trees = Vec::new();
        for_each_near(0.0, 200.0, 9, &[], |tree| trees.push(tree.at));
        let at = trees[trees.len() / 2];
        let touches =
            |clear: &[(Vec3, f32)]| stay_out(&mut { at.x + 0.1 }, &mut { at.z }, 0.3, clear);
        assert!(touches(&[]) && !touches(&[(at, 1.0)]));
    }

    #[test]
    fn no_tree_grows_on_the_road_or_inside_a_place() {
        let mut count = 0;
        for row in -20..900 {
            for column in -25..25 {
                if let Some(tree) = tree_in(column, row) {
                    count += 1;
                    let side = (tree.at.x - road_center(tree.at.z)).abs();
                    assert!(side > ROAD_HALF_WIDTH + 3.0);
                }
            }
        }
        assert!(count > 3000, "{count}");
    }
}
