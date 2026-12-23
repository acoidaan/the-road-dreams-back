use crate::random::{noise, salted2, smooth};
use crate::vec3::Vec3;

// what a surface is made of, it is the high half of the top byte of a color.
// they are painted from the point of the world, so they only work on things that don't move
pub const TEXTURE: u32 = 0xF000_0000;
pub const BRICK: u32 = 0x1000_0000;
pub const PLASTER: u32 = 0x2000_0000;
/// vertical boards
pub const BOARDS: u32 = 0x3000_0000;
pub const TILES: u32 = 0x4000_0000;
pub const BARK: u32 = 0x5000_0000;
/// metal sheets with waves
pub const SHEET: u32 = 0x6000_0000;
pub const RUSTY: u32 = 0x7000_0000;
pub const CLOTH: u32 = 0x8000_0000;
pub const CONCRETE: u32 = 0x9000_0000;

/// how light a point of a surface is, around 1, pixel is how many meters a pixel takes there
pub fn shade(color: u32, point: Vec3, normal: Vec3, pixel: f32) -> f32 {
    let texture = color & TEXTURE;
    if texture == 0 {
        return 1.0;
    }

    // look at the surface straight from the direction it faces the most
    let (x, y, z) = (normal.x.abs(), normal.y.abs(), normal.z.abs());
    let (u, v) = if y > x && y > z {
        (point.x, point.z)
    } else if x > z {
        (point.z, point.y)
    } else {
        (point.x, point.y)
    };
    // a line of this size disappears little by little far away, or it would flicker
    let near = |size: f32| (1.5 - pixel / size).clamp(0.0, 1.0);
    // dark line at the start of each part, from 0 to 1
    let line =
        |t: f32, size: f32| ((t.rem_euclid(1.0) * size < 0.018_f32.max(pixel)) as i32) as f32;
    let stains = noise(u * 0.9, v * 0.6, 150) * 0.6 + noise(u * 2.7, v * 1.9, 151) * 0.4;

    match texture {
        BRICK => {
            let row = (v / 0.11).floor();
            let along = u / 0.26 + row.rem_euclid(2.0) * 0.5;
            let mortar = line(v / 0.11, 0.11).max(line(along, 0.26));
            let brick = salted2(along.floor() as i32, row as i32, 152) * 0.3;
            1.05 - stains * 0.3 - (mortar * 0.4 + brick) * near(0.08)
        }
        PLASTER => {
            // it falls off in patches and gets dirty near the floor
            let bare = smooth((stains - 0.62) * 9.0) * 0.28;
            let speck = noise(u * 24.0, v * 24.0, 153) * 0.12 * near(0.05);
            1.12 - stains * 0.3 - bare - speck
        }
        BOARDS => {
            let board = (u / 0.17).floor();
            let tone = salted2(board as i32, 0, 154) * 0.3;
            let grain = noise(u * 55.0, v * 3.0, 155) * 0.25;
            1.15 - tone - (grain + line(u / 0.17, 0.17) * 0.5) * near(0.06)
        }
        TILES => {
            let (column, row) = ((u / 0.4).floor() as i32, (v / 0.4).floor() as i32);
            let check = if (column + row).rem_euclid(2) == 0 {
                0.0
            } else {
                0.22
            };
            let gap = line(u / 0.4, 0.4).max(line(v / 0.4, 0.4)) * 0.3 * near(0.1);
            1.08 - check - gap - stains * 0.2
        }
        BARK => {
            let cracks = noise(u * 16.0 + point.z * 11.0, v * 2.2, 156);
            1.2 - smooth(cracks) * 0.6 * near(0.09)
        }
        SHEET => {
            let wave = (u * std::f32::consts::TAU / 0.16).sin() * 0.16 * near(0.06);
            1.0 + wave - stains * 0.25
        }
        RUSTY => 1.15 - smooth((stains - 0.4) * 4.0) * 0.5 - noise(u * 19.0, v * 7.0, 157) * 0.15,
        CLOTH => 1.05 - noise(u * 9.0, v * 5.0, 158) * 0.25,
        _ => {
            let speck = noise(u * 21.0, v * 21.0, 159) * 0.18 * near(0.05);
            // poured in squares, some of them are newer
            let (column, row) = ((u / 2.6).floor() as i32, (v / 2.6).floor() as i32);
            let square = salted2(column, row, 160) * 0.12;
            let joint = line(u / 2.6, 2.6).max(line(v / 2.6, 2.6)) * 0.3 * near(0.08);
            1.08 - stains * 0.12 - square - speck * 0.6 - joint
        }
    }
}
