use crate::random::{noise, salted};
use crate::sprite::{Canvas, Sprite, folds, limb, outline, oval, plain, polygon};

// the ones that are bigger than the trees. They are painted with more dots than people,
// and with big shapes, because from the road only the big shapes can be seen

const INK: u32 = 0x000C080E;
const BARK: u32 = 0x005C5048;
const PALE: u32 = 0x00B8B0A8;
const BONE: u32 = 0x00E8E4D8;
const BLOOD: u32 = 0x00602024;
const WINDOW: u32 = 0x00FFB850;
const DOTS: f32 = 260.0;

/// grooves that go along the body, like in old wood or in very thin people
fn grooves(size: f32, salt: i32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let bend = noise(x * 7.0, y * 3.0, salt) * 5.0;
        let line = (x * 95.0 / size + bend).sin();
        let patch = noise(x * 22.0, y * 9.0, salt + 1) - 0.5;
        patch * 0.35 - (1.0 - line.abs()).powi(4) * 0.32
    }
}

/// skin with things under it
fn skin(salt: i32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let vein = noise(x * 13.0, y * 6.0, salt) - 0.5;
        let vein = (1.0 - vein.abs() * 22.0).max(0.0);
        (noise(x * 34.0, y * 34.0, salt + 1) - 0.5) * 0.22 - vein * 0.22
    }
}

/// a line with a dark side, for wrinkles and bones
fn crease<const N: usize>(c: &mut Canvas, points: [(f32, f32, f32); N], amount: f32) {
    c.shade(limb(points), 0.004, amount);
}

/// a hand that hangs open, with every bone. Way is where the fingers go, in radians, 0 is down
fn hand(c: &mut Canvas, (x, y): (f32, f32), side: f32, way: f32, size: f32, color: u32) {
    let to = |across: f32, down: f32| {
        let (sin, cos) = way.sin_cos();
        let (a, d) = (across * side * size, down * size);
        (x + a * cos + d * sin, y - d * cos + a * sin)
    };
    let dot = |across: f32, down: f32, thick: f32| {
        let (x, y) = to(across, down);
        (x, y, thick * size)
    };
    let salt = (x * 90.0) as i32 + 700;
    let palm = limb([dot(0.0, 0.0, 0.026), dot(0.004, 0.075, 0.047)]);
    c.paint(palm, 0.035 * size, color, skin(salt));
    // the thumb is the one closer to the body
    let fingers: [[(f32, f32); 4]; 5] = [
        [
            (-0.03, 0.03),
            (-0.085, 0.085),
            (-0.092, 0.145),
            (-0.07, 0.19),
        ],
        [
            (-0.03, 0.095),
            (-0.047, 0.185),
            (-0.04, 0.262),
            (-0.026, 0.315),
        ],
        [
            (-0.004, 0.105),
            (-0.006, 0.208),
            (0.0, 0.295),
            (0.004, 0.355),
        ],
        [(0.021, 0.1), (0.034, 0.195), (0.036, 0.275), (0.03, 0.33)],
        [
            (0.042, 0.085),
            (0.069, 0.155),
            (0.076, 0.215),
            (0.066, 0.262),
        ],
    ];
    for (i, joints) in fingers.into_iter().enumerate() {
        let bone = |k: usize, thick: f32| dot(joints[k].0, joints[k].1, thick);
        let finger = limb([
            bone(0, 0.0165),
            bone(1, 0.0125),
            bone(2, 0.0105),
            bone(3, 0.0045),
        ]);
        c.paint(finger, 0.013 * size, color, skin(salt + 3 + i as i32));
        // the knuckles are wider than the rest
        for k in [1, 2] {
            let (x, y, thick) = bone(k, 0.0155 - k as f32 * 0.0012);
            c.paint(oval(x, y, thick, thick * 1.15), 0.012 * size, color, plain);
            let (a, b) = (
                dot(joints[k].0 - 0.008, joints[k].1 + 0.002, 0.001),
                dot(joints[k].0 + 0.008, joints[k].1 + 0.002, 0.001),
            );
            crease(c, [a, b], 0.45);
        }
        // a nail, black
        let (from, to) = (
            bone(3, 0.0055),
            dot(joints[3].0, joints[3].1 + 0.034, 0.0012),
        );
        c.paint(limb([from, to]), 0.006 * size, 0x00342C30, plain);
        // the tendon goes up to the wrist
        crease(c, [bone(0, 0.002), dot(0.0, 0.01, 0.001)], 0.68);
    }
}

