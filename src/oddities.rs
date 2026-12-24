use crate::furniture;
use crate::random::salted;
use crate::shapes::{Model, Slice};
use crate::spanish::said;
use crate::surface::{BOARDS, BRICK, CLOTH, PLASTER, RUSTY};
use crate::triangles::{GLOW, PAINT};
use crate::vec3::{Basis, UP, Vec3, vec3};

// the smaller things that are next to the road, all of them look at +z

const WOOD: u32 = 0x004A3224;
const METAL: u32 = 0x00747080;
const DARK: u32 = 0x00201C28;
const PAPER: u32 = 0x00E8E4D8;
const WARM: u32 = 0x00F6DC96;
/// letters are written towards the eyes, so for them the right is the other way
const LEFT: Vec3 = vec3(-1.0, 0.0, 0.0);

fn slices<const N: usize>(list: [(f32, f32, f32, f32); N]) -> [Slice; N] {
    list.map(|(z, y, wide, high)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, high),
    })
}

/// words around a point, smaller if they are too wide
pub fn text(model: &mut Model, words: &str, middle: Vec3, wide: f32, dot: f32, color: u32) {
    let words = said(words);
    let long = (words.chars().count() * 6 - 1) as f32;
    let dot = (wide / long).min(dot);
    let at = middle + vec3(long * dot / 2.0, -3.5 * dot, 0.0);
    model.letters(words, at, LEFT, UP, dot, color);
}

/// a piano that nobody has covered from the rain
pub fn piano() -> Model {
    let mut m = Model::default();
    m.soft_block(Vec3::default(), vec3(1.5, 1.24, 0.42), 0.03, BOARDS | WOOD);
    m.soft_block(vec3(0.0, 1.22, 0.02), vec3(1.58, 0.05, 0.5), 0.015, WOOD);
    m.soft_block(vec3(0.0, 0.6, 0.34), vec3(1.5, 0.1, 0.32), 0.02, WOOD);
    m.block(vec3(0.0, 0.7, 0.36), vec3(1.3, 0.02, 0.2), PAPER);
    for i in 0..36 {
        let x = -0.63 + i as f32 * 0.0361;
        m.block(vec3(x, 0.715, 0.42), vec3(0.003, 0.006, 0.09), DARK);
        // two together, three together
        if matches!(i % 7, 0 | 1 | 3 | 4 | 5) {
            m.block(vec3(x + 0.036, 0.72, 0.32), vec3(0.02, 0.018, 0.11), DARK);
        }
    }
    for x in [-0.7, 0.7] {
        m.turned(
            vec3(x, 0.0, 0.44),
            &[(0.05, 0.0), (0.03, 0.08), (0.045, 0.3), (0.03, 0.6)],
            8,
            WOOD,
        );
    }
    // the music, with the notes washed
    m.block(vec3(0.0, 0.86, 0.225), vec3(0.42, 0.28, 0.01), PAPER);
    for i in 0..5 {
        let y = 0.91 + i as f32 * 0.045;
        m.block(vec3(0.0, y, 0.232), vec3(0.36, 0.004, 0.002), METAL);
    }
    // two candles, and one still burns
    for (x, on) in [(-0.55, true), (0.55, false)] {
        let foot = vec3(x, 1.27, 0.1);
        m.turned(foot, &[(0.05, 0.0), (0.015, 0.02), (0.018, 0.14)], 8, PAPER);
        if on {
            m.wedge(
                foot + vec3(0.0, 0.14, 0.0),
                vec3(0.02, 0.05, 0.02),
                0.1,
                GLOW | WARM,
            );
        }
    }
    m
}

/// clothes on a line, all the same size
pub fn laundry() -> Model {
    let mut m = Model::default();
    for x in [-3.0, 3.0] {
        m.stick(vec3(x, 0.0, 0.0), vec3(x, 2.1, 0.0), (0.05, 0.04), 6, WOOD);
        m.stick(
            vec3(x, 2.0, -0.35),
            vec3(x, 2.0, 0.35),
            (0.025, 0.025),
            5,
            WOOD,
        );
    }
    for z in [-0.3, 0.3] {
        let line: Vec<(Vec3, f32)> = (0..=8)
            .map(|i| {
                let t = i as f32 / 4.0 - 1.0;
                (vec3(t * 3.0, 1.86 + t * t * 0.14, z), 0.006)
            })
            .collect();
        m.pipe(&line, 4, PAPER);
    }
    for i in 0..9 {
        let random = |salt| salted(i, salt) - 0.5;
        let z = if i % 2 == 0 { -0.3 } else { 0.3 };
        let x = -2.5 + i as f32 * 0.62;
        let top = 1.84 + (x / 3.0) * (x / 3.0) * 0.14;
        let color = CLOTH | [PAPER, 0x00586450, 0x00687080, 0x00806058][i as usize % 4];
        let blow = random(370) * 0.25;
        let p = |dx: f32, down: f32| vec3(x + dx, top - down, z + blow * down);
        if i == 6 {
            // a dress much longer than the others
            m.quad(
                [p(-0.18, 0.0), p(0.18, 0.0), p(0.42, 1.5), p(-0.42, 1.5)],
                color,
            );
            continue;
        }
        m.quad(
            [p(-0.24, 0.0), p(0.24, 0.0), p(0.23, 0.72), p(-0.23, 0.72)],
            color,
        );
        for side in [-1.0, 1.0] {
            let arm = [
                p(side * 0.23, 0.0),
                p(side * 0.23, 0.17),
                p(side * 0.4, 0.62),
                p(side * 0.52, 0.56),
            ];
            m.quad(arm, color);
            m.block(p(side * 0.2, -0.02), vec3(0.015, 0.07, 0.03), WOOD);
        }
        m.stick(p(0.0, 0.02), p(0.0, 0.7), (0.004, 0.004), 3, DARK);
    }
    m
}

/// a cradle that someone is still rocking
pub fn cradle() -> Model {
    let mut m = Model::default();
    m.block(vec3(0.0, 0.45, 0.0), vec3(0.7, 0.12, 1.2), CLOTH | PAPER);
        for x in [-0.35, 0.35] {
        // two legs, and the wood that joins them
        for z in [-0.6, 0.6] {
                    m.block(vec3(x, 0.1, z), vec3(0.06, 0.9, 0.06), BOARDS | WOOD);
        }
        m.block(vec3(x, 0.92, 0.0), vec3(0.05, 0.06, 1.2), BOARDS | WOOD);
        // the bars
        for i in 0..7 {
            let z = -0.45 + i as f32 * 0.15;
            m.block(vec3(x, 0.45, z), vec3(0.025, 0.47, 0.025), BOARDS | WOOD);
        }
    }
        // the head and the feet, a bit higher
    for z in [-0.6, 0.6] {
        m.block(vec3(0.0, 1.0, z), vec3(0.76, 0.06, 0.05), BOARDS | WOOD);
        for i in 0..4 {
            let x = -0.21 + i as f32 * 0.14;
            m.block(vec3(x, 0.45, z), vec3(0.025, 0.55, 0.025), BOARDS | WOOD);
        }
    }
    // two curved woods under the legs, to rock
    for x in [-0.35, 0.35] {
        let curve = [
            (vec3(x, 0.18, -0.8), 0.03),
            (vec3(x, 0.08, -0.45), 0.03),
            (vec3(x, 0.05, 0.0), 0.03),
            (vec3(x, 0.08, 0.45), 0.03),
            (vec3(x, 0.18, 0.8), 0.03),
        ];
        m.pipe(&curve, 6, WOOD);
    }
    m
}

