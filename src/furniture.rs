use crate::oddities;
use crate::places::Memory;
use crate::random::salted;
use crate::shapes::{Model, Slice};
use crate::snacks;
use crate::spanish::said;
use crate::surface::{BOARDS, CLOTH, CONCRETE, PLASTER, RUSTY, SHEET};
use crate::triangles::{GLASS, GLOW, PAINT};
use crate::vec3::{Basis, UP, Vec3, vec3};
use std::f32::consts::TAU;

// everything that fills the places. Each piece stands on y = 0 and looks to +z

const WOOD: u32 = 0x00604430;
const DARK_WOOD: u32 = 0x003C2A22;
const METAL: u32 = 0x00747080;
const STEEL: u32 = PAINT | 0x008C8894;
const DARK: u32 = 0x00201C28;
const PAPER: u32 = 0x00E8E4D8;
const CREAM: u32 = 0x00B0A890;
const RED: u32 = 0x00902C28;
const WARM: u32 = 0x00F6DC96;
const COLD: u32 = 0x00B8D0D0;
const RIGHT: Vec3 = vec3(1.0, 0.0, 0.0);

/// a model made on the spot
fn piece(build: impl FnOnce(&mut Model)) -> Model {
    let mut model = Model::default();
    build(&mut model);
    model
}

/// a clock, always at the same time
pub fn clock() -> Model {
    piece(|m| {
        let face = [
            (vec3(0.0, 0.0, 0.0), 0.2),
            (vec3(0.0, 0.0, 0.05), 0.2),
            (vec3(0.0, 0.0, 0.055), 0.175),
        ];
        m.pipe(&face, 16, DARK);
        m.pipe(
            &[(vec3(0.0, 0.0, 0.05), 0.172), (vec3(0.0, 0.0, 0.056), 0.0)],
            16,
            PAPER,
        );
        for hour in 0..12 {
            let (sin, cos) = (hour as f32 / 12.0 * TAU).sin_cos();
            let at = vec3(sin * 0.145, cos * 0.145, 0.058);
            m.ball(at, vec3(0.009, 0.009, 0.003), 4, DARK);
        }
        // 4:12, seen from the front the right is -x
        for (turn, long, thick) in [(4.2 / 12.0, 0.085, 0.009), (12.0 / 60.0, 0.13, 0.006)] {
            let (sin, cos) = (turn * TAU).sin_cos();
            let tip = vec3(-sin * long, cos * long, 0.066);
            m.stick(vec3(0.0, 0.0, 0.066), tip, (thick, thick * 0.6), 4, DARK);
        }
    })
}

pub fn chair() -> Model {
    piece(|m| {
        for (x, z) in [(-0.19, -0.19), (0.19, -0.19), (0.19, 0.19), (-0.19, 0.19)] {
            let high = if z < 0.0 { 0.98 } else { 0.45 };
            let foot = vec3(x * 1.1, 0.0, z * 1.12);
            m.pipe(
                &[
                    (foot, 0.017),
                    (vec3(x, 0.45, z), 0.021),
                    (vec3(x, high, z * 1.15), 0.018),
                ],
                6,
                WOOD,
            );
        }
        for (a, b) in [
            ((-0.2, 0.2), (0.2, 0.2)),
            ((-0.2, -0.2), (-0.2, 0.2)),
            ((0.2, -0.2), (0.2, 0.2)),
        ] {
            m.stick(
                vec3(a.0, 0.2, a.1),
                vec3(b.0, 0.2, b.1),
                (0.011, 0.011),
                5,
                WOOD,
            );
        }
        m.soft_block(vec3(0.0, 0.44, 0.0), vec3(0.44, 0.045, 0.44), 0.015, WOOD);
        for y in [0.62, 0.76, 0.9] {
            m.soft_block(vec3(0.0, y, -0.222), vec3(0.38, 0.065, 0.02), 0.006, WOOD);
        }
    })
}

pub fn table(size: Vec3) -> Model {
    piece(|m| {
        m.soft_block(
            vec3(0.0, size.y - 0.045, 0.0),
            vec3(size.x, 0.045, size.z),
            0.014,
            BOARDS | WOOD,
        );
        let (x, z) = (size.x / 2.0 - 0.09, size.z / 2.0 - 0.09);
        m.block(
            vec3(0.0, size.y - 0.13, z),
            vec3(x * 2.0, 0.085, 0.02),
            WOOD,
        );
        m.block(
            vec3(0.0, size.y - 0.13, -z),
            vec3(x * 2.0, 0.085, 0.02),
            WOOD,
        );
        for (x, z) in [(-x, -z), (x, -z), (x, z), (-x, z)] {
            let leg = [
                (0.022, 0.0),
                (0.03, 0.1),
                (0.022, 0.2),
                (0.036, size.y - 0.13),
                (0.036, size.y - 0.045),
            ];
            m.turned(vec3(x, 0.0, z), &leg, 8, WOOD);
        }
    })
}

/// a lamp that hangs from the ceiling, 0 is its bulb
pub fn hanging_lamp(wire: f32) -> Model {
    piece(|m| {
        let shade = [
            (0.23, -0.02),
            (0.2, 0.05),
            (0.09, 0.14),
            (0.035, 0.19),
            (0.02, 0.24),
        ];
        m.turned(Vec3::default(), &shade, 14, 0x003C5048);
        m.ball(
            vec3(0.0, 0.01, 0.0),
            vec3(0.045, 0.055, 0.045),
            7,
            GLOW | WARM,
        );
        // a long one is seen from the road, there it has to be thicker
        let thick = if wire > 2.0 { 0.05 } else { 0.006 };
        m.stick(
            vec3(0.0, 0.22, 0.0),
            vec3(0.0, wire, 0.0),
            (thick, thick),
            4,
            DARK,
        );
    })
}

pub fn table_lamp() -> Model {
    piece(|m| {
        let foot = [
            (0.085, 0.0),
            (0.08, 0.02),
            (0.025, 0.045),
            (0.055, 0.13),
            (0.06, 0.18),
            (0.02, 0.27),
            (0.012, 0.32),
        ];
        m.turned(Vec3::default(), &foot, 12, 0x00547068);
        m.turned(
            Vec3::default(),
            &[(0.17, 0.28), (0.1, 0.5), (0.0, 0.5)],
            14,
            GLOW | WARM,
        );
        m.turned(
            Vec3::default(),
            &[(0.174, 0.275), (0.174, 0.29)],
            14,
            0x00906030,
        );
    })
}

/// a lamp for the street, its arm goes to +z
pub fn street_lamp() -> Model {
    piece(|m| {
        let pole = [
            (0.13, 0.0),
            (0.13, 0.5),
            (0.085, 0.58),
            (0.07, 2.5),
            (0.05, 4.7),
        ];
        m.turned(Vec3::default(), &pole, 9, RUSTY | 0x00504C58);
        m.block(vec3(0.0, 0.2, 0.12), vec3(0.1, 0.24, 0.02), DARK);
        let arm = [
            (vec3(0.0, 4.6, 0.0), 0.05),
            (vec3(0.0, 5.05, 0.12), 0.045),
            (vec3(0.0, 5.22, 0.5), 0.04),
            (vec3(0.0, 5.2, 1.1), 0.035),
        ];
        m.pipe(&arm, 7, METAL);
        let head = [
            Slice {
                at: vec3(0.0, 5.17, 0.95),
                half: (0.05, 0.045),
            },
            Slice {
                at: vec3(0.0, 5.17, 1.15),
                half: (0.13, 0.075),
            },
            Slice {
                at: vec3(0.0, 5.15, 1.5),
                half: (0.1, 0.05),
            },
        ];
        m.body(&head, UP, 0.4, 10, METAL);
        m.ball(
            vec3(0.0, 5.1, 1.24),
            vec3(0.09, 0.045, 0.17),
            7,
            GLOW | WARM,
        );
        // moths, they don't move and that is not right
        for i in 0..5 {
            let random = |salt| salted(i, salt) - 0.5;
            let at = vec3(
                random(310) * 0.6,
                4.95 - random(311) * 0.3,
                1.24 + random(312) * 0.6,
            );
            m.ball(at, vec3(0.012, 0.005, 0.007), 3, PAPER);
        }
    })
}

