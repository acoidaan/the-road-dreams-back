use crate::around::Around;
use crate::biome::{Biome, biome};
use crate::camera::View;
use crate::ground::{ground_height, wetness};
use crate::random::{noise, salted2};
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::shapes::Model;
use crate::surface::RUSTY;
use crate::triangles::Screen;
use crate::vec3::{Basis, Vec3, vec3};

/// size of the squares where there can be one plant, in meters
const CELL: f32 = 1.5;
/// how many squares are looked at to each side
const CELLS: i32 = 19;
/// closer to the road there is only gravel, in meters
const CLEAR: f32 = 3.3;
const VARIANTS: usize = 4;

/// from here on the thin ones have less leaves, but wider, in meters
const FAR: f32 = 9.0;

/// something that grows in a square
#[derive(Clone, Copy)]
struct Plant {
    at: Vec3,
    model: usize,
    size: f32,
}

/// small things on the ground, only around the eyes
pub struct Grass {
    /// some different ones for each biome, in the order of the biomes
    models: Vec<Model>,
    /// the same ones for when they are far
    far: Vec<Model>,
    /// how far each one gets from its foot
    reach: Vec<f32>,
    around: Around<Option<Plant>>,
}

impl Grass {
    pub fn new() -> Grass {
        let kinds = [weeds, wheat, reeds, bones, stumps, snow, flower];
        let models: Vec<Model> = kinds
            .iter()
            .flat_map(|kind| (0..VARIANTS).map(move |i| kind(i as i32)))
            .collect();
        let mut far = models.clone();
        for i in 0..VARIANTS {
            far[Biome::Fields as usize * VARIANTS + i] = stalks(i as i32, 9, 2.1);
        }
        Grass {
            reach: models.iter().map(Model::reach).collect(),
            models,
            far,
            around: Around::new(CELLS, None),
        }
    }

    pub fn follow(&mut self, eye: Vec3) {
        let square = |x: f32| (x / CELL).floor() as i32;
        self.around.follow(square(eye.x), square(eye.z), plant);
    }

    /// time moves them with the wind
    /// clear says where nothing grows: some points, and how much space they need
    pub fn draw(&self, screen: &mut Screen, view: &View, time: f32, clear: &[(Vec3, f32)]) {
        for &Plant { at, model, size } in self.around.iter().flatten() {
            let gap = at - view.eye;
            let away = (gap.x * gap.x + gap.z * gap.z).sqrt();
            let far = away / (CELL * CELLS as f32);
            if far > 1.0 || !screen.sees(view, at, self.reach[model] * size * 1.2) {
                continue;
            }
            // the edge of the space is not a perfect circle
            let edge = size * 1.4;
            let cut = |&(point, space): &(Vec3, f32)| {
                (point.x - at.x).hypot(point.z - at.z) < space + edge
            };
            if clear.iter().any(cut) {
                continue;
            }
            // they come out of the ground instead of appearing
            // and they lie down where you are, instead of covering the eyes
            let clear = ((away - 0.7) / 1.3).clamp(0.12, 1.0);
            let size = size * ((1.0 - far) * 4.0).min(1.0);
            // bones, stumps and ice don't follow the wind
            let stiff = (3..6).contains(&(model / VARIANTS));
            let gust = (time * 1.3 + at.x * 0.35 + at.z * 0.2).sin() * 0.09;
            let sway = if stiff { 0.0 } else { gust + 0.05 };
            let turn = Basis::new(at.x * 5.0 + at.z * 3.0, 0.0);
            let sized = Basis {
                right: turn.right * size,
                up: vec3(sway, clear, sway * 0.4) * size,
                forward: turn.forward * size,
            };
            let models = if away > FAR { &self.far } else { &self.models };
            screen.model(view, &models[model], at, &sized);
        }
    }
}

fn plant(column: i32, row: i32) -> Option<Plant> {
    let random = |salt| salted2(column, row, salt);
    let x = (column as f32 + random(180)) * CELL;
    let z = (row as f32 + random(181)) * CELL;
    let side = (x - road_center(z)).abs();
    let land = biome(z);
    let patch = noise(x / 6.0, z / 6.0, 182);
    let chance = match land {
        Biome::Woods => patch * 0.9 - 0.1,
        // the wheat is a wall
        Biome::Fields => ((side - 3.7) * 0.8).min(1.0),
        Biome::Marsh => patch * 1.3 - 0.35,
        Biome::Wires => patch * 0.3 - 0.06,
        Biome::Ash => patch * 0.35 - 0.05,
        Biome::Frost => patch * 0.4 - 0.08,
        // there is a hole in the middle of each group, someone was lying there
        Biome::Bloom => ((0.32 - (patch - 0.5).abs()) * 4.0).min(0.85),
    };
    if side < CLEAR || random(183) > chance {
        return None;
    }
    // nothing grows inside the places
    let place = STRETCH * PLACE_EVERY as f32;
    if (z - (z / place).round() * place).abs() < 14.0 && side < 26.0 {
        return None;
    }
    // the reeds need the shore, not the middle of the water
    if land == Biome::Marsh && wetness(x, z) > 0.8 {
        return None;
    }
    let model = land as usize * VARIANTS + (random(184) * (VARIANTS as f32 - 0.01)) as usize;
    let at = vec3(x, ground_height(x, z) - 0.03, z);
    let tall = land == Biome::Bloom && random(186) < 0.12;
    let size = (0.75 + random(185) * 0.6) * if tall { 1.6 } else { 1.0 };
    Some(Plant { at, model, size })
}