/// a bath with water, in the middle of nowhere
pub fn bath() -> Model {
    let mut m = Model::default();
    let white = PAINT | 0x00C8C4BC;
    let hull = slices([
        (-0.8, 0.42, 0.24, 0.14),
        (-0.72, 0.38, 0.34, 0.2),
        (-0.3, 0.36, 0.39, 0.23),
        (0.4, 0.36, 0.39, 0.23),
        (0.75, 0.4, 0.33, 0.19),
        (0.86, 0.46, 0.22, 0.11),
    ]);
    m.body(&hull, UP, 0.35, 18, white);
    let edge: Vec<(Vec3, f32)> = (0..=24)
        .map(|i| {
            let (sin, cos) = (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos();
            (vec3(cos * 0.4, 0.57, 0.03 + sin * 0.87), 0.035)
        })
        .collect();
    m.pipe(&edge, 7, white);
    m.turned(
        vec3(0.0, 0.575, 0.03),
        &[(0.37, 0.0), (0.0, 0.004)],
        18,
        PAINT | 0x00283C44,
    );
    for (x, z) in [(-0.27, -0.5), (0.27, -0.5), (-0.27, 0.55), (0.27, 0.55)] {
        m.stick(
            vec3(x * 1.1, 0.0, z),
            vec3(x, 0.2, z * 0.9),
            (0.045, 0.03),
            6,
            RUSTY | METAL,
        );
    }
    let tap = [
        (vec3(0.0, 0.4, -0.92), 0.02),
        (vec3(0.0, 0.82, -0.92), 0.02),
        (vec3(0.0, 0.88, -0.86), 0.02),
        (vec3(0.0, 0.8, -0.74), 0.018),
    ];
    m.pipe(&tap, 7, PAINT | METAL);
    // a towel on the edge, and a hand that has just left it
    m.block(
        vec3(0.42, 0.3, 0.3),
        vec3(0.02, 0.32, 0.36),
        CLOTH | 0x00704048,
    );
    m
}

/// a piece of a hotel with a door that goes down
pub fn lift() -> Model {
    let mut m = Model::default();
    m.block(
        vec3(0.0, 0.0, -0.75),
        vec3(2.3, 2.7, 1.4),
        PLASTER | 0x00706860,
    );
    m.block(
        vec3(0.0, 0.0, 0.0),
        vec3(1.36, 2.2, 0.14),
        PAINT | 0x00504C58,
    );
    for side in [-1.0, 1.0] {
        // they don't close completely
        let x = side * 0.32;
        m.soft_block(
            vec3(x, 0.03, 0.06),
            vec3(0.6, 2.06, 0.05),
            0.01,
            PAINT | 0x00807C88,
        );
        for i in 0..3 {
            let line = vec3(x - 0.16 + i as f32 * 0.16, 0.15, 0.087);
            m.block(line, vec3(0.01, 1.8, 0.004), DARK);
        }
    }
    m.block(vec3(0.0, 0.03, 0.055), vec3(0.04, 2.06, 0.04), GLOW | WARM);
    m.block(vec3(0.0, 2.28, -0.02), vec3(0.56, 0.24, 0.06), DARK);
    text(
        &mut m,
        "-412",
        vec3(0.0, 2.4, 0.02),
        0.4,
        0.018,
        GLOW | 0x00B02C2C,
    );
    m.soft_block(
        vec3(0.9, 1.0, -0.04),
        vec3(0.14, 0.26, 0.04),
        0.01,
        PAINT | METAL,
    );
    m.ball(
        vec3(0.9, 1.17, -0.015),
        vec3(0.026, 0.026, 0.012),
        7,
        GLOW | WARM,
    );
    m.ball(vec3(0.9, 1.09, -0.015), vec3(0.026, 0.026, 0.012), 7, DARK);
    m
}

/// a post with too many places
pub fn signs() -> Model {
    let mut m = Model::default();
    m.stick(
        Vec3::default(),
        vec3(0.0, 3.3, 0.0),
        (0.06, 0.05),
        7,
        RUSTY | METAL,
    );
    let places = [
        ("HOME  0", 0.5, 1.0),
        ("HOME  412", -0.35, -1.0),
        ("THE SEA", 0.15, 1.0),
        ("NOT YET  7", -0.2, -1.0),
        ("YOU  3", 0.6, 1.0),
        ("BACK  -4", -0.55, -1.0),
        ("HERE  1", 0.05, 1.0),
    ];
    for (i, (words, turn, side)) in places.into_iter().enumerate() {
        let mut board = Model::default();
        let color = PAINT | [PAPER, 0x00587060, 0x00B0A890][i % 3];
        let ink = if i % 3 == 1 { PAPER } else { DARK };
        board.block(vec3(side * 0.62, 0.0, 0.0), vec3(1.1, 0.26, 0.03), color);
        // the point of the arrow
        let tip = vec3(side * 1.36, 0.13, 0.0);
        for z in [-0.015, 0.015] {
            let z = vec3(0.0, 0.0, z);
            let (low, high) = (vec3(side * 1.17, 0.0, 0.0), vec3(side * 1.17, 0.26, 0.0));
            board.triangle([low + z, tip + z, high + z], color);
        }
        text(
            &mut board,
            words,
            vec3(side * 0.62, 0.13, 0.02),
            0.94,
            0.022,
            ink,
        );
        let y = 1.15 + i as f32 * 0.3;
        m.add(&board, vec3(0.0, y, 0.0), &Basis::new(turn, 0.0));
    }
    m
}

/// where the two swings hang from
pub fn swing_frame() -> Model {
    let mut m = Model::default();
    for x in [-1.7, 1.7] {
        for z in [-0.75, 0.75] {
            let color = PAINT | 0x00704038;
            m.stick(
                vec3(x * 1.08, 0.0, z),
                vec3(x, 2.4, 0.0),
                (0.045, 0.045),
                7,
                color,
            );
        }
    }
    m.stick(
        vec3(-1.8, 2.4, 0.0),
        vec3(1.8, 2.4, 0.0),
        (0.045, 0.045),
        7,
        PAINT | 0x00704038,
    );
    m
}

/// one seat, 0 is where the chains hang from
pub fn swing() -> Model {
    let mut m = Model::default();
    for x in [-0.22, 0.22] {
        m.stick(
            vec3(x, 0.0, 0.0),
            vec3(x, -1.9, 0.0),
            (0.03, 0.03),
            4,
            METAL,
        );
    }
    m.soft_block(vec3(0.0, -1.94, 0.0), vec3(0.5, 0.04, 0.2), 0.01, WOOD);
    m
}

/// pairs of shoes in a row, tidy, all of them look at the road
pub fn shoes() -> Model {
    let mut m = Model::default();
    for i in 0..18 {
        let pair = i / 2;
        let random = |salt| salted(pair, salt);
        let size = if pair == 5 {
            0.6
        } else {
            0.95 + random(371) * 0.15
        };
        let color =
            PAINT | [0x00302824, DARK, 0x00584038, 0x00702C30, 0x00807870][pair as usize % 5];
        let x = pair as f32 * 0.42 - 1.7 + (i % 2) as f32 * 0.14;
        let turn = Basis::new((random(372) - 0.5) * 0.15, 0.0);
        let mut one = Model::default();
        let leather = slices([
            (-0.12, 0.07, 0.034, 0.055),
            (-0.04, 0.065, 0.04, 0.055),
            (0.05, 0.045, 0.045, 0.038),
            (0.13, 0.033, 0.036, 0.022),
        ])
        .map(|slice| Slice {
            at: slice.at * size,
            half: (slice.half.0 * size, slice.half.1 * size),
        });
        one.body(&leather, UP, 0.2, 9, color);
        one.ball(
            vec3(0.0, 0.122, -0.07) * size,
            vec3(0.027, 0.006, 0.04) * size,
            6,
            0x000C080E,
        );
        m.add(&one, vec3(x, 0.05, 0.0), &turn);
    }
    m
}

/// a wall that has nothing behind, covered with clocks
pub fn clocks() -> Model {
    let mut m = Model::default();
    m.block(
        vec3(0.0, 0.0, -0.1),
        vec3(4.4, 3.0, 0.18),
        PLASTER | 0x006C6458,
    );
    m.block(vec3(0.0, 0.0, 0.0), vec3(4.4, 0.16, 0.04), WOOD);
    for i in 0..13 {
        let random = |salt| salted(i, salt) - 0.5;
        let x = (i % 5) as f32 * 0.86 - 1.72 + (i / 5 % 2) as f32 * 0.4;
        let at = vec3(x, 0.8 + (i / 5) as f32 * 0.76 + random(373) * 0.16, 0.0);
        let size = 0.75 + random(374) * 0.6;
        let turn = Basis {
            right: vec3(size, 0.0, 0.0),
            up: UP * size,
            forward: vec3(0.0, 0.0, 1.0),
        };
        m.add(&furniture::clock(), at, &turn);
    }
    m
}

/// it holds itself in the air, 0 is the end of its handle
pub fn umbrella(color: u32) -> Model {
    let mut m = Model::default();
    let hook = [
        (vec3(0.08, 0.06, 0.0), 0.012),
        (vec3(0.07, 0.0, 0.0), 0.013),
        (vec3(0.02, -0.02, 0.0), 0.013),
        (vec3(0.0, 0.04, 0.0), 0.012),
        (vec3(0.0, 0.85, 0.0), 0.009),
    ];
    m.pipe(&hook, 6, WOOD);
    let cloth = [(0.56, 0.55), (0.5, 0.68), (0.3, 0.8), (0.0, 0.86)];
    m.turned(Vec3::default(), &cloth, 8, CLOTH | color);
    let under = [(0.55, 0.55), (0.0, 0.8)];
    m.turned(Vec3::default(), &under, 8, DARK);
    m
}

/// something that should be in the sea, 11 meters long
pub fn whale() -> Model {
    let mut m = Model::default();
    let skin = PAINT | 0x00343A48;
    let body = slices([
        (-6.4, 0.55, 0.14, 0.12),
        (-5.0, 0.62, 0.36, 0.34),
        (-3.0, 0.95, 0.95, 0.8),
        (-0.5, 1.25, 1.5, 1.24),
        (2.0, 1.3, 1.62, 1.32),
        (3.8, 1.15, 1.4, 1.1),
        (4.9, 0.95, 0.9, 0.7),
        (5.3, 0.85, 0.4, 0.34),
    ]);
    m.body(&body, UP, 0.12, 22, skin);
    // the pale skin under the mouth has lines
    for i in 0..9 {
        let x = (i as f32 - 4.0) * 0.26;
        let line = [
            (vec3(x * 1.1, 0.28 + x.abs() * 0.18, -0.6), 0.03),
            (vec3(x * 1.2, 0.2 + x.abs() * 0.24, 2.2), 0.06),
            (vec3(x * 0.8, 0.5 + x.abs() * 0.1, 4.8), 0.03),
        ];
        m.pipe(&line, 5, 0x00888890);
    }
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, z);
        let mouth = [
            (p(0.1, 0.92, 5.38), 0.03),
            (p(0.95, 0.95, 4.75), 0.035),
            (p(1.5, 1.05, 3.5), 0.035),
            (p(1.62, 1.35, 2.7), 0.02),
        ];
        m.pipe(&mouth, 5, DARK);
        // the eye is open, and it is looking at the road
        m.ball(p(1.56, 1.45, 2.95), vec3(0.09, 0.12, 0.15), 8, 0x00585058);
        m.ball(
            p(1.62, 1.46, 2.96),
            vec3(0.05, 0.075, 0.075),
            7,
            GLOW | 0x00B0A070,
        );
        m.ball(
            p(1.665, 1.46, 2.97),
            vec3(0.015, 0.05, 0.022),
            6,
            0x00080608,
        );
        let fin = [
            p(1.3, 0.7, 1.9),
            p(1.4, 0.5, 0.9),
            p(2.9, 0.12, -0.5),
            p(2.6, 0.2, 0.6),
        ];
        m.quad(fin, skin);
        let tail = [
            p(0.0, 0.6, -6.0),
            p(0.0, 0.55, -6.9),
            p(1.7, 0.42, -7.6),
            p(1.3, 0.5, -6.5),
        ];
        m.quad(tail, skin);
    }
    // what has grown on it
    for i in 0..22 {
        let random = |salt| salted(i, salt) - 0.5;
        let z = random(375) * 6.0 + 1.2;
        let (sin, cos) = (random(376) * 2.2).sin_cos();
        let at = vec3(sin * 1.5, 1.28 + cos * 1.22, z);
        m.ball(at, vec3(0.07, 0.05, 0.07), 4, 0x00908C84);
    }
    m
}