/// an old fuel pump, number is what it says. Its hose hangs on +x
pub fn pump(number: &str, k: f32) -> Model {
    let model = piece(|m| {
        m.soft_block(
            vec3(0.0, 0.0, 0.0),
            vec3(0.78, 0.16, 0.56),
            0.03,
            CONCRETE | 0x00686470,
        );
        m.soft_block(
            vec3(0.0, 0.16, 0.0),
            vec3(0.66, 0.86, 0.46),
            0.05,
            PAINT | RED,
        );
        m.soft_block(
            vec3(0.0, 1.02, 0.0),
            vec3(0.74, 0.52, 0.5),
            0.07,
            PAINT | CREAM,
        );
        for y in [0.24, 0.96] {
            m.block(vec3(0.0, y, 0.232), vec3(0.6, 0.02, 0.012), STEEL);
        }
        m.block(vec3(0.0, 0.34, 0.232), vec3(0.42, 0.5, 0.008), 0x00782420);
        for i in 0..5 {
            m.block(
                vec3(0.0, 0.4 + i as f32 * 0.035, 0.238),
                vec3(0.3, 0.012, 0.008),
                DARK,
            );
        }
        for side in [-1.0, 1.0] {
            let turn = if side > 0.0 {
                Basis::new(0.0, 0.0)
            } else {
                Basis::new(TAU / 2.0, 0.0)
            };
            let face = piece(|m| {
                m.soft_block(vec3(0.0, 1.13, 0.245), vec3(0.56, 0.3, 0.03), 0.015, STEEL);
                m.block(
                    vec3(0.0, 1.16, 0.262),
                    vec3(0.48, 0.24, 0.008),
                    GLOW | 0x001C1A24,
                );
                m.letters(
                    number,
                    vec3(0.2, 1.255, 0.27),
                    -RIGHT,
                    UP,
                    0.0175,
                    GLOW | WARM,
                );
                oddities::text(
                    m,
                    "LITERS",
                    vec3(0.086, 1.2078, 0.27),
                    0.4,
                    0.0065,
                    GLOW | 0x009A96A0,
                );
                m.letters("GAS", vec3(0.12, 0.72, 0.245), -RIGHT, UP, 0.0145, PAPER);
            });
            m.add(&face, Vec3::default(), &turn);
        }
        // a globe on top, the only happy thing around here
        m.turned(
            vec3(0.0, 1.54, 0.0),
            &[(0.13, 0.0), (0.1, 0.05), (0.07, 0.07)],
            12,
            STEEL,
        );
        m.ball(
            vec3(0.0, 1.76, 0.0),
            vec3(0.19, 0.19, 0.075),
            10,
            GLOW | WARM,
        );
        m.letters("GAS", vec3(0.1, 1.73, 0.08), -RIGHT, UP, 0.012, GLOW | RED);
        m.letters("GAS", vec3(-0.1, 1.73, -0.08), RIGHT, UP, 0.012, GLOW | RED);

        // the hose makes a curve and comes back to its hook
        m.soft_block(vec3(0.36, 0.86, 0.0), vec3(0.06, 0.24, 0.16), 0.015, DARK);
        let hose = [
            (vec3(0.3, 1.46, -0.05), 0.022),
            (vec3(0.46, 1.42, -0.06), 0.022),
            (vec3(0.52, 1.1, -0.08), 0.022),
            (vec3(0.54, 0.55, -0.06), 0.022),
            (vec3(0.52, 0.28, 0.0), 0.022),
            (vec3(0.5, 0.36, 0.08), 0.022),
            (vec3(0.44, 0.72, 0.06), 0.02),
            (vec3(0.42, 0.9, 0.02), 0.018),
        ];
        m.pipe(&hose, 7, 0x00181620);
        let nozzle = [
            (vec3(0.42, 0.88, 0.02), 0.026),
            (vec3(0.42, 1.02, 0.02), 0.03),
            (vec3(0.42, 1.08, -0.04), 0.018),
            (vec3(0.38, 1.0, -0.13), 0.012),
        ];
        m.pipe(&nozzle, 7, STEEL);
    });
    let mut sized = Model::default();
    let grown = Basis {
        right: RIGHT * k,
        up: UP * k,
        forward: vec3(0.0, 0.0, k),
    };
    sized.add(&model, Vec3::default(), &grown);
    sized
}

/// a yellow post that protects things from the cars
pub fn bollard() -> Model {
    piece(|m| {
        let post = [(0.075, 0.0), (0.075, 0.82), (0.05, 0.88), (0.0, 0.9)];
        m.turned(Vec3::default(), &post, 9, RUSTY | 0x00C08A30);
        for y in [0.3, 0.6] {
            m.turned(vec3(0.0, y, 0.0), &[(0.078, 0.0), (0.078, 0.1)], 9, DARK);
        }
    })
}

pub fn barrel(color: u32) -> Model {
    piece(|m| {
        let side = [
            (0.0, 0.01),
            (0.27, 0.0),
            (0.285, 0.02),
            (0.275, 0.04),
            (0.275, 0.29),
            (0.292, 0.31),
            (0.275, 0.33),
            (0.275, 0.58),
            (0.292, 0.6),
            (0.275, 0.62),
            (0.275, 0.86),
            (0.285, 0.88),
            (0.265, 0.89),
            (0.26, 0.87),
            (0.0, 0.865),
        ];
        m.turned(Vec3::default(), &side, 14, RUSTY | color);
        m.turned(
            vec3(0.13, 0.865, 0.05),
            &[(0.03, 0.0), (0.03, 0.02), (0.0, 0.02)],
            7,
            METAL,
        );
    })
}

pub fn tires(count: i32) -> Model {
    piece(|m| {
        for i in 0..count {
            let random = |salt| (salted(i, salt) - 0.5) * 0.09;
            let at = vec3(random(313), i as f32 * 0.19, random(314));
            let side = [
                (0.17, 0.02),
                (0.2, 0.0),
                (0.29, 0.02),
                (0.32, 0.07),
                (0.32, 0.12),
                (0.29, 0.17),
                (0.2, 0.19),
                (0.17, 0.17),
                (0.16, 0.1),
                (0.17, 0.02),
            ];
            m.turned(at, &side, 14, 0x00242028);
        }
    })
}

pub fn bin() -> Model {
    piece(|m| {
        let side = [
            (0.2, 0.0),
            (0.24, 0.66),
            (0.26, 0.68),
            (0.26, 0.72),
            (0.22, 0.72),
            (0.2, 0.55),
            (0.0, 0.55),
        ];
        m.turned(Vec3::default(), &side, 12, SHEET | 0x00505A58);
        for i in 0..5 {
            let random = |salt| salted(i, salt) - 0.5;
            let at = vec3(
                random(315) * 0.24,
                0.62 + random(316) * 0.1,
                random(317) * 0.24,
            );
            let color = [PAPER, RED, 0x00C88A3A][i as usize % 3];
            m.ball(at, vec3(0.07, 0.05, 0.06), 4, color);
        }
    })
}