/// a thin leaf that bends, two triangles
fn leaf(model: &mut Model, foot: Vec3, tip: Vec3, wide: f32, color: u32) {
    let across = vec3(tip.z - foot.z + 0.01, 0.0, foot.x - tip.x).normalized() * (wide / 2.0);
    let middle = foot.lerp(tip, 0.55) + vec3(0.0, (tip.y - foot.y) * 0.12, 0.0);
    model.triangle([foot - across, foot + across, middle], color);
    model.triangle([middle - across * 0.7, middle + across * 0.7, tip], color);
}

fn weeds(variant: i32) -> Model {
    let mut model = Model::default();
    for i in 0..7 {
        let random = |salt| salted2(i, variant, salt) - 0.5;
        let foot = vec3(random(190) * 0.3, 0.0, random(191) * 0.3);
        let tip = foot
            + vec3(
                random(192) * 0.5,
                0.28 + random(193) * 0.25,
                random(194) * 0.5,
            );
        let color = if i % 3 == 0 { 0x004A5038 } else { 0x00303828 };
        leaf(&mut model, foot, tip, 0.035, color);
    }
    model
}

fn wheat(variant: i32) -> Model {
    stalks(variant, 22, 1.0)
}

fn stalks(variant: i32, count: i32, wide: f32) -> Model {
    let mut model = Model::default();
    for i in 0..count {
        let random = |salt| salted2(i, variant, salt) - 0.5;
        let foot = vec3(random(195) * 1.6, 0.0, random(196) * 1.6);
        let high = 1.15 + random(197) * 0.35;
        let tip = foot + vec3(random(198) * 0.3, high, random(199) * 0.3);
        leaf(&mut model, foot, tip, 0.022 * wide, 0x00806030);
        // a dry leaf that falls to one side
        let knee = foot.lerp(tip, 0.35 + random(218) * 0.4);
        let end = knee + vec3(random(216) * 0.5, 0.06, random(217) * 0.5);
        leaf(&mut model, knee, end, 0.025 * wide, 0x00705428);
        // the ear bends with its own weight
        let ear = tip + vec3(random(198) * 0.16, 0.15, random(199) * 0.16);
        leaf(&mut model, tip, ear, 0.034 * wide, 0x00B08840);
        let whisker = ear + (ear - tip) * 0.7;
        leaf(
            &mut model,
            tip.lerp(ear, 0.4),
            whisker,
            0.012 * wide,
            0x00C8A050,
        );
    }
    model
}

fn reeds(variant: i32) -> Model {
    let mut model = Model::default();
    for i in 0..6 {
        let random = |salt| salted2(i, variant, salt) - 0.5;
        let foot = vec3(random(200) * 0.6, 0.0, random(201) * 0.6);
        let tip = foot
            + vec3(
                random(202) * 0.4,
                1.4 + random(203) * 0.7,
                random(204) * 0.4,
            );
        leaf(&mut model, foot, tip, 0.07, 0x00384840);
        if i < 2 {
            let head = tip - vec3(0.0, 0.25, 0.0);
            model.stick(head, tip, (0.035, 0.03), 5, 0x004A2C20);
        }
    }
    model
}

/// ribs and stones, the red land has eaten well
fn bones(variant: i32) -> Model {
    let mut model = Model::default();
    let bone = 0x00B0A498;
    if variant % 2 == 0 {
        for i in 0..4 {
            let z = i as f32 * 0.11;
            for side in [-1.0, 1.0] {
                let path = [
                    (vec3(0.0, 0.03, z), 0.014),
                    (vec3(side * 0.16, 0.14, z + 0.02), 0.012),
                    (vec3(side * 0.13, 0.3, z + 0.03), 0.006),
                ];
                model.pipe(&path, 4, bone);
            }
        }
    } else {
        for i in 0..3 {
            let random = |salt| salted2(i, variant, salt) - 0.5;
            let at = vec3(random(205) * 0.7, 0.02, random(206) * 0.7);
            let size = 0.1 + (random(207) + 0.5) * 0.14;
            model.ball(at, vec3(size, size * 0.6, size * 0.8), 4, 0x00483438);
        }
    }
    model
}