/// a car with its engine to the air, nobody came to help
pub fn broken_car(m: &mut Model, color: u32, turn: &Basis) {
    let mut car = crate::car::outside(color);
    let hood = [
        vec3(-0.68, 0.98, 0.95),
        vec3(0.68, 0.98, 0.95),
        vec3(0.62, 1.72, 1.42),
        vec3(-0.62, 1.72, 1.42),
    ];
    car.quad(hood, PAINT | color);
    car.stick(
        vec3(0.55, 0.85, 1.5),
        vec3(0.5, 1.55, 1.32),
        (0.012, 0.012),
        4,
        METAL,
    );
    // what should be under it
    car.soft_block(
        vec3(0.0, 0.86, 1.35),
        vec3(0.7, 0.13, 0.6),
        0.03,
        RUSTY | METAL,
    );
    let hose = [
        (vec3(-0.3, 0.95, 1.1), 0.03),
        (vec3(-0.1, 1.06, 1.25), 0.03),
        (vec3(0.25, 0.96, 1.5), 0.03),
    ];
    car.pipe(&hose, 6, DARK);
    for x in [-0.72, 0.72] {
        car.ball(
            vec3(x, 0.8, -1.99),
            vec3(0.07, 0.05, 0.03),
            6,
            GLOW | 0x00E08020,
        );
    }
    m.add(&car, Vec3::default(), turn);
}

/// a bag for someone who is leaving
pub fn suitcase(color: u32) -> Model {
    let mut m = Model::default();
    m.soft_block(
        vec3(0.0, 0.02, 0.0),
        vec3(0.56, 0.4, 0.18),
        0.03,
        PAINT | color,
    );
    for x in [-0.16, 0.16] {
        m.block(vec3(x, 0.02, 0.0), vec3(0.03, 0.405, 0.186), DARK);
    }
    let handle = [
        (vec3(-0.07, 0.41, 0.0), 0.012),
        (vec3(-0.06, 0.46, 0.0), 0.012),
        (vec3(0.06, 0.46, 0.0), 0.012),
        (vec3(0.07, 0.41, 0.0), 0.012),
    ];
    m.pipe(&handle, 5, DARK);
    m
}

/// a piece of cardboard with what they want, stuck in the ground
pub fn cardboard(words: &[&str]) -> Model {
    let mut m = Model::default();
    m.stick(
        vec3(0.0, 0.0, -0.02),
        vec3(0.0, 1.2, -0.02),
        (0.018, 0.018),
        5,
        WOOD,
    );
    m.block(vec3(0.0, 0.7, 0.0), vec3(0.95, 0.62, 0.012), 0x00907048);
    for (i, line) in words.iter().enumerate() {
        let y = 1.16 - i as f32 * 0.2;
        text(&mut m, line, vec3(0.0, y, 0.009), 0.85, 0.022, DARK);
    }
    m
}