/// a machine with drinks inside, it is always on
pub fn drinks_machine() -> Model {
    piece(|m| {
        m.soft_block(
            Vec3::default(),
            vec3(0.95, 1.86, 0.75),
            0.04,
            PAINT | 0x00802830,
        );
        m.block(
            vec3(-0.12, 0.62, 0.376),
            vec3(0.62, 1.08, 0.01),
            GLOW | 0x00405C64,
        );
        for (i, y) in [0.68, 0.96, 1.24, 1.48].into_iter().enumerate() {
            m.block(vec3(-0.12, y - 0.02, 0.385), vec3(0.6, 0.014, 0.02), STEEL);
            for k in 0..6 {
                // someone has bought the good ones
                if salted(k + i as i32 * 7, 318) < 0.3 {
                    continue;
                }
                let at = vec3(-0.36 + k as f32 * 0.096, y, 0.392);
                let color = [0x00C84038, 0x00D0A048, 0x0060A088][(k as usize + i) % 3];
                m.turned(
                    at,
                    &[(0.03, 0.0), (0.03, 0.13), (0.012, 0.17), (0.012, 0.2)],
                    7,
                    GLOW | color,
                );
            }
        }
        m.soft_block(vec3(-0.12, 0.2, 0.37), vec3(0.5, 0.2, 0.02), 0.01, DARK);
        m.soft_block(vec3(0.34, 1.0, 0.37), vec3(0.16, 0.5, 0.02), 0.01, STEEL);
        for i in 0..8 {
            let at = vec3(
                0.3 + (i % 2) as f32 * 0.075,
                1.08 + (i / 2) as f32 * 0.09,
                0.392,
            );
            m.soft_block(at, vec3(0.045, 0.045, 0.014), 0.004, GLOW | WARM);
        }
        m.letters(
            "CLIPPER",
            vec3(0.4, 1.735, 0.38),
            -RIGHT,
            UP,
            0.0135,
            GLOW | COLD,
        );
    })
}

/// a freezer for ice, outside
pub fn ice_box() -> Model {
    piece(|m| {
        m.soft_block(
            Vec3::default(),
            vec3(1.6, 1.3, 0.75),
            0.05,
            PAINT | 0x008C98A0,
        );
        for x in [-0.39, 0.39] {
            m.soft_block(
                vec3(x, 0.14, 0.37),
                vec3(0.72, 0.95, 0.03),
                0.015,
                PAINT | 0x00A8B0B4,
            );
            m.stick(
                vec3(x * 0.2, 0.45, 0.42),
                vec3(x * 0.2, 0.75, 0.42),
                (0.014, 0.014),
                5,
                STEEL,
            );
        }
        oddities::text(m, "ICE", vec3(0.013, 1.217, 0.385), 0.4, 0.022, 0x00345C80);
    })
}

/// things to eat for people who don't come. Rows of them along x, at is the left end
fn goods(m: &mut Model, at: Vec3, long: f32, salt: i32) {
    let mut x = 0.0;
    let mut i = 0;
    while x < long - 0.1 {
        let random = |k: i32| salted(i * 5 + salt * 97, k);
        let color = [
            0x00A03830, 0x00C89040, 0x00B8B0A0, 0x00507868, 0x00584C80, 0x00885030,
        ][(random(320) * 5.99) as usize];
        let here = at + vec3(x + 0.05, 0.0, (random(321) - 0.5) * 0.06);
        let still = Basis::new(0.0, 0.0);
        x += match (random(322) * 8.0) as i32 {
            // nothing
            0 => 0.12,
            // tins, one over the other
            1 | 2 => {
                for k in 0..1 + (random(323) * 1.9) as i32 {
                    let tin = [(0.0, 0.0), (0.042, 0.0), (0.042, 0.11), (0.0, 0.11)];
                    m.turned(here + UP * (k as f32 * 0.112), &tin, 8, PAINT | color);
                    m.turned(
                        here + UP * (k as f32 * 0.112 + 0.03),
                        &[(0.0435, 0.0), (0.0435, 0.05)],
                        8,
                        PAPER,
                    );
                }
                0.1
            }
            3 => {
                let bottle = [
                    (0.0, 0.0),
                    (0.036, 0.0),
                    (0.036, 0.14),
                    (0.014, 0.19),
                    (0.014, 0.235),
                    (0.0, 0.235),
                ];
                m.turned(here, &bottle, 8, PAINT | color);
                0.09
            }
            4 => {
                m.add(&snacks::munchitos(), here + RIGHT * 0.06, &still);
                0.22
            }
            5 => {
                for k in 0..1 + (random(323) * 1.9) as i32 {
                    let at = here + vec3(0.1, k as f32 * 0.131, 0.0);
                    m.add(&snacks::ambrosias(), at, &still);
                }
                0.31
            }
            6 => {
                m.add(&snacks::clipper(false), here, &still);
                0.09
            }
            _ => {
                let high = 0.17 + random(324) * 0.08;
                m.soft_block(here + RIGHT * 0.03, vec3(0.13, high, 0.07), 0.006, color);
                m.block(
                    here + vec3(0.03, high * 0.55, 0.0),
                    vec3(0.1, 0.03, 0.074),
                    PAPER,
                );
                0.17
            }
        };
        i += 1;
    }
}

/// a shelf with things on both sides, long goes along x
pub fn shelf(long: f32, salt: i32) -> Model {
    piece(|m| {
        m.soft_block(vec3(0.0, 0.0, 0.0), vec3(long, 0.13, 0.5), 0.02, METAL);
        m.block(
            vec3(0.0, 0.1, 0.0),
            vec3(long - 0.04, 1.42, 0.03),
            SHEET | 0x00605C6C,
        );
        for x in [-0.5, 0.5] {
            m.soft_block(
                vec3(x * long, 0.0, 0.0),
                vec3(0.035, 1.55, 0.5),
                0.01,
                METAL,
            );
        }
        for (i, y) in [0.14, 0.56, 0.98].into_iter().enumerate() {
            m.block(
                vec3(0.0, y - 0.015, 0.0),
                vec3(long, 0.02, 0.48),
                0x0084808C,
            );
            for side in [-1.0, 1.0] {
                m.block(
                    vec3(0.0, y - 0.025, side * 0.245),
                    vec3(long, 0.045, 0.012),
                    0x00B0A890,
                );
                let at = vec3(-long / 2.0 + 0.06, y + 0.005, side * 0.14);
                goods(m, at, long - 0.12, salt + i as i32 * 3 + side as i32);
            }
        }
        goods(
            m,
            vec3(-long / 2.0 + 0.06, 1.55, 0.0),
            long * 0.5,
            salt + 40,
        );
        m.block(vec3(0.0, 1.52, 0.0), vec3(long, 0.025, 0.3), 0x0084808C);
    })
}

/// the wall of cold drinks, its light is the only one that never fails
pub fn fridge(doors: i32) -> Model {
    let wide = doors as f32 * 0.8;
    piece(|m| {
        m.block(
            vec3(0.0, 0.0, -0.34),
            vec3(wide, 2.2, 0.06),
            GLOW | 0x00304850,
        );
        m.block(
            vec3(0.0, 2.05, 0.0),
            vec3(wide + 0.06, 0.32, 0.72),
            PAINT | 0x00505C68,
        );
        m.block(
            vec3(0.0, 0.0, 0.0),
            vec3(wide + 0.06, 0.22, 0.72),
            PAINT | 0x00505C68,
        );
        oddities::text(
            m,
            "DRINKS",
            vec3(-0.005, 2.235, 0.365),
            1.3,
            0.03,
            GLOW | COLD,
        );
        for i in 0..=doors {
            let x = i as f32 * 0.8 - wide / 2.0;
            m.soft_block(vec3(x, 0.2, 0.31), vec3(0.06, 1.88, 0.07), 0.01, STEEL);
            if i < doors {
                m.stick(
                    vec3(x + 0.1, 0.9, 0.37),
                    vec3(x + 0.1, 1.4, 0.37),
                    (0.012, 0.012),
                    5,
                    STEEL,
                );
                m.block(
                    vec3(x + 0.05, 0.25, 0.28),
                    vec3(0.02, 1.8, 0.02),
                    GLOW | COLD,
                );
            }
        }
        for (k, y) in [0.26, 0.68, 1.1, 1.52].into_iter().enumerate() {
            m.block(vec3(0.0, y - 0.02, 0.0), vec3(wide, 0.015, 0.5), STEEL);
            for i in 0..(wide / 0.12) as i32 {
                let random = salted(i + k as i32 * 40, 325);
                if random < 0.35 {
                    continue;
                }
                if random > 0.6 {
                    let at = vec3(i as f32 * 0.12 - wide / 2.0 + 0.1, y, 0.12);
                    m.add(&snacks::clipper(true), at, &Basis::new(0.0, 0.0));
                    continue;
                }
                let color = [0x00A84030, 0x00489070, 0x00C09848][(random * 99.0) as usize % 3];
                let at = vec3(i as f32 * 0.12 - wide / 2.0 + 0.1, y, 0.12);
                let bottle = [
                    (0.036, 0.0),
                    (0.036, 0.15),
                    (0.014, 0.21),
                    (0.014, 0.27),
                    (0.0, 0.27),
                ];
                m.turned(at, &bottle, 7, GLOW | (color >> 1 & 0x007F_7F7F));
            }
        }
    })
}