/// a branch and its children
fn branch(c: &mut Canvas, from: (f32, f32), way: f32, size: (f32, f32), salt: i32) {
    let (long, thick) = size;
    let bend = (salted(salt, 710) - 0.5) * 0.5;
    let point = |t: f32, bend: f32| {
        let way = way + bend;
        (from.0 + way.sin() * long * t, from.1 + way.cos() * long * t)
    };
    let (knee, to) = (point(0.5, bend), point(1.0, 0.0));
    let shape = limb([
        (from.0, from.1, thick),
        (knee.0, knee.1, thick * 0.8),
        (to.0, to.1, thick * 0.5),
    ]);
    c.paint(shape, thick, BARK, grooves(0.5, 711));
    if thick < 0.0045 {
        return;
    }
    for (i, turn) in [-0.62, 0.42].into_iter().enumerate() {
        let salt = salt * 2 + i as i32 + 1;
        let turn = turn * (0.6 + 0.8 * salted(salt, 712));
        let start = if i == 0 { to } else { knee };
        branch(c, start, way + turn, (long * 0.7, thick * 0.58), salt);
    }
}

/// someone who stood still for so long that a wood grew on them, and someone lives inside
pub fn elder() -> Sprite {
    let mut canvas = Canvas::new([-0.85, 0.85, 0.0, 2.45], DOTS);
    let c = &mut canvas;
    for (side, salt) in [(-1.0f32, 3), (1.0, 11)] {
        branch(c, (side * 0.045, 1.76), side * 0.55, (0.24, 0.022), salt);
        branch(c, (side * 0.1, 1.42), side * 0.85, (0.15, 0.013), salt + 5);
    }
    // legs of wood, and the roots
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            let out = side * (0.04 + i as f32 * 0.055);
            let root = limb([
                (side * 0.12, 0.13, 0.03),
                (side * 0.13 + out * 0.5, 0.055, 0.021),
                (side * 0.13 + out, 0.012, 0.007),
            ]);
            c.paint(root, 0.02, BARK, grooves(0.7, 720 + i));
        }
        let leg = limb([
            (side * 0.12, 0.08, 0.042),
            (side * 0.135, 0.43, 0.037),
            (side * 0.115, 0.5, 0.05),
            (side * 0.07, 0.92, 0.06),
        ]);
        c.paint(leg, 0.05, BARK, grooves(0.8, 725));
        for y in [0.47, 0.5, 0.53] {
            crease(
                c,
                [(side * 0.09, y, 0.003), (side * 0.155, y + 0.008, 0.002)],
                0.5,
            );
        }
    }
    let trunk = outline([
        (0.8, -0.12, 0.12),
        (0.95, -0.085, 0.085),
        (1.1, -0.115, 0.12),
        (1.3, -0.185, 0.18),
        (1.42, -0.2, 0.195),
        (1.5, -0.1, 0.1),
        (1.56, -0.04, 0.04),
    ]);
    c.paint(trunk, 0.1, BARK, grooves(1.0, 730));
    // bark that comes off, over the hips
    for i in 0..15 {
        let x = -0.125 + i as f32 * 0.018;
        let end = 0.82 - 0.06 - salted(i, 732) * 0.24;
        let strip = limb([(x, 0.9, 0.013), (x * 1.15, end, 0.004)]);
        c.paint(strip, 0.013, 0x004C4038, grooves(0.5, 733));
    }
    // the ribs are open like a door, there is a small house inside
    let hole = || {
        outline([
            (1.03, -0.03, 0.035),
            (1.12, -0.082, 0.085),
            (1.28, -0.11, 0.11),
            (1.39, -0.07, 0.075),
            (1.42, -0.02, 0.02),
        ])
    };
    c.shade(
        outline([
            (1.0, -0.06, 0.06),
            (1.12, -0.11, 0.11),
            (1.28, -0.14, 0.14),
            (1.41, -0.1, 0.1),
            (1.45, -0.03, 0.03),
        ]),
        0.03,
        0.45,
    );
    c.ink(hole(), INK);
    let house = polygon([
        (-0.045, 1.115),
        (0.05, 1.115),
        (0.05, 1.22),
        (0.0, 1.28),
        (-0.045, 1.22),
    ]);
    c.ink(house, 0x00483038);
    for (x, y) in [(-0.024, 1.19), (0.026, 1.19), (0.026, 1.145)] {
        c.shine(oval(x, y, 0.011, 0.014), WINDOW);
        c.ink(limb([(x, y - 0.014, 0.0004), (x, y + 0.014, 0.0004)]), INK);
    }
    c.ink(limb([(-0.024, 1.12, 0.009), (-0.024, 1.145, 0.009)]), INK);
    for i in 0..5 {
        let y = 1.11 + i as f32 * 0.062;
        let wide = 0.1 + (i as f32 * 0.8).sin() * 0.055;
        for side in [-1.0, 1.0] {
            // each rib is broken at a different point
            let end = 0.045 + salted(i + side as i32 * 9, 731) * 0.03;
            let rib = limb([
                (side * wide, y + 0.03, 0.011),
                (side * wide * 0.8, y + 0.004, 0.01),
                (side * end, y - 0.018, 0.005),
            ]);
            c.paint(rib, 0.01, 0x00887868, plain);
        }
    }

    // arms that reach the floor if they want
    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.18, 1.41, 0.056),
            (side * 0.27, 1.2, 0.04),
            (side * 0.325, 0.99, 0.034),
            (side * 0.315, 0.95, 0.042),
            (side * 0.35, 0.7, 0.031),
            (side * 0.33, 0.52, 0.022),
        ]);
        c.paint(arm, 0.045, BARK, grooves(0.7, 735));
        crease(
            c,
            [(side * 0.28, 0.955, 0.003), (side * 0.35, 0.97, 0.002)],
            0.45,
        );
        hand(c, (side * 0.33, 0.53), side, side * 0.1, 1.25, 0x006C6058);
        // moss and rags
        for i in 0..9 {
            let t = i as f32 / 9.0;
            let x = side * (0.19 + t * 0.13);
            let y = 1.4 - t * 0.42;
            let long = 0.05 + salted(i, 736) * 0.17;
            let rag = limb([(x, y, 0.009), (x + side * 0.006, y - long, 0.002)]);
            c.paint(rag, 0.008, 0x00404838, plain);
        }
    }

    // the head hangs forward, it is only a knot of wood with holes
    let skull = outline([
        (1.49, -0.012, 0.022),
        (1.54, -0.05, 0.058),
        (1.62, -0.075, 0.078),
        (1.7, -0.092, 0.09),
        (1.78, -0.07, 0.07),
        (1.82, -0.02, 0.02),
    ]);
    c.paint(skull, 0.06, 0x00706458, grooves(0.55, 740));
    for side in [-1.0, 1.0] {
        c.shade(oval(side * 0.04, 1.685, 0.038, 0.036), 0.02, 0.4);
        c.ink(oval(side * 0.04, 1.68, 0.023, 0.027), INK);
        c.shine(oval(side * 0.038, 1.676, 0.0052, 0.0052), 0x00F0F0D8);
        crease(
            c,
            [(side * 0.02, 1.64, 0.003), (side * 0.055, 1.58, 0.002)],
            0.45,
        );
    }
    let mouth = limb([
        (0.004, 1.61, 0.006),
        (0.0, 1.575, 0.017),
        (0.006, 1.53, 0.005),
    ]);
    c.ink(mouth, INK);
    // the crows are used to it
    for (x, y, way) in [(-0.17, 1.5, 1.0), (0.21, 1.47, -1.0f32), (0.15, 1.5, 1.0)] {
        let body = limb([(x, y, 0.017), (x - way * 0.035, y - 0.02, 0.005)]);
        c.paint(body, 0.02, 0x00242030, plain);
        c.paint(
            oval(x + way * 0.012, y + 0.02, 0.011, 0.01),
            0.01,
            0x00242030,
            plain,
        );
    }
    canvas.finish()
}