/// two eyes that shine, and nothing around them
pub fn eyes(apart: f32) -> Model {
    let mut m = Model::default();
    for x in [-1.0, 1.0] {
        let at = vec3(x * apart, 0.0, 0.0);
        m.ball(at, vec3(0.075, 0.05, 0.045), 6, GLOW | 0x00F6DC96);
        m.ball(
            at + vec3(0.0, 0.0, 0.022),
            vec3(0.011, 0.028, 0.014),
            5,
            0x00080608,
        );
    }
    m
}

/// a cloth over bones of wood, it has been standing here for many winters
pub fn scarecrow(coat: u32, yours: bool) -> Model {
    let mut m = Model::default();
    let straw = 0x00B08840;
    m.stick(
        vec3(0.0, -0.2, -0.06),
        vec3(0.02, 1.6, -0.06),
        (0.04, 0.035),
        6,
        WOOD,
    );
    m.stick(
        vec3(-0.86, 1.36, -0.05),
        vec3(0.86, 1.42, -0.05),
        (0.027, 0.024),
        6,
        WOOD,
    );
    // trousers without feet, one leg is shorter
    for (x, low) in [(-0.1, 0.42), (0.11, 0.3)] {
        let leg = [
            (vec3(x * 1.35, low, 0.02), 0.085),
            (vec3(x * 1.2, 0.6, 0.01), 0.088),
            (vec3(x, 0.92, 0.0), 0.105),
        ];
        m.pipe(&leg, 8, 0x00383844);
        for i in 0..5 {
            let random = |salt| salted(i + (low * 90.0) as i32, salt) - 0.5;
            let from = vec3(x * 1.35, low + 0.03, 0.02);
            let to = from
                + vec3(
                    random(377) * 0.13,
                    -0.12 - random(378) * 0.08,
                    random(379) * 0.13,
                );
            m.stick(from, to, (0.012, 0.004), 3, straw);
        }
    }
    // the coat, open at the bottom
    let trunk = [
        (0.66, 0.0, 0.25, 0.15),
        (0.86, 0.0, 0.21, 0.14),
        (1.12, 0.01, 0.22, 0.15),
        (1.34, 0.0, 0.24, 0.13),
        (1.44, -0.02, 0.1, 0.08),
    ]
    .map(|(y, z, wide, deep)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, deep),
    });
    m.body(&trunk, vec3(0.0, 0.0, 1.0), 0.3, 12, coat);
    m.stick(
        vec3(0.0, 0.7, 0.15),
        vec3(0.0, 1.36, 0.13),
        (0.008, 0.008),
        4,
        DARK,
    );
    for y in [0.84, 1.0, 1.16] {
        m.ball(vec3(0.03, y, 0.155), vec3(0.016, 0.016, 0.008), 5, PAPER);
    }
    m.block(vec3(-0.12, 0.8, 0.135), vec3(0.11, 0.1, 0.02), 0x00705040);
    let rope = [-1.0, 0.0, 1.0].map(|x: f32| (vec3(x * 0.2, 0.9, 0.15 - x.abs() * 0.09), 0.014));
    m.pipe(&rope, 5, 0x00907048);
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, z);
        // the sleeves hang from the wood
        let sleeve = [
            (p(0.16, 1.32, -0.02), 0.1),
            (p(0.42, 1.31, -0.03), 0.09),
            (p(0.7, 1.29, -0.04), 0.095),
            (p(0.76, 1.29, -0.04), 0.1),
        ];
        m.pipe(&sleeve, 9, coat);
        let rags = [
            p(0.4, 1.24, -0.03),
            p(0.72, 1.2, -0.04),
            p(0.62, 0.98, -0.02),
            p(0.5, 1.06, -0.03),
        ];
        m.quad(rags, coat);
        for i in 0..9 {
            let random = |salt| salted(i + side as i32 * 20, salt) - 0.5;
            let tip = p(
                1.0 + random(380) * 0.12,
                1.3 + random(381) * 0.34,
                random(382) * 0.24,
            );
            m.stick(p(0.74, 1.32, -0.04), tip, (0.014, 0.004), 3, straw);
        }
    }
    // a sack for the head, tied at the neck
    let sack = 0x00A08C68;
    m.ball(vec3(0.0, 1.64, 0.0), vec3(0.135, 0.175, 0.14), 10, sack);
    m.turned(
        vec3(0.0, 1.4, 0.0),
        &[(0.1, 0.0), (0.05, 0.06), (0.09, 0.12)],
        9,
        sack,
    );
    if yours {
        // it has a face, and it is not painted
        let skin = 0x00A88470;
        m.ball(vec3(0.0, 1.62, 0.035), vec3(0.108, 0.15, 0.115), 10, skin);
        m.ball(vec3(0.0, 1.61, 0.15), vec3(0.018, 0.036, 0.024), 6, skin);
    }
    for side in [-1.0, 1.0] {
        let eye = vec3(side * 0.05, 1.67, 0.132);
        m.ball(eye, vec3(0.023, 0.026, 0.012), 6, 0x000C080E);
        if yours {
            m.ball(
                eye + vec3(0.0, 0.0, 0.012),
                vec3(0.008, 0.01, 0.006),
                5,
                PAPER,
            );
        }
    }
    let smile: Vec<(Vec3, f32)> = (0..7)
        .map(|i| {
            let t = i as f32 / 3.0 - 1.0;
            (
                vec3(t * 0.075, 1.555 + t * t * 0.022, 0.136 - t * t * 0.02),
                0.005,
            )
        })
        .collect();
    m.pipe(&smile, 4, DARK);
    for (point, _) in &smile {
        m.stick(
            *point - UP * 0.016,
            *point + UP * 0.016,
            (0.0035, 0.0035),
            3,
            DARK,
        );
    }
    // straw that comes out, and a hat that has lost its shape
    for i in 0..12 {
        let random = |salt| salted(i, salt) - 0.5;
        let (sin, cos) = (i as f32 * 0.53).sin_cos();
        let from = vec3(cos * 0.11, 1.74, sin * 0.11);
        let to = from + vec3(cos * 0.09, -0.13 - random(383) * 0.1, sin * 0.09);
        m.stick(from, to, (0.009, 0.004), 3, straw);
    }
    let hat = [
        (0.27, -0.035),
        (0.25, 0.0),
        (0.14, 0.015),
        (0.13, 0.1),
        (0.09, 0.17),
        (0.0, 0.185),
    ];
    m.add(
        &{
            let mut felt = Model::default();
            felt.turned(Vec3::default(), &hat, 13, 0x00302824);
            felt.turned(
                vec3(0.0, 0.016, 0.0),
                &[(0.142, 0.0), (0.138, 0.03)],
                13,
                0x00802424,
            );
            felt
        },
        vec3(0.0, 1.74, -0.01),
        &Basis::new(0.3, -0.12),
    );
    m
}