/// a counter to pay, people stand on +z
pub fn counter(long: f32) -> Model {
    piece(|m| {
        m.block(vec3(0.0, 0.08, 0.0), vec3(long, 0.86, 0.62), BOARDS | WOOD);
        m.block(vec3(0.0, 0.0, 0.0), vec3(long - 0.06, 0.08, 0.54), DARK);
        m.soft_block(
            vec3(0.0, 0.94, 0.0),
            vec3(long + 0.06, 0.055, 0.72),
            0.018,
            PAINT | 0x00706878,
        );
        // a machine for the money
        let at = vec3(long * 0.3, 0.995, 0.0);
        m.soft_block(at, vec3(0.42, 0.12, 0.42), 0.02, PAINT | 0x00484450);
        m.soft_block(
            at + vec3(0.0, 0.11, -0.08),
            vec3(0.4, 0.17, 0.22),
            0.03,
            PAINT | 0x00585464,
        );
        m.block(
            at + vec3(0.0, 0.18, 0.033),
            vec3(0.24, 0.07, 0.01),
            GLOW | 0x00182818,
        );
        m.letters(
            "4.12",
            at + vec3(0.09, 0.195, 0.042),
            -RIGHT,
            UP,
            0.0072,
            GLOW | 0x0070C080,
        );
        for i in 0..15 {
            let key = at
                + vec3(
                    -0.13 + (i % 5) as f32 * 0.06,
                    0.118,
                    0.06 + (i / 5) as f32 * 0.05,
                );
            m.soft_block(
                key,
                vec3(0.04, 0.015, 0.034),
                0.005,
                if i == 14 { RED } else { CREAM },
            );
        }
        // a bell to call someone, and sweets
        let bell = [
            (0.045, 0.0),
            (0.045, 0.008),
            (0.036, 0.03),
            (0.012, 0.044),
            (0.007, 0.056),
            (0.0, 0.058),
        ];
        m.turned(vec3(-long * 0.06, 0.995, 0.2), &bell, 10, STEEL);
        for k in 0..3 {
            let jar = vec3(-long * 0.4 + k as f32 * 0.17, 0.995, -0.1);
            let color = [0x00B04038, 0x00C8A048, 0x0070A890][k];
            m.turned(
                jar,
                &[(0.0, 0.0), (0.06, 0.0), (0.066, 0.1), (0.05, 0.14)],
                9,
                PAINT | color,
            );
            m.turned(jar, &[(0.055, 0.14), (0.055, 0.165), (0.0, 0.17)], 9, STEEL);
        }
    })
}

pub fn coffee_machine() -> Model {
    piece(|m| {
        m.soft_block(Vec3::default(), vec3(0.42, 0.06, 0.4), 0.015, STEEL);
        m.soft_block(vec3(0.0, 0.05, -0.12), vec3(0.4, 0.42, 0.15), 0.02, STEEL);
        m.soft_block(
            vec3(0.0, 0.36, 0.0),
            vec3(0.42, 0.18, 0.4),
            0.03,
            PAINT | 0x00302C38,
        );
        m.turned(
            vec3(0.0, 0.065, 0.05),
            &[(0.05, 0.0), (0.075, 0.07), (0.06, 0.14), (0.065, 0.16)],
            10,
            GLASS | 0x00201410,
        );
        m.ball(
            vec3(0.13, 0.44, 0.2),
            vec3(0.012, 0.012, 0.006),
            5,
            GLOW | 0x00B02C2C,
        );
    })
}

/// magazines, all of them have the same cover
/// the can of fuel, 0 is the middle of its handle
pub fn can() -> Model {
    let red = PAINT | 0x00902C28;
    let dark = 0x00581C1C;
    let mut can = Model::default();
    can.soft_block(vec3(0.0, -0.4, 0.0), vec3(0.17, 0.34, 0.3), 0.03, red);
    // a cross pressed on both sides, and the line where the halves join
    for x in [-0.086, 0.086] {
        for (a, b) in [(-0.1, 0.1), (0.1, -0.1)] {
            let (low, high) = (vec3(x, -0.34, a), vec3(x, -0.12, b));
            can.stick(low, high, (0.007, 0.007), 4, dark);
        }
    }
    can.block(vec3(0.0, -0.39, 0.0), vec3(0.008, 0.33, 0.308), dark);
    let handle = [
        (vec3(0.0, -0.065, -0.09), 0.011),
        (vec3(0.0, -0.01, -0.085), 0.011),
        (vec3(0.0, 0.0, -0.065), 0.0115),
        (vec3(0.0, 0.0, 0.045), 0.0115),
        (vec3(0.0, -0.01, 0.065), 0.011),
        (vec3(0.0, -0.065, 0.07), 0.011),
    ];
    can.pipe(&handle, 8, dark);
    can.stick(
        vec3(0.0, -0.075, 0.11),
        vec3(0.0, -0.01, 0.16),
        (0.022, 0.016),
        8,
        0x00141218,
    );
    can
}