/// a mother with a very big dress, she has found a lamp of the road and she takes care of it
pub fn mother() -> Sprite {
    let mut canvas = Canvas::new([-0.62, 0.62, 0.0, 2.0], DOTS);
    let c = &mut canvas;
    let hair = 0x00282028;
    // hair behind
    let behind = outline([
        (0.72, -0.26, 0.27),
        (1.0, -0.25, 0.25),
        (1.4, -0.21, 0.21),
        (1.7, -0.14, 0.14),
        (1.84, -0.05, 0.05),
    ]);
    c.paint(behind, 0.07, hair, grooves(0.7, 750));
    for i in 0..15 {
        let x = -0.245 + i as f32 * 0.035;
        let end = 0.72 - 0.05 - salted(i, 754) * 0.22;
        c.paint(
            limb([(x, 0.8, 0.021), (x * 1.04, end, 0.003)]),
            0.02,
            hair,
            plain,
        );
    }
    let dress = outline([
        (0.015, -0.5, 0.52),
        (0.12, -0.47, 0.48),
        (0.4, -0.36, 0.37),
        (0.7, -0.24, 0.25),
        (0.98, -0.145, 0.145),
        (1.1, -0.14, 0.14),
        (1.3, -0.19, 0.19),
        (1.42, -0.18, 0.18),
        (1.5, -0.06, 0.06),
    ]);
    let cloth = folds(3.4, 0.97, 751);
    let fall = move |x: f32, y: f32| {
        // the folds open from the waist, like a fan
        let open = x / (0.13 + (1.0 - y).max(0.0) * 0.38);
        let fold = (open * 21.0 + noise(open * 4.0, y * 2.0, 752) * 3.0).sin();
        let deep = (1.0 - y).clamp(0.0, 1.0);
        cloth(x, y) * 0.5 + fold * 0.2 * deep - (1.0 - fold.abs()).powi(4) * 0.2 * deep
    };
    c.paint(dress, 0.16, 0x00A8A0A0, fall);
    // the mud goes up, and it is not only mud
    for i in 0..40 {
        let x = -0.5 + i as f32 * 0.0256;
        let top = 0.1 + salted(i, 753) * 0.3;
        c.shade(limb([(x, -0.02, 0.04), (x * 0.9, top, 0.012)]), 0.045, 0.72);
    }
    for i in 0..34 {
        // many small hands have pulled from it
        let random = |k: i32| salted(i, 755 + k);
        let y = 0.07 + random(0) * random(0) * 0.5;
        let x = (random(1) - 0.5) * 1.5 * (0.49 - y * 0.34);
        c.ink(oval(x, y, 0.012, 0.012), BLOOD);
        for finger in -2..=2 {
            let way = finger as f32 * 0.36 + random(2) - 0.5;
            let end = (x + way.sin() * 0.027, y + way.cos() * 0.027);
            c.ink(limb([(x, y, 0.004), (end.0, end.1, 0.003)]), BLOOD);
        }
        let end = y - 0.03 - random(3) * 0.09;
        c.ink(limb([(x, y, 0.003), (x, end, 0.001)]), BLOOD);
    }
    // holes in the cloth, someone looks from the inside
    for (x, y, size) in [(-0.2, 0.42, 0.03), (0.16, 0.6, 0.022), (0.27, 0.27, 0.034)] {
        c.shade(oval(x, y, size * 1.5, size * 1.3), 0.02, 0.6);
        c.ink(oval(x, y, size, size * 0.75), INK);
        for side in [-1.0, 1.0] {
            c.shine(oval(x + side * size * 0.36, y, 0.0045, 0.0045), 0x00D8D8C0);
        }
    }
    // a belt of rope, and a collar
    crease(c, [(-0.15, 1.03, 0.012), (0.15, 1.03, 0.012)], 0.45);
    for i in 0..13 {
        let x = -0.09 + i as f32 * 0.015;
        let y = 1.43 - (0.09 - x.abs()) * 0.6;
        c.paint(oval(x, y, 0.012, 0.017), 0.01, BONE, plain);
    }

    // sleeves, and the hands around the lamp
    let light = (0.0, 1.13);
    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.175, 1.37, 0.06),
            (side * 0.275, 1.12, 0.062),
            (side * 0.19, 1.0, 0.06),
            (side * 0.13, 1.03, 0.046),
        ]);
        c.paint(arm, 0.05, 0x00989094, folds(1.2, 0.5, 760));
        for i in 0..5 {
            let x = side * (0.17 + i as f32 * 0.017);
            let long = 0.05 + salted(i, 761) * 0.13;
            let rag = limb([(x, 0.99, 0.011), (x + side * 0.008, 0.99 - long, 0.002)]);
            c.paint(rag, 0.01, 0x00807880, plain);
        }
    }
    c.shine(oval(light.0, light.1, 0.052, 0.058), WINDOW);
    c.shine(oval(light.0, light.1, 0.032, 0.036), 0x00FFF0C0);
    c.paint(
        polygon([(-0.06, 1.18), (0.06, 1.18), (0.03, 1.215), (-0.03, 1.215)]),
        0.02,
        0x00383440,
        plain,
    );
    // the cable is still there
    c.ink(
        limb([
            (0.0, 1.075, 0.004),
            (0.03, 0.9, 0.004),
            (-0.03, 0.7, 0.004),
            (0.02, 0.48, 0.004),
        ]),
        INK,
    );
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            let y = 1.165 - i as f32 * 0.03;
            let start = (side * 0.115, 1.075 - i as f32 * 0.012);
            let finger = limb([
                (start.0, start.1, 0.013),
                (side * 0.078, y, 0.0105),
                (side * (0.018 + 0.008 * i as f32), y + 0.004, 0.0055),
            ]);
            c.paint(finger, 0.011, PALE, skin(765 + i));
            c.paint(oval(side * 0.078, y, 0.0135, 0.0125), 0.01, PALE, plain);
        }
    }

    // a face of porcelain
    let neck = limb([(0.0, 1.45, 0.04), (0.0, 1.56, 0.034)]);
    c.paint(neck, 0.03, 0x00908880, plain);
    let face = outline([
        (1.5, -0.022, 0.022),
        (1.53, -0.052, 0.052),
        (1.6, -0.083, 0.083),
        (1.68, -0.098, 0.098),
        (1.76, -0.09, 0.09),
        (1.81, -0.04, 0.04),
    ]);
    c.paint(face, 0.07, BONE, plain);
    for side in [-1.0f32, 1.0] {
        let eye = side * 0.043;
        c.shade(oval(eye, 1.655, 0.034, 0.028), 0.02, 0.6);
        let lid = limb([
            (eye - 0.024, 1.655, 0.003),
            (eye, 1.644, 0.004),
            (eye + 0.024, 1.655, 0.003),
        ]);
        c.ink(lid, INK);
        for i in -2..=2 {
            let x = eye + i as f32 * 0.01;
            c.ink(
                limb([(x, 1.645, 0.001), (x + i as f32 * 0.002, 1.632, 0.001)]),
                INK,
            );
        }
        // what she cries is not water
        for (shift, end) in [(-0.008, 1.55), (0.006, 1.585)] {
            let tear = limb([(eye + shift, 1.642, 0.004), (eye + shift, end, 0.002)]);
            c.ink(tear, 0x00201820);
        }
        c.shade(oval(side * 0.066, 1.59, 0.018, 0.03), 0.015, 0.75);
    }
    c.shade(
        polygon([(0.002, 1.65), (0.014, 1.605), (-0.004, 1.6)]),
        0.004,
        0.65,
    );
    c.ink(oval(0.0, 1.568, 0.015, 0.0065), 0x00702830);
    // it fell once
    c.ink(
        limb([
            (0.03, 1.8, 0.002),
            (0.055, 1.74, 0.002),
            (0.04, 1.71, 0.002),
            (0.08, 1.67, 0.001),
        ]),
        INK,
    );
    c.ink(limb([(0.055, 1.74, 0.0015), (0.092, 1.735, 0.001)]), INK);
    c.ink(
        polygon([(0.04, 1.755), (0.06, 1.745), (0.052, 1.725), (0.036, 1.73)]),
        INK,
    );
    // hair on both sides, down to the waist
    for side in [-1.0, 1.0] {
        for i in 0..8 {
            let t = i as f32 / 7.0;
            let lock = limb([
                (side * 0.006, 1.825 - t * 0.01, 0.014),
                (side * (0.066 + t * 0.034), 1.755, 0.015),
                (side * (0.09 + t * 0.04), 1.6, 0.015),
                (side * (0.1 + t * 0.075), 1.3, 0.013),
                (side * (0.12 + t * 0.1), 1.0 - salted(i, 768) * 0.22, 0.003),
            ]);
            c.paint(lock, 0.014, hair, grooves(0.3, 770 + i));
        }
    }
    canvas.finish()
}