/// someone from a shop window, without a face, and each one with its own arms
pub fn mannequin(number: i32) -> Model {
    let mut m = Model::default();
    let skin = PAINT | 0x00807468;
    m.turned(
        Vec3::default(),
        &[(0.24, 0.0), (0.22, 0.025), (0.0, 0.03)],
        14,
        METAL,
    );
    for side in [-1.0, 1.0] {
        let step = side * 0.05;
        let leg = [
            (vec3(side * 0.085, 0.98, 0.0), 0.082),
            (vec3(side * 0.095, 0.72, 0.012), 0.068),
            (vec3(side * 0.09, 0.5, step * 0.5 + 0.01), 0.05),
            (vec3(side * 0.09, 0.34, step * 0.8 - 0.01), 0.05),
            (vec3(side * 0.09, 0.09, step), 0.03),
        ];
        m.pipe(&leg, 9, skin);
        m.ball(
            vec3(side * 0.09, 0.055, step + 0.05),
            vec3(0.036, 0.03, 0.1),
            8,
            skin,
        );
        // the line where the leg can be taken off
        let ring = [(0.0, 0.0), (0.085, 0.0), (0.085, 0.006), (0.0, 0.006)];
        m.turned(vec3(side * 0.088, 0.86, 0.004), &ring, 10, DARK);
    }
    let trunk = [
        (0.9, 0.0, 0.15, 0.1),
        (1.0, -0.005, 0.155, 0.105),
        (1.14, 0.0, 0.118, 0.085),
        (1.32, 0.01, 0.15, 0.105),
        (1.43, 0.0, 0.17, 0.085),
        (1.49, -0.005, 0.07, 0.055),
        (1.58, 0.0, 0.043, 0.043),
    ]
    .map(|(y, z, wide, deep)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, deep),
    });
    m.body(&trunk, vec3(0.0, 0.0, 1.0), 0.1, 14, skin);
    m.ball(vec3(0.0, 1.68, 0.012), vec3(0.075, 0.115, 0.092), 12, skin);
    // elbows and hands: at rest, pointing at you, and covering the eyes it doesn't have
    let arms: [[(f32, f32, f32); 2]; 2] = match number.rem_euclid(3) {
        0 => [[(0.24, 1.14, 0.0), (0.25, 0.9, 0.07)]; 2],
        1 => [
            [(0.24, 1.15, 0.02), (0.22, 0.92, 0.12)],
            [(0.2, 1.4, 0.26), (0.13, 1.42, 0.54)],
        ],
        _ => [[(0.25, 1.36, 0.17), (0.07, 1.68, 0.16)]; 2],
    };
    for (side, [elbow, hand]) in [-1.0, 1.0].into_iter().zip(arms) {
        let at = |(x, y, z): (f32, f32, f32)| vec3(x * side, y, z);
        let arm = [
            (vec3(side * 0.165, 1.42, 0.0), 0.05),
            (at(elbow), 0.036),
            (at(hand), 0.022),
        ];
        m.pipe(&arm, 8, skin);
        m.ball(arm[0].0, vec3(0.055, 0.055, 0.055), 8, skin);
        m.ball(arm[1].0, vec3(0.038, 0.038, 0.038), 7, skin);
        let reach = (arm[2].0 - arm[1].0).normalized();
        let palm = arm[2].0 + reach * 0.05;
        m.ball(palm, vec3(0.032, 0.045, 0.032), 7, skin);
        for i in 0..4 {
            let from = palm + vec3((i as f32 - 1.5) * 0.013, 0.0, 0.0);
            m.stick(from, from + reach * 0.11, (0.008, 0.006), 5, skin);
        }
    }
    m
}

/// a window with a bit of its wall, and on the other side it is not night
pub fn window() -> Model {
    let mut m = Model::default();
    let wall = PLASTER | 0x00706860;
    m.block(Vec3::default(), vec3(2.3, 0.9, 0.22), wall);
    m.block(vec3(0.0, 2.2, 0.0), vec3(2.0, 0.3, 0.22), wall);
    for x in [-0.95, 0.95] {
        m.block(vec3(x, 0.9, 0.0), vec3(0.34, 1.3, 0.22), wall);
    }
    // where it was cut from the house
    for i in 0..9 {
        let own = |salt| salted(i, salt) - 0.5;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let at = vec3(side * (1.1 + own(420) * 0.14), 0.1 + i as f32 * 0.2, 0.0);
        m.block(at, vec3(0.24, 0.13, 0.2), 0x00683C34);
    }
    // the day, one stripe above the other
    for (i, color) in [0x00E8D890, 0x00D8E0D0, 0x00A8D0E8, 0x0078B8E8, 0x0058A0E0]
        .into_iter()
        .enumerate()
    {
        let at = vec3(0.0, 1.2 + i as f32 * 0.2, 0.0);
        m.block(at, vec3(1.56, 0.2, 0.03), GLOW | color);
    }
    m.block(
        vec3(0.0, 0.9, 0.0),
        vec3(1.56, 0.3, 0.04),
        GLOW | 0x0078A848,
    );
    m.ball(
        vec3(-0.35, 1.2, 0.0),
        vec3(0.5, 0.14, 0.03),
        10,
        GLOW | 0x0090B850,
    );
    m.ball(
        vec3(0.42, 1.92, 0.01),
        vec3(0.11, 0.11, 0.02),
        12,
        GLOW | 0x00FFF4C0,
    );
    // a house with smoke, very far, the one of the drawings
    m.block(
        vec3(0.3, 1.18, 0.02),
        vec3(0.16, 0.11, 0.02),
        GLOW | 0x00C04838,
    );
    m.wedge(
        vec3(0.3, 1.29, 0.02),
        vec3(0.2, 0.09, 0.02),
        0.1,
        GLOW | 0x00603028,
    );
    let frame = PAINT | 0x00B0A890;
    for x in [-0.8, 0.0, 0.8] {
        m.block(vec3(x, 0.88, 0.06), vec3(0.06, 1.36, 0.08), frame);
    }
    for y in [0.86, 1.52, 2.16] {
        m.block(vec3(0.0, y, 0.06), vec3(1.66, 0.06, 0.08), frame);
    }
    m.soft_block(vec3(0.0, 0.8, 0.14), vec3(1.9, 0.06, 0.26), 0.01, frame);
    m
}

fn horse(m: &mut Model, at: Vec3, turn: &Basis, color: u32) {
    let mut h = Model::default();
    let coat = PAINT | color;
    let trunk = slices([
        (-0.52, 0.06, 0.08, 0.1),
        (-0.4, 0.05, 0.16, 0.19),
        (-0.1, 0.0, 0.16, 0.17),
        (0.22, 0.03, 0.16, 0.2),
        (0.42, 0.1, 0.09, 0.14),
    ]);
    h.body(&trunk, UP, 0.0, 10, coat);
    let neck = [
        (vec3(0.0, 0.08, 0.32), 0.13),
        (vec3(0.0, 0.32, 0.5), 0.095),
        (vec3(0.0, 0.5, 0.56), 0.075),
        (vec3(0.0, 0.46, 0.7), 0.066),
        (vec3(0.0, 0.36, 0.84), 0.05),
    ];
    h.pipe(&neck, 9, coat);
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let hair = vec3(0.0, 0.2 + t * 0.36, 0.3 + t * 0.2);
        h.ball(hair, vec3(0.02, 0.07, 0.07), 6, DARK);
    }
    for side in [-1.0, 1.0] {
        h.stick(
            vec3(side * 0.04, 0.54, 0.54),
            vec3(side * 0.05, 0.64, 0.55),
            (0.02, 0.004),
            5,
            coat,
        );
        h.ball(
            vec3(side * 0.06, 0.49, 0.65),
            vec3(0.012, 0.016, 0.016),
            6,
            DARK,
        );
        // all of them jump at the same time
        for (z, knee, foot) in [
            (0.32, (0.24, 0.6), (0.44, 0.5)),
            (-0.42, (0.26, -0.5), (0.52, -0.78)),
        ] {
            let leg = [
                (vec3(side * 0.09, -0.06, z), 0.07),
                (vec3(side * 0.09, -knee.0, knee.1), 0.036),
                (vec3(side * 0.09, -foot.0, foot.1), 0.028),
            ];
            h.pipe(&leg, 7, coat);
            h.ball(leg[2].0, vec3(0.036, 0.04, 0.045), 6, DARK);
        }
    }
    let tail = [
        (vec3(0.0, 0.12, -0.52), 0.03),
        (vec3(0.0, 0.08, -0.7), 0.05),
        (vec3(0.0, -0.2, -0.78), 0.01),
    ];
    h.pipe(&tail, 6, DARK);
    h.soft_block(
        vec3(0.0, 0.16, -0.06),
        vec3(0.3, 0.06, 0.36),
        0.025,
        PAINT | 0x00802C30,
    );
    m.add(&h, at, turn);
}