/// the key of a room, on the floor, with its number on a piece of plastic
pub fn key() -> Model {
    piece(|m| {
        let brass = PAINT | 0x00B09040;
        for i in 0..10 {
            let point = |i: i32| {
                let (sin, cos) = (i as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
                vec3(cos * 0.022, 0.006, sin * 0.022)
            };
            m.stick(point(i), point(i + 1), (0.005, 0.005), 5, brass);
        }
        m.stick(
            vec3(0.02, 0.006, 0.0),
            vec3(0.085, 0.006, 0.0),
            (0.005, 0.005),
            6,
            brass,
        );
        for x in [0.066, 0.079] {
            m.block(vec3(x, 0.002, 0.01), vec3(0.007, 0.007, 0.018), brass);
        }
        m.soft_block(
            vec3(-0.09, 0.0, 0.0),
            vec3(0.12, 0.014, 0.06),
            0.005,
            PAINT | 0x00902C30,
        );
        m.letters(
            "4",
            vec3(-0.1, 0.0155, 0.018),
            RIGHT,
            vec3(0.0, 0.0, -1.0),
            0.005,
            PAPER,
        );
    })
}

/// lying along z
pub fn screwdriver() -> Model {
    let mut m = Model::default();
    let red = PAINT | RED;
    m.stick(
        vec3(0.0, 0.0, 0.0),
        vec3(0.0, 0.0, 0.12),
        (0.006, 0.005),
        6,
        STEEL,
    );
    let handle = [
        (vec3(0.0, 0.0, -0.12), 0.014),
        (vec3(0.0, 0.0, -0.1), 0.021),
        (vec3(0.0, 0.0, -0.02), 0.019),
        (vec3(0.0, 0.0, 0.0), 0.011),
    ];
    m.pipe(&handle, 8, red);
    m
}

/// each thing that can be found, seen from the front, 0 is its middle
/// two of them, they look at z
pub fn fog_lamps(apart: f32) -> Model {
    let mut lamps = Model::default();
    for x in [-apart / 2.0, apart / 2.0] {
        lamps.ball(
            vec3(x, 0.0, 0.03),
            vec3(0.1, 0.1, 0.06),
            9,
            PAINT | 0x00747080,
        );
        lamps.ball(
            vec3(x, 0.0, 0.07),
            vec3(0.08, 0.08, 0.04),
            9,
            GLOW | 0x00E0B050,
        );
    }
    lamps
}

pub fn memory(memory: Memory) -> Model {
    match memory {
        Memory::Photo => photograph(),
        Memory::Receipt => receipt(),
        Memory::Drawing => drawing(),
        _ => {
            let mut middle = Model::default();
            middle.add(&flat_tape(), vec3(0.0, -0.065, 0.0), &Basis::new(0.0, 0.0));
            middle
        }
    }
}

/// two people next to a car, and only one of them has a face
fn photograph() -> Model {
    let mut m = Model::default();
    let layer = |x: f32, y: f32, z: i32| vec3(x, y, 0.002 + z as f32 * 0.0012);
    let thin = |wide: f32, high: f32| vec3(wide, high, 0.001);
    m.block(vec3(0.0, -0.105, 0.0), vec3(0.24, 0.21, 0.003), PAPER);
    // a sunset, or a fire
    m.block(layer(0.0, -0.066, 0), thin(0.214, 0.156), 0x00B07848);
    m.block(layer(0.0, 0.03, 1), thin(0.214, 0.06), 0x00706078);
    m.ball(
        layer(0.062, 0.03, 1),
        vec3(0.016, 0.016, 0.001),
        8,
        0x00F6DC96,
    );
    m.block(layer(0.0, -0.066, 2), thin(0.214, 0.052), 0x00485038);
    // the car
    let car = 0x00584C62;
    m.block(layer(0.03, -0.04, 3), thin(0.13, 0.03), car);
    m.wedge(layer(0.032, -0.01, 3), thin(0.09, 0.024), 0.62, car);
    m.wedge(layer(0.032, -0.008, 4), thin(0.074, 0.018), 0.62, DARK);
    for x in [-0.01, 0.07] {
        m.ball(layer(x, -0.04, 4), vec3(0.013, 0.013, 0.001), 7, DARK);
        m.ball(layer(x, -0.04, 5), vec3(0.005, 0.005, 0.001), 6, STEEL);
    }
    // you, with the same coat, and someone taller with a hand on your shoulder
    for (x, high, coat) in [(-0.045, 0.07, 0x00586450), (-0.08, 0.084, 0x00503038)] {
        let foot = layer(x, -0.06, 6);
        m.block(foot, thin(0.017, high * 0.45), 0x002C303C);
        m.wedge(
            foot + UP * (high * 0.42),
            thin(0.028, high * 0.5),
            0.8,
            coat,
        );
        let face = foot + UP * (high * 1.06);
        m.ball(face, vec3(0.0095, 0.012, 0.001), 7, 0x00C8A088);
        m.ball(
            face + UP * 0.007,
            vec3(0.0105, 0.007, 0.0015),
            6,
            0x00302420,
        );
    }
    m.stick(
        layer(-0.07, 0.006, 8),
        layer(-0.046, 0.0, 8),
        (0.004, 0.003),
        4,
        0x00503038,
    );
    // someone has done this with a key
    for i in 0..9 {
        let random = |salt| salted(i, salt) - 0.5;
        let middle = layer(-0.08 + random(410) * 0.012, 0.03 + random(411) * 0.014, 10);
        let way = vec3(0.012 + random(412) * 0.01, random(413) * 0.03, 0.0);
        m.stick(middle - way, middle + way, (0.0014, 0.001), 3, PAPER);
    }
    m.letters(
        "4 12",
        layer(0.098, -0.084, 1),
        -RIGHT,
        UP,
        0.0016,
        0x00B04038,
    );
    m
}

/// what the coffee cost
fn receipt() -> Model {
    let mut m = Model::default();
    m.block(vec3(0.0, -0.13, 0.0), vec3(0.14, 0.26, 0.002), PAPER);
    let mut line = |words: &str, y: f32, dot: f32| {
        let words = said(words);
        let squares = (words.chars().count() * 6 - 1) as f32;
        // another language can need more letters than the paper has room for
        let dot = dot.min(0.132 / squares);
        let long = squares * dot;
        m.letters(words, vec3(long / 2.0, y, 0.0026), -RIGHT, UP, dot, DARK);
    };
    line("LAST GAS", 0.095, 0.0025);
    line("----------", 0.073, 0.002);
    line("1 COFFEE", 0.05, 0.0022);
    line("0 SLEEP", 0.027, 0.0022);
    line("----------", 0.006, 0.002);
    line("4:02", -0.03, 0.0044);
    line("DRIVE SAFELY", -0.068, 0.0018);
    // the cup left its circle
    for i in 0..16 {
        let (sin, cos) = (i as f32 / 16.0 * TAU).sin_cos();
        if i % 7 == 3 {
            continue;
        }
        let at = vec3(0.02 + cos * 0.034, -0.05 + sin * 0.034, 0.0012);
        m.ball(at, vec3(0.008, 0.008, 0.0008), 4, 0x00A07848);
    }
    m
}

/// a child has drawn the road, and the house where someone waits
fn drawing() -> Model {
    let mut m = Model::default();
    let ink = |x: f32, y: f32| vec3(x, y, 0.004);
    m.block(vec3(0.0, -0.1, 0.0), vec3(0.28, 0.2, 0.002), PAPER);
    let line = |m: &mut Model, points: &[(f32, f32)], color: u32| {
        let path: Vec<(Vec3, f32)> = points.iter().map(|&(x, y)| (ink(x, y), 0.0024)).collect();
        m.pipe(&path, 4, color);
    };
    let (blue, black) = (0x00304880, DARK);
    // the road goes up to the door
    line(
        &mut m,
        &[
            (-0.13, -0.085),
            (-0.06, -0.05),
            (-0.01, -0.02),
            (0.044, 0.0),
        ],
        black,
    );
    line(
        &mut m,
        &[(-0.06, -0.09), (0.0, -0.055), (0.04, -0.03), (0.066, 0.0)],
        black,
    );
    for (a, b) in [
        ((-0.085, -0.08), (-0.065, -0.07)),
        ((-0.03, -0.054), (-0.01, -0.042)),
    ] {
        line(&mut m, &[a, b], black);
    }
    line(
        &mut m,
        &[
            (0.02, 0.0),
            (0.02, 0.045),
            (0.095, 0.047),
            (0.094, 0.0),
            (0.02, 0.0),
        ],
        RED,
    );
    line(
        &mut m,
        &[(0.01, 0.044), (0.056, 0.086), (0.106, 0.046)],
        RED,
    );
    m.block(ink(0.036, 0.018), vec3(0.018, 0.018, 0.002), 0x00F0C040);
    m.block(ink(0.074, 0.018), vec3(0.018, 0.018, 0.002), 0x00F0C040);
    // a car with only one person, and someone in the window
    line(
        &mut m,
        &[
            (-0.1, -0.05),
            (-0.1, -0.032),
            (-0.084, -0.03),
            (-0.078, -0.016),
            (-0.054, -0.014),
            (-0.046, -0.03),
            (-0.03, -0.032),
            (-0.03, -0.046),
            (-0.1, -0.05),
        ],
        blue,
    );
    for x in [-0.085, -0.046] {
        m.ball(ink(x, -0.05), vec3(0.007, 0.007, 0.002), 6, black);
    }
    m.ball(ink(-0.066, -0.023), vec3(0.0045, 0.0055, 0.002), 6, black);
    m.ball(ink(0.074, 0.028), vec3(0.004, 0.005, 0.004), 5, black);
    // a moon with a face, it looks at the car
    m.ball(ink(-0.11, 0.05), vec3(0.017, 0.017, 0.002), 8, 0x00F0C040);
    for x in [-0.116, -0.105] {
        m.ball(ink(x, 0.053), vec3(0.002, 0.003, 0.003), 4, black);
    }
    line(
        &mut m,
        &[(-0.117, 0.044), (-0.11, 0.041), (-0.103, 0.044)],
        black,
    );
    oddities::text(
        &mut m,
        "COME BACK",
        vec3(-0.044, 0.0883, 0.002),
        0.12,
        0.0021,
        blue,
    );
    m
}

fn flat_tape() -> Model {
    let mut flat = Model::default();
    let black = PAINT | 0x00282430;
    flat.soft_block(Vec3::default(), vec3(0.21, 0.13, 0.026), 0.006, black);
    // the thicker edge where the tape is read
    flat.soft_block(
        vec3(0.0, -0.002, 0.0),
        vec3(0.15, 0.03, 0.034),
        0.005,
        black,
    );
    let label = 0x00E8E4D8;
    flat.block(vec3(0.0, 0.04, 0.0135), vec3(0.186, 0.08, 0.002), label);
    flat.block(vec3(0.0, 0.106, 0.0145), vec3(0.186, 0.006, 0.002), RED);
    flat.block(vec3(0.0, 0.043, 0.0145), vec3(0.186, 0.006, 0.002), RED);
    flat.letters(
        "4:12",
        vec3(0.075, 0.089, 0.016),
        -RIGHT,
        UP,
        0.0023,
        0x00303C70,
    );
    // the window, and a wheel on each side with its teeth
    flat.soft_block(
        vec3(0.0, 0.053, 0.0135),
        vec3(0.13, 0.034, 0.005),
        0.002,
        black,
    );
    flat.block(vec3(0.0, 0.06, 0.0165), vec3(0.04, 0.02, 0.002), 0x00604838);
    for x in [-0.043, 0.043] {
        let wheel = vec3(x, 0.07, 0.017);
        flat.ball(wheel, vec3(0.0135, 0.0135, 0.002), 7, label);
        flat.ball(wheel, vec3(0.0065, 0.0065, 0.004), 5, black);
    }
    for (x, y) in [
        (-0.096, 0.121),
        (0.096, 0.121),
        (-0.096, 0.01),
        (0.096, 0.01),
    ] {
        flat.ball(vec3(x, y, 0.013), vec3(0.004, 0.004, 0.002), 4, STEEL);
    }
    flat
}

/// a cassette, leaning a bit so its label can be read
pub fn tape() -> Model {
    piece(|m| {
        // on something that keeps it up
        m.add(&flat_tape(), vec3(0.0, 0.004, 0.0), &Basis::new(0.0, 0.42));
        m.soft_block(vec3(0.0, 0.0, -0.035), vec3(0.12, 0.05, 0.04), 0.01, CREAM);
    })
}

pub fn magazines() -> Model {
    piece(|m| {
        for x in [-0.42, 0.42] {
            m.stick(
                vec3(x, 0.0, 0.1),
                vec3(x, 1.5, -0.12),
                (0.014, 0.014),
                5,
                METAL,
            );
        }
        for row in 0..4 {
            let y = 0.32 + row as f32 * 0.3;
            let z = 0.08 - row as f32 * 0.045;
            m.stick(
                vec3(-0.42, y, z + 0.04),
                vec3(0.42, y, z + 0.04),
                (0.009, 0.009),
                4,
                METAL,
            );
            for i in 0..4 {
                let x = -0.31 + i as f32 * 0.205;
                m.block(vec3(x, y - 0.03, z), vec3(0.17, 0.24, 0.012), CREAM);
                // a face without eyes
                m.ball(
                    vec3(x, y + 0.08, z + 0.006),
                    vec3(0.042, 0.055, 0.004),
                    6,
                    0x00A08070,
                );
                m.block(vec3(x, y + 0.155, z + 0.008), vec3(0.14, 0.03, 0.004), RED);
            }
        }
    })
}

/// a box that blows air on the roof or under a window
pub fn air_box() -> Model {
    piece(|m| {
        m.soft_block(
            Vec3::default(),
            vec3(0.8, 0.46, 0.36),
            0.02,
            SHEET | 0x00807C88,
        );
        for i in 0..7 {
            m.block(
                vec3(0.0, 0.07 + i as f32 * 0.05, 0.182),
                vec3(0.68, 0.014, 0.012),
                DARK,
            );
        }
    })
}

pub fn bed() -> Model {
    piece(|m| {
        m.soft_block(
            vec3(0.0, 0.0, 0.0),
            vec3(1.5, 0.28, 2.1),
            0.03,
            BOARDS | DARK_WOOD,
        );
        m.soft_block(
            vec3(0.0, 0.26, 0.02),
            vec3(1.46, 0.24, 2.04),
            0.06,
            CLOTH | PAPER,
        );
        m.soft_block(
            vec3(0.0, 0.0, -1.08),
            vec3(1.62, 1.08, 0.08),
            0.03,
            BOARDS | DARK_WOOD,
        );
        for x in [-0.77, 0.77] {
            m.turned(
                vec3(x, 0.0, -1.08),
                &[(0.045, 0.0), (0.045, 1.12), (0.06, 1.16), (0.0, 1.24)],
                8,
                DARK_WOOD,
            );
        }
        for x in [-0.36, 0.36] {
            m.ball(
                vec3(x, 0.57, -0.76),
                vec3(0.32, 0.09, 0.19),
                8,
                CLOTH | PAPER,
            );
        }
        // the shape of someone under the blanket
        let blanket = CLOTH | 0x00684048;
        m.soft_block(vec3(0.0, 0.42, 0.34), vec3(1.52, 0.11, 1.42), 0.05, blanket);
        let shape = [
            Slice {
                at: vec3(0.32, 0.5, -0.36),
                half: (0.17, 0.08),
            },
            Slice {
                at: vec3(0.34, 0.52, -0.16),
                half: (0.24, 0.15),
            },
            Slice {
                at: vec3(0.3, 0.52, 0.2),
                half: (0.2, 0.13),
            },
            Slice {
                at: vec3(0.34, 0.51, 0.6),
                half: (0.17, 0.1),
            },
            Slice {
                at: vec3(0.3, 0.5, 0.96),
                half: (0.13, 0.09),
            },
        ];
        m.body(&shape, UP, 0.1, 12, blanket);
    })
}

/// a piece with drawers and round handles
pub fn drawers(wide: f32, high: f32, rows: i32) -> Model {
    piece(|m| {
        m.soft_block(
            vec3(0.0, 0.06, 0.0),
            vec3(wide, high - 0.09, 0.46),
            0.015,
            BOARDS | WOOD,
        );
        m.soft_block(
            vec3(0.0, high - 0.035, 0.0),
            vec3(wide + 0.05, 0.035, 0.51),
            0.01,
            WOOD,
        );
        for x in [-0.5, 0.5] {
            m.block(
                vec3(x * (wide - 0.1), 0.0, 0.0),
                vec3(0.06, 0.07, 0.4),
                DARK_WOOD,
            );
        }
        let step = (high - 0.12) / rows as f32;
        for i in 0..rows {
            let y = 0.08 + i as f32 * step;
            m.soft_block(
                vec3(0.0, y, 0.225),
                vec3(wide - 0.08, step - 0.025, 0.025),
                0.008,
                WOOD,
            );
            for x in [-0.25, 0.25] {
                m.ball(
                    vec3(x * wide, y + step * 0.45, 0.25),
                    vec3(0.018, 0.018, 0.018),
                    5,
                    STEEL,
                );
            }
        }
    })
}

/// a picture of a family, but nobody has a face
pub fn picture(people: i32) -> Model {
    piece(|m| {
        m.soft_block(
            vec3(0.0, 0.0, 0.0),
            vec3(0.62, 0.48, 0.035),
            0.012,
            DARK_WOOD,
        );
        m.block(vec3(0.0, 0.045, 0.018), vec3(0.53, 0.39, 0.004), 0x00787058);
        for i in 0..people {
            let x = (i as f32 - (people - 1) as f32 / 2.0) * 0.14;
            let high = 0.18 + salted(i, 326) * 0.07;
            m.block(
                vec3(x, 0.05, 0.022),
                vec3(0.1, high - 0.02, 0.003),
                0x00302C34,
            );
            m.ball(
                vec3(x, 0.07 + high, 0.024),
                vec3(0.03, 0.038, 0.003),
                6,
                0x00C8B8A0,
            );
        }
    })
}

pub fn rug(wide: f32, long: f32) -> Model {
    piece(|m| {
        for (k, color) in [
            (1.0, 0x00602C30),
            (0.88, 0x00A08050),
            (0.82, 0x00602C30),
            (0.5, 0x00304048),
        ] {
            let y = 0.004 * (2.0 - k);
            m.block(
                vec3(0.0, 0.0, 0.0),
                vec3(wide * k, y * 2.0, long * k),
                CLOTH | color,
            );
        }
        for side in [-0.5, 0.5] {
            for i in 0..16 {
                let x = (i as f32 / 15.0 - 0.5) * wide * 0.96;
                m.block(
                    vec3(x, 0.0, side * (long + 0.08)),
                    vec3(0.02, 0.006, 0.08),
                    CREAM,
                );
            }
        }
    })
}

pub fn stove() -> Model {
    piece(|m| {
        m.soft_block(
            Vec3::default(),
            vec3(0.62, 0.88, 0.6),
            0.02,
            PAINT | 0x00A8A498,
        );
        m.soft_block(
            vec3(0.0, 0.18, 0.29),
            vec3(0.5, 0.42, 0.03),
            0.012,
            PAINT | DARK,
        );
        m.stick(
            vec3(-0.22, 0.66, 0.33),
            vec3(0.22, 0.66, 0.33),
            (0.012, 0.012),
            5,
            STEEL,
        );
        for (x, z) in [(-0.15, -0.14), (0.15, -0.14), (0.15, 0.14), (-0.15, 0.14)] {
            m.turned(
                vec3(x, 0.88, z),
                &[(0.1, 0.0), (0.1, 0.012), (0.03, 0.014)],
                10,
                DARK,
            );
        }
        for i in 0..4 {
            m.ball(
                vec3(-0.2 + i as f32 * 0.13, 0.77, 0.305),
                vec3(0.022, 0.022, 0.016),
                6,
                DARK,
            );
        }
        // the pan is still warm
        m.turned(
            vec3(-0.15, 0.9, 0.14),
            &[
                (0.09, 0.0),
                (0.12, 0.05),
                (0.115, 0.05),
                (0.08, 0.01),
                (0.0, 0.01),
            ],
            12,
            0x00302C34,
        );
        m.stick(
            vec3(-0.15, 0.94, 0.25),
            vec3(-0.15, 0.96, 0.46),
            (0.012, 0.014),
            5,
            DARK_WOOD,
        );
    })
}

/// curtains on both sides of a window, wide is the one of the window
pub fn curtains(wide: f32, high: f32, color: u32) -> Model {
    piece(|m| {
        m.stick(
            vec3(-wide * 0.62, high, 0.05),
            vec3(wide * 0.62, high, 0.05),
            (0.012, 0.012),
            5,
            STEEL,
        );
        for side in [-1.0, 1.0] {
            // the cloth goes in and out
            for i in 0..6 {
                let x = |i: i32| side * (wide * 0.58 - i as f32 * wide * 0.055);
                let z = |i: i32| 0.05 + if i % 2 == 0 { 0.03 } else { -0.015 };
                let p = |i: i32, y: f32| vec3(x(i), y, z(i));
                m.quad(
                    [p(i, -0.1), p(i + 1, -0.1), p(i + 1, high), p(i, high)],
                    CLOTH | color,
                );
            }
        }
    })
}

/// a door of 0.9 by 2.1 with its frame, 0 is its middle
pub fn door(color: u32, number: &str) -> Model {
    piece(|m| {
        for x in [-0.51, 0.51] {
            m.soft_block(vec3(x, 0.0, 0.0), vec3(0.1, 2.2, 0.17), 0.015, DARK_WOOD);
        }
        m.soft_block(
            vec3(0.0, 2.1, 0.0),
            vec3(1.12, 0.11, 0.17),
            0.015,
            DARK_WOOD,
        );
        m.add(
            &leaf(color, number),
            vec3(-0.45, 0.0, 0.0),
            &Basis::new(0.0, 0.0),
        );
    })
}

/// only what moves of a door, 0 is its hinge and it goes to +x
pub fn leaf(color: u32, number: &str) -> Model {
    piece(|m| {
        m.block(
            vec3(0.45, 0.015, 0.0),
            vec3(0.9, 2.08, 0.045),
            BOARDS | color,
        );
        for side in [-1.0, 1.0] {
            for (y, high) in [(0.18, 0.7), (1.05, 0.85)] {
                for x in [0.25, 0.65] {
                    m.soft_block(
                        vec3(x, y, side * 0.022),
                        vec3(0.3, high, 0.022),
                        0.01,
                        color,
                    );
                }
            }
            m.ball(
                vec3(0.82, 1.0, side * 0.06),
                vec3(0.032, 0.032, 0.032),
                7,
                STEEL,
            );
            m.turned(
                vec3(0.82, 0.93, side * 0.024),
                &[(0.026, 0.0), (0.026, 0.14)],
                6,
                STEEL,
            );
        }
        let wide = (number.len() * 6) as f32 * 0.017;
        m.letters(
            number,
            vec3(0.45 + wide / 2.0, 1.62, 0.036),
            -RIGHT,
            UP,
            0.017,
            PAINT | 0x00C8A060,
        );
    })
}

/// a piece of paper on a wall, with one line
pub fn poster(lines: &[&str], wide: f32, color: u32) -> Model {
    piece(|m| {
        let high = wide * 1.35;
        m.block(vec3(0.0, 0.0, 0.0), vec3(wide, high, 0.008), color);
        let ink = if color == PAPER { DARK } else { PAPER };
        for (i, line) in lines.iter().enumerate() {
            let line = said(line);
            let long = (line.chars().count() * 6 - 1) as f32;
            let dot = (wide * 0.86 / long).min(wide * 0.032);
            let left = long * dot / 2.0;
            let y = high * 0.84 - i as f32 * wide * 0.3;
            m.letters(line, vec3(left, y, 0.008), -RIGHT, UP, dot, ink);
        }
        for (x, y) in [(-0.46, 0.02), (0.46, 0.03), (0.44, 0.96), (-0.45, 0.95)] {
            m.block(
                vec3(x * wide, y * high - 0.01, 0.005),
                vec3(0.03, 0.02, 0.006),
                CREAM,
            );
        }
    })
}

pub fn bench(long: f32) -> Model {
    piece(|m| {
        for i in 0..4 {
            let z = -0.17 + i as f32 * 0.115;
            m.soft_block(
                vec3(0.0, 0.42, z),
                vec3(long, 0.035, 0.09),
                0.01,
                BOARDS | WOOD,
            );
        }
        for i in 0..3 {
            let y = 0.58 + i as f32 * 0.12;
            m.soft_block(
                vec3(0.0, y, -0.25 - i as f32 * 0.02),
                vec3(long, 0.085, 0.03),
                0.01,
                BOARDS | WOOD,
            );
        }
        for x in [-0.4, 0.4] {
            let x = x * long;
            m.pipe(
                &[
                    (vec3(x, 0.0, 0.17), 0.02),
                    (vec3(x, 0.4, 0.15), 0.02),
                    (vec3(x, 0.41, -0.2), 0.02),
                    (vec3(x, 0.92, -0.32), 0.017),
                ],
                6,
                METAL,
            );
            m.stick(
                vec3(x, 0.0, -0.24),
                vec3(x, 0.41, -0.18),
                (0.02, 0.02),
                6,
                METAL,
            );
        }
    })
}

/// the box of a public phone, without what you hold in the hand
pub fn phone() -> Model {
    piece(|m| {
        m.soft_block(
            vec3(0.0, 0.0, 0.0),
            vec3(0.4, 0.62, 0.2),
            0.03,
            PAINT | 0x00403C4C,
        );
        m.block(
            vec3(0.05, 0.48, 0.1),
            vec3(0.2, 0.07, 0.01),
            GLOW | 0x00304030,
        );
        m.letters(
            "----",
            vec3(0.12, 0.5, 0.11),
            -RIGHT,
            UP,
            0.0065,
            GLOW | 0x0070C080,
        );
        for i in 0..12 {
            let at = vec3(
                0.1 - (i % 3) as f32 * 0.052,
                0.4 - (i / 3) as f32 * 0.05,
                0.103,
            );
            m.soft_block(at, vec3(0.036, 0.034, 0.014), 0.005, STEEL);
        }
        m.block(vec3(0.05, 0.08, 0.1), vec3(0.12, 0.07, 0.012), DARK);
        // the hook on the left
        for y in [0.16, 0.42] {
            m.soft_block(vec3(-0.13, y, 0.1), vec3(0.075, 0.03, 0.05), 0.008, STEEL);
        }
    })
}

/// a phone booth of 1.1 meters, open to +z
pub fn booth() -> Model {
    piece(|m| {
        let red = PAINT | 0x00902428;
        m.soft_block(
            vec3(0.0, 0.0, 0.0),
            vec3(1.24, 0.12, 1.24),
            0.03,
            CONCRETE | 0x00686470,
        );
        for (x, z) in [(-0.53, -0.53), (0.53, -0.53), (0.53, 0.53), (-0.53, 0.53)] {
            m.soft_block(vec3(x, 0.1, z), vec3(0.1, 2.3, 0.1), 0.015, red);
        }
        // three sides made of little windows
        for (turn, open) in [(0.25, false), (0.5, false), (0.75, false), (0.0, true)] {
            let side = piece(|m| {
                m.block(vec3(0.0, 2.12, 0.53), vec3(1.0, 0.28, 0.08), red);
                m.block(
                    vec3(0.0, 2.19, 0.575),
                    vec3(0.86, 0.16, 0.01),
                    GLOW | 0x00D8C890,
                );
                oddities::text(
                    m,
                    "PHONE",
                    vec3(-0.001, 2.288, 0.584),
                    0.8,
                    0.018,
                    GLOW | DARK,
                );
                if open {
                    return;
                }
                m.block(vec3(0.0, 0.1, 0.53), vec3(1.0, 0.34, 0.05), red);
                for i in 0..5 {
                    let y = 0.44 + i as f32 * 0.335;
                    m.block(vec3(0.0, y, 0.53), vec3(1.0, 0.028, 0.035), red);
                }
                for x in [-0.17, 0.17] {
                    m.block(vec3(x, 0.44, 0.53), vec3(0.028, 1.7, 0.035), red);
                }
            });
            m.add(&side, Vec3::default(), &Basis::new(turn * TAU, 0.0));
        }
        // a roof with a curve
        m.soft_block(vec3(0.0, 2.4, 0.0), vec3(1.26, 0.09, 1.26), 0.03, red);
        m.soft_block(vec3(0.0, 2.48, 0.0), vec3(1.1, 0.12, 1.1), 0.055, red);
        m.ball(vec3(0.0, 2.36, 0.0), vec3(0.16, 0.06, 0.16), 8, GLOW | COLD);
        m.add(&phone(), vec3(0.0, 1.1, -0.4), &Basis::new(0.0, 0.0));
        m.soft_block(vec3(0.0, 0.98, -0.34), vec3(0.8, 0.03, 0.3), 0.01, STEEL);
        // the book with all the names, one page is missing
        m.soft_block(
            vec3(0.26, 1.01, -0.3),
            vec3(0.2, 0.05, 0.26),
            0.01,
            0x00C8A048,
        );
    })
}

/// boxes left anywhere
pub fn boxes(count: i32, salt: i32) -> Model {
    piece(|m| {
        for i in 0..count {
            let random = |k: i32| salted(i + salt * 11, k);
            let size = 0.3 + random(330) * 0.2;
            let at = vec3(
                (i % 2) as f32 * 0.5 - 0.25,
                (i / 2) as f32 * 0.42,
                random(331) * 0.15,
            );
            let turn = Basis::new((random(332) - 0.5) * 0.6, 0.0);
            let one = piece(|m| {
                m.block(Vec3::default(), vec3(size, 0.4, size), 0x00846040);
                m.block(vec3(0.0, 0.4, 0.0), vec3(0.05, 0.003, size), 0x00B09868);
                m.block(
                    vec3(0.0, 0.25, size / 2.0),
                    vec3(0.05, 0.15, 0.003),
                    0x00B09868,
                );
            });
            m.add(&one, at, &turn);
        }
    })
}

/// a wall of plaster with a dark band near the floor, like the ones in old kitchens. Long goes along x
pub fn inside_wall(long: f32, high: f32, color: u32) -> Model {
    piece(|m| {
        m.block(vec3(0.0, 0.0, 0.0), vec3(long, high, 0.03), PLASTER | color);
        m.block(
            vec3(0.0, 0.0, 0.02),
            vec3(long, 0.95, 0.025),
            BOARDS | 0x00504048,
        );
        m.block(vec3(0.0, 0.95, 0.025), vec3(long, 0.05, 0.045), DARK_WOOD);
        m.block(vec3(0.0, 0.0, 0.035), vec3(long, 0.11, 0.025), DARK_WOOD);
    })
}

/// stairs that go up along -z
pub fn stairs(steps: i32) -> Model {
    piece(|m| {
        for i in 0..steps {
            let (y, z) = (i as f32 * 0.2, -(i as f32) * 0.26);
            m.block(vec3(0.0, 0.0, z), vec3(0.94, y + 0.17, 0.26), BOARDS | WOOD);
            m.soft_block(
                vec3(0.0, y + 0.17, z + 0.015),
                vec3(1.0, 0.03, 0.3),
                0.01,
                DARK_WOOD,
            );
        }
        let end = vec3(0.47, steps as f32 * 0.2 + 0.75, -(steps as f32) * 0.26);
        m.stick(vec3(0.47, 0.95, 0.0), end, (0.028, 0.028), 7, DARK_WOOD);
        for i in (0..steps).step_by(2) {
            let (y, z) = (i as f32 * 0.2 + 0.2, -(i as f32) * 0.26);
            m.stick(
                vec3(0.47, y, z),
                vec3(0.47, y + 0.78, z),
                (0.014, 0.014),
                5,
                WOOD,
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_broken_or_too_heavy() {
        let all = [
            clock(),
            chair(),
            table(vec3(1.5, 0.74, 0.9)),
            hanging_lamp(0.6),
            table_lamp(),
            street_lamp(),
            pump("0.00", 1.0),
            bollard(),
            barrel(RED),
            tires(3),
            bin(),
            drinks_machine(),
            ice_box(),
            shelf(3.4, 1),
            fridge(4),
            counter(3.2),
            coffee_machine(),
            magazines(),
            air_box(),
            bed(),
            drawers(1.0, 0.7, 2),
            picture(3),
            rug(2.0, 3.0),
            stove(),
            curtains(1.2, 1.4, RED),
            door(RED, "4"),
            poster(&["HELLO"], 0.5, PAPER),
            bench(3.0),
            booth(),
            boxes(3, 1),
            inside_wall(4.0, 3.0, CREAM),
            stairs(9),
        ];
        for (i, model) in all.iter().enumerate() {
            let count = model.triangles.len();
            assert!((20..12_000).contains(&count), "{i} has {count}");
            for triangle in &model.triangles {
                for v in triangle.corners.iter().chain(&triangle.normals) {
                    assert!((v.x + v.y + v.z).is_finite(), "{i}");
                }
            }
        }
    }
}