/// skin and bones, four arms and two mouths. The one of the face is the small one
pub fn hunger() -> Sprite {
    let mut canvas = Canvas::new([-0.78, 0.78, 0.0, 2.12], DOTS);
    let c = &mut canvas;
    let color = 0x00A49C98;
    for side in [-1.0, 1.0] {
        // the arms of behind go up a bit before falling
        let arm = limb([
            (side * 0.14, 1.36, 0.04),
            (side * 0.37, 1.45, 0.03),
            (side * 0.41, 1.43, 0.034),
            (side * 0.53, 1.13, 0.024),
            (side * 0.555, 1.02, 0.018),
        ]);
        c.paint(arm, 0.035, 0x00807878, skin(780));
        hand(c, (side * 0.553, 1.03), side, side * 0.22, 1.05, 0x00807878);
    }
    for side in [-1.0, 1.0] {
        c.paint(oval(side * 0.15, 0.03, 0.07, 0.032), 0.03, color, plain);
        for i in 0..4 {
            let x = side * (0.12 + i as f32 * 0.027);
            c.paint(oval(x, 0.018, 0.015, 0.018), 0.015, color, plain);
        }
        let leg = limb([
            (side * 0.145, 0.06, 0.028),
            (side * 0.16, 0.3, 0.035),
            (side * 0.15, 0.49, 0.031),
            (side * 0.145, 0.53, 0.047),
            (side * 0.125, 0.6, 0.036),
            (side * 0.075, 0.93, 0.058),
        ]);
        c.paint(leg, 0.04, color, skin(785));
        c.shade(oval(side * 0.145, 0.5, 0.03, 0.013), 0.01, 0.55);
        crease(
            c,
            [(side * 0.15, 0.44, 0.005), (side * 0.15, 0.12, 0.002)],
            0.72,
        );
    }
    let trunk = outline([
        (0.8, -0.1, 0.1),
        (0.88, -0.145, 0.145),
        (0.97, -0.115, 0.115),
        (1.08, -0.1, 0.1),
        (1.2, -0.16, 0.16),
        (1.36, -0.185, 0.185),
        (1.44, -0.16, 0.16),
        (1.5, -0.045, 0.045),
    ]);
    c.paint(trunk, 0.09, color, skin(790));
    // what is left of some clothes
    for i in 0..13 {
        let x = -0.14 + i as f32 * 0.0235;
        let long = 0.14 + salted(i, 791) * 0.2;
        let rag = limb([(x, 0.9, 0.018), (x * 1.1, 0.9 - long, 0.004)]);
        c.paint(rag, 0.016, 0x00483840, folds(0.5, 0.9, 792));
    }
    for i in 0..6 {
        let y = 1.4 - i as f32 * 0.04;
        for side in [-1.0, 1.0] {
            let wide = 0.155 - (i as f32 - 1.0).abs() * 0.009;
            let rib = |shift: f32, thick: f32| {
                limb([
                    (side * 0.014, y + shift, thick),
                    (side * wide * 0.6, y - 0.008 + shift, thick),
                    (side * wide, y - 0.042 + shift, thick * 0.6),
                ])
            };
            c.shade(rib(-0.016, 0.009), 0.006, 0.42);
            c.shade(rib(0.002, 0.005), 0.004, 1.2);
        }
    }
    crease(c, [(0.0, 1.45, 0.005), (0.0, 1.18, 0.003)], 0.55);
    // the big mouth goes from the chest to the belly
    let lips = |grow: f32| {
        outline([
            (0.87 - grow, -0.004, 0.004),
            (0.93, -0.036 - grow, 0.036 + grow),
            (1.03, -0.058 - grow, 0.058 + grow),
            (1.13, -0.036 - grow, 0.036 + grow),
            (1.2 + grow, -0.004, 0.004),
        ])
    };
    c.shade(lips(0.028), 0.02, 0.5);
    c.ink(lips(0.012), 0x00702C30);
    c.ink(lips(0.0), INK);
    for i in 0..13 {
        let y = 0.905 + i as f32 * 0.0215;
        let wide = 0.058 * ((y - 0.87) / 0.33 * std::f32::consts::PI).sin();
        for side in [-1.0, 1.0] {
            let long = wide * (0.5 + salted(i + side as i32 * 20, 795) * 0.35);
            let tooth = limb([
                (side * (wide + 0.004), y, 0.0075),
                (side * (wide - long), y - 0.004, 0.001),
            ]);
            c.ink(tooth, BONE);
        }
    }

    for side in [-1.0, 1.0] {
        let arm = limb([
            (side * 0.165, 1.4, 0.052),
            (side * 0.235, 1.2, 0.031),
            (side * 0.265, 1.02, 0.028),
            (side * 0.262, 0.98, 0.039),
            (side * 0.285, 0.8, 0.029),
            (side * 0.27, 0.6, 0.019),
        ]);
        c.paint(arm, 0.04, color, skin(800));
        c.shade(oval(side * 0.262, 0.985, 0.024, 0.012), 0.01, 0.55);
        crease(
            c,
            [(side * 0.28, 0.92, 0.004), (side * 0.272, 0.64, 0.002)],
            0.65,
        );
        // someone sewed the shoulder
        for i in 0..5 {
            let y = 1.32 + i as f32 * 0.021;
            let x = side * (0.128 + i as f32 * 0.004);
            c.ink(
                limb([(x - 0.013, y, 0.0015), (x + 0.013, y + 0.008, 0.0015)]),
                INK,
            );
        }
        hand(c, (side * 0.27, 0.61), side, side * 0.06, 1.3, color);
    }

    // a neck with too many bones
    let neck = limb([(0.0, 1.45, 0.043), (0.02, 1.57, 0.031), (0.0, 1.68, 0.034)]);
    c.paint(neck, 0.03, color, skin(805));
    for i in 0..5 {
        let y = 1.49 + i as f32 * 0.032;
        crease(c, [(-0.022, y, 0.003), (0.045, y + 0.006, 0.003)], 0.5);
    }
    // the head falls to one side, there are no eyes. It never needed them
    let head = limb([(-0.02, 1.71, 0.062), (0.03, 1.86, 0.093)]);
    c.paint(head, 0.07, color, skin(806));
    for (x, y) in [(-0.013, 1.845), (0.066, 1.835)] {
        c.shade(oval(x, y, 0.034, 0.029), 0.02, 0.45);
        // two crosses of thread
        for way in [-1.0, 1.0] {
            let cross = limb([
                (x - 0.017, y - 0.013 * way, 0.0025),
                (x + 0.017, y + 0.013 * way, 0.0025),
            ]);
            c.ink(cross, INK);
        }
    }
    c.ink(oval(0.013, 1.795, 0.005, 0.01), INK);
    c.ink(oval(0.031, 1.792, 0.005, 0.01), INK);
    let grin = |grow: f32| {
        limb([
            (-0.072, 1.765, 0.004 + grow),
            (-0.03, 1.722, 0.013 + grow),
            (0.02, 1.715, 0.015 + grow),
            (0.082, 1.765, 0.004 + grow),
        ])
    };
    c.ink(grin(0.006), BLOOD);
    c.ink(grin(0.0), BONE);
    for i in 0..12 {
        let x = -0.066 + i as f32 * 0.0128;
        c.ink(
            limb([(x, 1.69, 0.0004), (x + 0.004, 1.78, 0.0004)]),
            0x00403030,
        );
    }
    // three long hairs
    for (x, end) in [(0.0, -0.13), (0.04, 0.16), (0.075, 0.2)] {
        let hair = limb([
            (x, 1.945, 0.004),
            (x + end * 0.4, 1.985, 0.003),
            (x + end, 1.8, 0.002),
        ]);
        c.paint(hair, 0.004, 0x00302830, plain);
    }
    canvas.finish()
}