/// what turns of a carousel, 0 is the middle of its floor
pub fn carousel() -> Model {
    let mut m = Model::default();
    let floor = [
        (2.9, 0.0),
        (2.95, 0.05),
        (2.95, 0.2),
        (2.85, 0.24),
        (0.0, 0.24),
    ];
    m.turned(vec3(0.0, 0.1, 0.0), &floor, 24, BOARDS | WOOD);
    m.turned(
        vec3(0.0, 0.3, 0.0),
        &[(0.5, 0.0), (0.42, 0.3), (0.42, 2.3), (0.6, 2.6)],
        12,
        PAINT | 0x00803034,
    );
    // a roof of stripes
    for i in 0..16 {
        let point = |i: i32, far: f32, y: f32| {
            let (sin, cos) = (i as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
            vec3(cos * far, y, sin * far)
        };
        let color = if i % 2 == 0 { 0x00902C30 } else { PAPER };
        let top = vec3(0.0, 4.1, 0.0);
        m.triangle(
            [point(i, 3.2, 3.0), point(i + 1, 3.2, 3.0), top],
            CLOTH | color,
        );
        let low = [
            point(i, 3.2, 3.0),
            point(i + 1, 3.2, 3.0),
            point(i + 1, 3.15, 2.66),
            point(i, 3.15, 2.66),
        ];
        m.quad(low, PAINT | color);
        // some bulbs still work
        let on = salted(i, 421) < 0.7;
        let bulb = if on { GLOW | WARM } else { DARK };
        m.ball(point(i, 3.22, 2.84), vec3(0.05, 0.05, 0.05), 6, bulb);
    }
    m.ball(
        vec3(0.0, 4.15, 0.0),
        vec3(0.12, 0.14, 0.12),
        8,
        PAINT | 0x00B09040,
    );
    for i in 0..8 {
        let angle = i as f32 / 8.0 * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        let high = 1.25 + salted(i, 422) * 0.45;
        let at = vec3(cos * 2.2, high, sin * 2.2);
        m.stick(
            vec3(at.x, 0.3, at.z),
            vec3(at.x, 3.0, at.z),
            (0.025, 0.025),
            7,
            PAINT | 0x00B09040,
        );
        // one of them has left
        if i != 5 {
            let color = [PAPER, 0x00605040, 0x00302C38, 0x00907868][i as usize % 4];
            horse(&mut m, at, &Basis::new(-angle, 0.0), color);
        }
    }
    m
}

/// a bus with the side of the door towards +z, the windows have no glass
pub fn bus() -> Model {
    let mut m = Model::default();
    let (paint, dirty) = (PAINT | 0x00403C30, RUSTY | 0x00403C30);
    let long = 8.4;
    // below the windows, with a hole for the door
    m.block(vec3(-0.7, 0.42, 1.2), vec3(7.0, 0.82, 0.06), dirty);
    m.block(vec3(4.05, 0.42, 1.2), vec3(0.3, 2.4, 0.06), paint);
    m.block(vec3(0.0, 0.42, -1.2), vec3(long, 0.82, 0.06), dirty);
    m.block(vec3(0.0, 0.38, 0.0), vec3(long, 0.06, 2.4), METAL);
    m.block(vec3(0.0, 2.2, 1.2), vec3(long, 0.62, 0.06), paint);
    m.block(vec3(0.0, 2.2, -1.2), vec3(long, 0.62, 0.06), paint);
    // the wall behind the people, with the light of the corridor
    m.block(
        vec3(0.0, 1.24, -1.18),
        vec3(long, 0.98, 0.02),
        GLOW | 0x00D8A858,
    );
    m.soft_block(
        vec3(0.0, 2.8, 0.0),
        vec3(long + 0.04, 0.16, 2.46),
        0.07,
        paint,
    );
    m.block(
        vec3(0.0, 2.72, 0.0),
        vec3(long - 0.4, 0.03, 0.3),
        GLOW | PAPER,
    );
    for i in 0..7 {
        let x = -4.17 + i as f32 * 1.16;
        for z in [-1.2, 1.2] {
            m.block(vec3(x, 1.2, z), vec3(0.09, 1.02, 0.07), paint);
        }
    }
    for x in [-4.2, 4.2] {
        m.block(vec3(x, 0.42, 0.0), vec3(0.06, 0.9, 2.4), dirty);
        m.block(vec3(x, 2.3, 0.0), vec3(0.06, 0.52, 2.4), paint);
        for z in [-1.17, 0.0, 1.17] {
            m.block(vec3(x, 1.3, z), vec3(0.07, 1.0, 0.07), paint);
        }
    }
    for x in [-2.7, 2.2] {
        for z in [-1.0, 1.0] {
            let side = f32::signum(z);
            let hub = vec3(x, 0.45, z + side * 0.2);
            m.stick(vec3(x, 0.45, z - side * 0.1), hub, (0.45, 0.45), 14, DARK);
            m.ball(hub, vec3(0.2, 0.2, 0.05), 9, PAINT | METAL);
        }
    }
    // seats, the backs can be seen over the low part
    for i in 0..6 {
        let x = -3.6 + i as f32 * 1.16;
        let seat = vec3(x, 0.8, -0.65);
        m.soft_block(seat, vec3(0.12, 0.75, 0.9), 0.04, CLOTH | 0x00603038);
    }
    for z in [-0.85, 0.85] {
        let lamp = vec3(4.24, 0.8, z);
        m.ball(lamp, vec3(0.04, 0.13, 0.13), 9, GLOW | 0x00B09048);
        m.ball(
            vec3(-4.24, 0.8, z),
            vec3(0.03, 0.08, 0.08),
            7,
            GLOW | 0x00902020,
        );
    }
    m.block(vec3(1.2, 2.32, 1.235), vec3(2.2, 0.34, 0.02), DARK);
    text(
        &mut m,
        "23 HOME",
        vec3(1.2, 2.49, 1.25),
        1.8,
        0.04,
        GLOW | WARM,
    );
    m
}

/// a well, with someone who still goes down
pub fn well() -> Model {
    let mut m = Model::default();
    let stone = BRICK | 0x00686068;
    let wall = [
        (0.86, 0.0),
        (0.82, 0.8),
        (0.86, 0.82),
        (0.86, 0.92),
        (0.6, 0.92),
        (0.58, 0.3),
    ];
    m.turned(Vec3::default(), &wall, 18, stone);
    m.turned(
        vec3(0.0, 0.3, 0.0),
        &[(0.6, 0.0), (0.0, 0.0)],
        18,
        GLOW | 0x00C09848,
    );
    for x in [-0.95, 0.95] {
        m.block(vec3(x, 0.0, 0.0), vec3(0.11, 2.2, 0.11), WOOD);
    }
    m.stick(
        vec3(-1.1, 1.65, 0.0),
        vec3(1.1, 1.65, 0.0),
        (0.06, 0.06),
        8,
        WOOD,
    );
    let handle = [
        (vec3(1.1, 1.65, 0.0), 0.02),
        (vec3(1.2, 1.65, 0.0), 0.02),
        (vec3(1.2, 1.4, 0.12), 0.02),
        (vec3(1.36, 1.4, 0.12), 0.024),
    ];
    m.pipe(&handle, 6, METAL);
    for i in 0..6 {
        let x = -0.15 + i as f32 * 0.06;
        m.stick(
            vec3(x, 1.65, 0.0),
            vec3(x + 0.05, 1.65, 0.0),
            (0.085, 0.085),
            8,
            CLOTH | 0x00807050,
        );
    }
    // the rope is tight, there is weight on it
    m.stick(
        vec3(0.05, 1.6, 0.07),
        vec3(0.05, 0.3, 0.07),
        (0.014, 0.014),
        5,
        CLOTH | 0x00807050,
    );
    let roof = |z: f32, y: f32| [vec3(-1.25, y, z), vec3(1.25, y, z)];
    for side in [-1.0, 1.0] {
        let ([a, b], [c, d]) = (roof(side * 0.8, 1.95), roof(0.0, 2.6));
        m.quad([a, b, d, c], BOARDS | WOOD);
    }
    m
}

/// a moon that has fallen, or that nobody has hung yet, 0 is the ground
pub fn moon() -> Model {
    let mut m = Model::default();
    let (middle, size) = (vec3(0.0, 1.7, 0.0), 3.1);
    m.ball(middle, vec3(size, size, size), 26, GLOW | 0x00B8B098);
    for i in 0..15 {
        let own = |salt| salted(i, salt) - 0.5;
        let way = vec3(own(423) * 2.4, own(424) * 1.3 + 0.25, 0.75 + own(425) * 0.6).normalized();
        let (right, up) = {
            let right = UP.cross(way).normalized();
            (right, way.cross(right))
        };
        let wide = 0.16 + salted(i, 426) * 0.42;
        // a flat ring that follows the ball
        let point = |angle: f32, k: f32| {
            let (sin, cos) = angle.sin_cos();
            let out = way * size + (right * cos + up * sin) * (wide * k);
            middle + out.normalized() * (size + 0.015)
        };
        for j in 0..10 {
            let (a, b) = [j, j + 1]
                .map(|j| j as f32 / 10.0 * std::f32::consts::TAU)
                .into();
            m.triangle(
                [middle + way * (size + 0.02), point(a, 1.0), point(b, 1.0)],
                GLOW | 0x00807C70,
            );
        }
    }
    // it was held by ropes
    for x in [-1.4, 1.5] {
        let rope = [
            (vec3(x, 4.35, 0.5), 0.03),
            (vec3(x * 1.7, 3.1, 1.9), 0.03),
            (vec3(x * 2.0, 0.6, 2.9), 0.03),
            (vec3(x * 2.3, 0.04, 4.1), 0.03),
        ];
        m.pipe(&rope, 6, CLOTH | 0x00706048);
    }
    // a ladder for whoever paints it
    let (foot, top) = (vec3(0.4, 0.0, 4.2), vec3(0.4, 3.9, 2.45));
    for x in [-0.24, 0.24] {
        let side = vec3(x, 0.0, 0.0);
        m.stick(foot + side, top + side, (0.035, 0.03), 6, WOOD);
    }
    for i in 1..11 {
        let at = foot.lerp(top, i as f32 / 11.0);
        let half = vec3(0.24, 0.0, 0.0);
        m.stick(at - half, at + half, (0.02, 0.02), 5, WOOD);
    }
    let bucket = [(0.14, 0.0), (0.17, 0.3), (0.15, 0.3), (0.0, 0.26)];
    m.turned(vec3(1.2, 0.0, 3.9), &bucket, 12, PAINT | 0x00B8B098);
    m
}

const SNOW: u32 = 0x00A8B0C4;

/// a body of three balls, the clothes are real
pub fn snowman(number: i32) -> Model {
    let mut m = Model::default();
    // the third one is a child
    let k = if number == 2 {
        0.66
    } else {
        0.94 + number as f32 * 0.03
    };
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z) * k;
    for (y, size) in [(0.36, 0.44), (0.95, 0.32), (1.4, 0.21)] {
        m.ball(at(0.0, y, 0.0), vec3(size, size * 0.94, size) * k, 12, SNOW);
    }
    // the arms are branches, with fingers
    for side in [-1.0, 1.0] {
        let hand = at(side * 0.72, 1.12 - side * 0.12, 0.16);
        m.stick(at(side * 0.26, 1.02, 0.02), hand, (0.022, 0.014), 5, WOOD);
        for i in -1..=1 {
            let tip = hand + at(side * 0.12, i as f32 * 0.07 + 0.02, 0.04);
            m.stick(hand, tip, (0.012, 0.006), 4, WOOD);
        }
    }
    let scarf = [0x00802C30, 0x00405870, 0x00B08838, 0x00802C30][number as usize % 4];
    m.turned(
        at(0.0, 1.17, 0.0),
        &[(0.17 * k, 0.0), (0.225 * k, 0.05 * k), (0.17 * k, 0.1 * k)],
        12,
        CLOTH | scarf,
    );
    m.pipe(
        &[
            (at(0.12, 1.22, 0.18), 0.045 * k),
            (at(0.15, 1.02, 0.31), 0.05 * k),
            (at(0.13, 0.82, 0.33), 0.035 * k),
        ],
        6,
        CLOTH | scarf,
    );
    if number % 4 == 0 {
        m.turned(
            at(0.0, 1.56, 0.0),
            &[
                (0.27, 0.0),
                (0.27, 0.02),
                (0.165, 0.025),
                (0.15, 0.22),
                (0.0, 0.22),
            ],
            12,
            DARK,
        );
    }
    if number == 3 {
        // this one doesn't have a face
        return m;
    }
    for side in [-1.0, 1.0] {
        m.ball(
            at(side * 0.075, 1.46, 0.185),
            vec3(0.027, 0.03, 0.02) * k,
            6,
            DARK,
        );
    }
    m.stick(
        at(0.0, 1.4, 0.19),
        at(0.02, 1.38, 0.42),
        (0.03 * k, 0.004),
        6,
        0x00B86830,
    );
    // the mouth is open
    m.ball(at(0.0, 1.29, 0.17), vec3(0.055, 0.04, 0.02) * k, 7, DARK);
    m
}