/// what is left after the fire
fn stumps(variant: i32) -> Model {
    let mut model = Model::default();
    let high = 0.15 + variant as f32 * 0.12;
    let trunk = [(0.16, 0.0), (0.1, 0.08), (0.09, high), (0.05, high + 0.09)];
    model.turned(Vec3::default(), &trunk, 6, RUSTY | 0x00242026);
    for i in 0..3 {
        let random = |salt| salted2(i, variant, salt) - 0.5;
        let foot = vec3(random(208) * 0.9, 0.0, random(209) * 0.9);
        let tip = foot + vec3(random(210) * 0.6, 0.25, random(211) * 0.6);
        model.stick(foot, tip, (0.018, 0.005), 3, 0x00343036);
    }
    model
}

/// snow over a stone, or a branch covered in ice
fn snow(variant: i32) -> Model {
    let mut model = Model::default();
    let white = 0x00D8DCEC;
    if variant % 2 == 0 {
        for i in 0..2 {
            let random = |salt| salted2(i, variant, salt) - 0.5;
            let at = vec3(random(220) * 0.8, 0.0, random(221) * 0.8);
            let size = 0.3 + random(222) * 0.25;
            model.ball(at, vec3(size, size * 0.45, size * 0.8), 6, white);
        }
    } else {
        for i in 0..5 {
            let random = |salt| salted2(i, variant, salt) - 0.5;
            let foot = vec3(random(223) * 0.2, 0.0, random(224) * 0.2);
            let knee = foot
                + vec3(
                    random(225) * 0.3,
                    0.3 + random(226) * 0.1,
                    random(227) * 0.3,
                );
            let tip = knee + vec3(random(228) * 0.5, 0.22, random(229) * 0.5);
            model.stick(foot, knee, (0.014, 0.011), 3, 0x00403C50);
            model.stick(knee, tip, (0.012, 0.004), 3, white);
        }
    }
    model
}

/// a flower as high as your chest, it looks at the road. One of each four has an eye
pub fn flower(variant: i32) -> Model {
    let mut model = Model::default();
    let random = |salt| salted2(variant, 7, salt) - 0.5;
    let stem = 0x00283C34;
    let top = vec3(
        random(230) * 0.3,
        0.95 + random(231) * 0.3,
        random(232) * 0.3,
    );
    let knee = vec3(-top.x * 0.5, top.y * 0.55, -top.z * 0.3);
    model.pipe(
        &[(Vec3::default(), 0.022), (knee, 0.018), (top, 0.013)],
        4,
        stem,
    );
    for side in [-1.0, 1.0] {
        let from = knee * (0.6 + side * 0.15);
        leaf(
            &mut model,
            from,
            from + vec3(side * 0.34, 0.16, 0.08),
            0.1,
            stem,
        );
    }
    let color = [0x00E070B0, 0x00B02C2C, 0x00E8D0E0, 0x00C04898][variant as usize % 4];
    // the face is tilted up
    let face = Basis::new(random(233) * 2.0, 0.55);
    for i in 0..6 {
        let (sin, cos) = (i as f32 / 6.0 * std::f32::consts::TAU).sin_cos();
        let point = |out: f32, wide: f32, front: f32| {
            top + face.apply(vec3(cos * out - sin * wide, sin * out + cos * wide, front))
        };
        // each petal is folded in the middle
        let (root, end) = (point(0.03, 0.0, 0.0), point(0.25, 0.0, 0.05));
        let ridge = point(0.15, 0.0, 0.07);
        for side in [-0.075, 0.075] {
            let edge = point(0.15, side, 0.03);
            model.triangle([root, edge, ridge], color);
            model.triangle([ridge, edge, end], color);
        }
    }
    let heart = top + face.forward * 0.02;
    if variant == 3 {
        model.ball(heart, vec3(0.06, 0.06, 0.05), 7, 0x00E8E4D8);
        let pupil = heart + face.forward * 0.045;
        model.ball(pupil, vec3(0.022, 0.022, 0.014), 5, 0x000C080E);
    } else {
        model.ball(heart, vec3(0.045, 0.045, 0.04), 5, 0x00C88A3A);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::COUNT;

    #[test]
    fn each_biome_has_its_own_and_the_road_is_clear() {
        let mut count = [0; COUNT];
        for row in 0..2700 {
            for column in -14..14 {
                if let Some(Plant { at, model, .. }) = plant(column, row) {
                    assert!((at.x - road_center(at.z)).abs() >= CLEAR);
                    count[model / VARIANTS] += 1;
                }
            }
        }
        assert!(count.iter().all(|&count| count > 100), "{count:?}");
    }
}