/// a block of ice. Its front is not there, the one inside needs to be seen
pub fn ice() -> Model {
    let mut m = Model::default();
    let (ice, edge) = (0x00283C5C, 0x00708CB0);
    m.wedge(vec3(0.0, 0.0, -0.18), vec3(1.3, 2.25, 0.3), 0.93, ice);
    m.wedge(vec3(0.0, 0.0, 0.1), vec3(1.42, 0.22, 1.05), 0.94, edge);
    m.wedge(vec3(0.0, 2.1, 0.1), vec3(1.2, 0.2, 0.86), 0.85, edge);
    for (x, z) in [(-0.62, 0.5), (0.62, 0.5), (-0.62, -0.3), (0.62, -0.3)] {
        m.stick(
            vec3(x, 0.15, z),
            vec3(x * 0.92, 2.2, z * 0.9),
            (0.035, 0.025),
            4,
            edge,
        );
    }
    // cracks, they start in the hands
    for i in 0..9 {
        let own = |salt| salted(i, salt) - 0.5;
        let from = vec3(if i % 2 == 0 { -0.22 } else { 0.22 }, 0.95, 0.52);
        let knee = from + vec3(own(432) * 0.5, own(433) * 0.7, 0.0);
        let to = knee + vec3(own(434) * 0.5, own(435) * 0.8, -0.02);
        m.stick(from, knee, (0.007, 0.006), 3, GLOW | edge);
        m.stick(knee, to, (0.006, 0.002), 3, GLOW | edge);
    }
    for i in 0..7 {
        let x = -0.52 + i as f32 * 0.17;
        let long = 0.12 + salted(i, 436) * 0.3;
        m.stick(
            vec3(x, 2.12, 0.48),
            vec3(x, 2.12 - long, 0.48),
            (0.03, 0.002),
            5,
            edge,
        );
    }
    m
}

pub fn toy_car(m: &mut Model, at: Vec3) {
    let red = PAINT | 0x00B02C2C;
    m.soft_block(at, vec3(0.2, 0.05, 0.09), 0.012, red);
    m.wedge(
        at + vec3(-0.01, 0.05, 0.0),
        vec3(0.11, 0.035, 0.08),
        0.75,
        red,
    );
    for (x, z) in [
        (-0.06, -0.045),
        (0.06, -0.045),
        (-0.06, 0.045),
        (0.06, 0.045),
    ] {
        m.ball(at + vec3(x, 0.0, z), vec3(0.02, 0.02, 0.01), 6, DARK);
    }
}

/// a toy with snow inside, as high as a house. There is a shelter in it, and a car
pub fn globe() -> Model {
    let mut m = Model::default();
    m.turned(
        Vec3::default(),
        &[
            (1.45, 0.0),
            (1.5, 0.12),
            (1.25, 0.2),
            (1.2, 0.5),
            (1.3, 0.6),
            (0.0, 0.62),
        ],
        22,
        BOARDS | WOOD,
    );
    text(
        &mut m,
        "4:12",
        vec3(0.0, 0.33, 1.24),
        0.6,
        0.035,
        GLOW | WARM,
    );
    // the ground is a small hill
    m.ball(vec3(0.0, 0.6, 0.0), vec3(1.2, 0.2, 1.2), 14, SNOW);
    m.block(vec3(0.0, 0.79, 0.25), vec3(2.0, 0.012, 0.24), 0x00302E38);
    for i in 0..6 {
        m.block(
            vec3(-0.75 + i as f32 * 0.3, 0.803, 0.25),
            vec3(0.12, 0.004, 0.02),
            0x00B09A48,
        );
    }
    for (x, z, wide, deep) in [
        (0.0, -0.45, 0.62, 0.04),
        (-0.3, -0.28, 0.04, 0.36),
        (0.3, -0.28, 0.04, 0.36),
    ] {
        m.block(vec3(x, 0.76, z), vec3(wide, 0.36, deep), BRICK | 0x00684840);
    }
    m.block(vec3(0.0, 1.12, -0.26), vec3(0.76, 0.03, 0.5), DARK);
    m.block(vec3(0.0, 1.09, -0.26), vec3(0.2, 0.03, 0.1), GLOW | WARM);
    toy_car(&mut m, vec3(0.55, 0.83, 0.3));
    for (x, z, high) in [(-0.72, -0.3, 0.75), (0.68, -0.42, 0.6), (-0.6, 0.55, 0.45)] {
        let foot = vec3(x, 0.72, z);
        m.stick(foot, foot + vec3(0.0, high, 0.0), (0.03, 0.01), 5, WOOD);
        for i in 0..4 {
            let from = foot + vec3(0.0, high * (0.45 + i as f32 * 0.14), 0.0);
            let way = if i % 2 == 0 { 0.17 } else { -0.17 };
            m.stick(
                from,
                from + vec3(way, 0.13, way * 0.4),
                (0.012, 0.004),
                3,
                WOOD,
            );
        }
    }
    // the glass is only seen where it shines
    let middle = vec3(0.0, 1.75, 0.0);
    for i in 0..9 {
        let around = i as f32 / 9.0 * std::f32::consts::TAU;
        let path: Vec<(Vec3, f32)> = (0..=10)
            .map(|j| {
                let up = (j as f32 / 10.0 * 0.86 + 0.0) * std::f32::consts::PI;
                let out = vec3(up.sin() * around.cos(), up.cos(), up.sin() * around.sin());
                (middle + out * 1.32, 0.006)
            })
            .collect();
        m.pipe(&path, 3, 0x008098B0);
    }
    m
}

/// what falls inside the glass
pub fn flakes() -> Model {
    let mut m = Model::default();
    for i in 0..90 {
        let own = |salt| salted(i, salt) - 0.5;
        let way = vec3(own(437), own(438), own(439)) * 2.0;
        if way.length() < 1.0 {
            m.block(way * 1.12, vec3(0.022, 0.022, 0.022), GLOW | 0x00D8DCEC);
        }
    }
    m
}

/// iron and glass, with the light on. What grows inside doesn't fit anymore
pub fn greenhouse() -> Model {
    let mut m = Model::default();
    let iron = 0x00606C68;
    let (wide, deep, wall, top) = (2.4, 1.7, 1.9, 2.9);
    m.block(
        vec3(0.0, 0.0, 0.0),
        vec3(wide * 2.0, 0.05, deep * 2.0),
        0x00302820,
    );
    for z in [-deep, deep] {
        m.block(
            vec3(0.0, 0.0, z),
            vec3(wide * 2.0, 0.42, 0.14),
            BRICK | 0x00684840,
        );
    }
    for x in [-wide, wide] {
        m.block(
            vec3(x, 0.0, 0.0),
            vec3(0.14, 0.42, deep * 2.0),
            BRICK | 0x00684840,
        );
    }
    let mut bar = |from: Vec3, to: Vec3, thick: f32| m.stick(from, to, (thick, thick), 4, iron);
    for i in 0..=6 {
        let x = -wide + i as f32 * wide / 3.0;
        for side in [-1.0, 1.0] {
            let (low, high) = (vec3(x, 0.4, side * deep), vec3(x, wall, side * deep));
            bar(low, high, 0.025);
            bar(high, vec3(x, top, 0.0), 0.022);
        }
    }
    for side in [-1.0, 1.0] {
        for y in [1.15, wall] {
            bar(
                vec3(-wide, y, side * deep),
                vec3(wide, y, side * deep),
                0.025,
            );
        }
        bar(
            vec3(-wide, 2.4, side * deep / 2.0),
            vec3(wide, 2.4, side * deep / 2.0),
            0.02,
        );
        for y in [1.15, wall] {
            bar(
                vec3(side * wide, y, -deep),
                vec3(side * wide, y, deep),
                0.025,
            );
        }
        for i in 1..4 {
            let z = -deep + i as f32 * deep / 2.0;
            let high = top - (top - wall) * (z / deep).abs();
            bar(vec3(side * wide, 0.4, z), vec3(side * wide, high, z), 0.022);
        }
    }
    bar(vec3(-wide, top, 0.0), vec3(wide, top, 0.0), 0.035);
    m.ball(vec3(0.0, 2.5, 0.0), vec3(0.1, 0.13, 0.1), 8, GLOW | WARM);
    for i in 0..13 {
        let own = |salt| salted(i, salt);
        let at = vec3((own(440) - 0.5) * 4.0, 0.0, (own(441) - 0.5) * 2.6);
        // they leave a place for the one who takes care of them
        if (at.x - 1.2).abs() < 0.6 && at.z > 0.0 {
            continue;
        }
        let size = 1.0 + own(442) * 1.1;
        let turn = Basis::new(own(443) * 6.0, 0.0);
        let grown = Basis {
            right: turn.right * size,
            up: turn.up * size,
            forward: turn.forward * size,
        };
        m.add(&crate::grass::flower(i), at, &grown);
    }
    m
}
