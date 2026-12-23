use crate::barriers::TREE_AT;
use crate::biome::{Biome, blend};
use crate::camera::View;
use crate::color::split;
use crate::random::{noise, salted, smooth};
use crate::road::{PLACE_EVERY, ROAD_HALF_WIDTH, STRETCH, road_center, road_height};
use crate::triangles::{GROUND, Screen, Triangle};
use crate::vec3::{Vec3, vec3};

/// darkest and lightest color of the ground of each biome
fn colors(biome: Biome) -> [u32; 2] {
    match biome {
        Biome::Woods => [0x00121410, 0x002E322A],
        Biome::Fields => [0x00241808, 0x00583C1C],
        Biome::Marsh => [0x000C1418, 0x00243430],
        Biome::Wires => [0x001C0C10, 0x00502428],
        Biome::Ash => [0x00343034, 0x00787074],
        Biome::Frost => [0x00383F58, 0x00545C74],
        Biome::Bloom => [0x00100C18, 0x00302438],
    }
}
const ROAD: u32 = 0x0036343C;
const LINE_HALF_WIDTH: f32 = 0.08;
const LINE: u32 = 0x00B09A48;
/// length of a dash and of the gap after it, in meters
const DASH: f32 = 2.0;
/// width of the lines on both edges of the road, in meters
const EDGE_WIDTH: f32 = 0.12;
/// how wide they can get far away, in meters
const EDGE_MAX_WIDTH: f32 = 0.4;
const EDGE: u32 = 0x009A96A0;

/// size of the squares the ground is made of, in meters
const CELL: f32 = 4.0;
/// how many squares are drawn to each side of the eyes
const CELLS: i32 = 34;
/// how high the hills outside the road are, in meters
const HILLS: f32 = 9.0;
/// distance from the road where the hills start, and where they are complete, in meters
const FLAT: f32 = 9.0;
const FULL_HILLS: f32 = 70.0;
/// the ground is flat this far from the center of a place, in meters
const PLACE_FLAT: f32 = 32.0;

/// how high the hills of each biome are, the marsh is flat
fn hills_of(biome: Biome) -> f32 {
    match biome {
        Biome::Woods => 1.0,
        Biome::Fields => 0.45,
        Biome::Marsh => 0.05,
        Biome::Wires => 0.8,
        Biome::Ash => 1.5,
        Biome::Frost => 1.2,
        Biome::Bloom => 0.6,
    }
}

/// height of the ground at a corner of the squares
fn corner_height(column: i32, row: i32) -> f32 {
    let (x, z) = (column as f32 * CELL, row as f32 * CELL);
    let side = (x - road_center(z)).abs();
    let place = STRETCH * PLACE_EVERY as f32;
    let to_place = (z - (z / place).round() * place).abs().max(side * 0.7);

    let hills =
        smooth((side - FLAT) / (FULL_HILLS - FLAT)) * smooth((to_place - PLACE_FLAT) / PLACE_FLAT);
    let bumps = noise(x / 34.0, z / 34.0, 20) + noise(x / 13.0, z / 13.0, 21) * 0.35;
    // a shallow ditch lets the road stand out
    let hills = hills * blend(z).mix(hills_of);
    let along = (z - (z / place).round() * place).abs();
    // the places are built at the height of the road
    let ditch = smooth((side - 3.5) / 2.0) * smooth((along - 18.0) / 10.0) * 0.25;
    road_height(z) + bumps * HILLS * hills - ditch
}

/// height of the ground at any point, exactly the one of the triangle that is drawn there
pub fn ground_height(x: f32, z: f32) -> f32 {
    let (column, row) = ((x / CELL).floor(), (z / CELL).floor());
    let (tx, tz) = (x / CELL - column, z / CELL - row);
    let corner = |dx, dz| corner_height(column as i32 + dx, row as i32 + dz);
    let (origin, opposite) = (corner(0, 0), corner(1, 1));
    if tx > tz {
        let side = corner(1, 0);
        origin + (side - origin) * tx + (opposite - side) * tz
    } else {
        let side = corner(0, 1);
        origin + (side - origin) * tz + (opposite - side) * tx
    }
}

/// draw the ground around the eyes, only its shape
pub fn draw(screen: &mut Screen, view: &View) {
    let center_column = (view.eye.x / CELL).floor() as i32;
    let center_row = (view.eye.z / CELL).floor() as i32;
    let size = (CELLS * 2 + 1) as usize;

    let corners: Vec<Vec3> = (0..size * size)
        .map(|i| {
            let column = center_column - CELLS + (i % size) as i32;
            let row = center_row - CELLS + (i / size) as i32;
            let height = corner_height(column, row);
            vec3(column as f32 * CELL, height, row as f32 * CELL)
        })
        .collect();

    for row in 0..size - 1 {
        for column in 0..size - 1 {
            let i = row * size + column;
            let (a, b) = (corners[i], corners[i + 1]);
            let (c, d) = (corners[i + size + 1], corners[i + size]);
            // skip the squares behind the eyes
            let behind = |p: Vec3| (p - view.eye).dot(view.basis.forward) < 0.0;
            if behind(a) && behind(b) && behind(c) && behind(d) {
                continue;
            }
            for [p, q, s] in [[a, b, c], [a, c, d]] {
                let triangle = Triangle {
                    corners: [p, q, s],
                    normals: [(q - p).cross(s - p); 3],
                    color: GROUND,
                };
                screen.triangle(view, &triangle);
            }
        }
    }
}

/// how much water there is on the ground, from 0 to 1, the road has puddles
pub fn wetness(x: f32, z: f32) -> f32 {
    let side = (x - road_center(z)).abs();
    let blend = blend(z);
    if side < ROAD_HALF_WIDTH {
        let rain = blend.mix(|land| match land {
            Biome::Woods => 0.36,
            Biome::Marsh => 0.52,
            Biome::Wires => 0.3,
            _ => 0.0,
        });
        // long puddles, where the wheels have sunk the road
        let puddle = noise(x * 0.9, z * 0.16, 27) * 0.7 + noise(x * 2.3, z * 0.5, 28) * 0.3;
        return smooth((puddle - 1.0 + rain) * 9.0) * 0.75;
    }
    let marsh = blend.mix(|land| (land == Biome::Marsh) as i32 as f32);
    if marsh <= 0.0 {
        return 0.0;
    }
    let place = STRETCH * PLACE_EVERY as f32;
    let to_place = (z - (z / place).round() * place).abs();
    // and next to the fallen tree a car needs to go around
    let to_tree = (z - TREE_AT).abs();
    let dry = smooth((to_place.min(to_tree).max(side - 10.0) - 16.0) / 8.0);
    let depth = noise(x / 11.0, z / 11.0, 29) * 0.75 + noise(x / 3.5, z / 3.5, 35) * 0.25;
    let shore = smooth((side - 4.0) / 5.0);
    smooth((depth * shore * dry * marsh - 0.3) * 12.0)
}

/// the water here is too deep to walk, the puddles of the road don't count
pub fn is_deep(x: f32, z: f32) -> bool {
    (x - road_center(z)).abs() > ROAD_HALF_WIDTH && wetness(x, z) > 0.5
}

/// color of a point of the ground, pixel is how many meters a pixel takes there
pub fn color(point: Vec3, pixel: f32, strange: f32) -> Vec3 {
    let side = point.x - road_center(point.z);
    let across = side.abs();

    if across < ROAD_HALF_WIDTH {
        // at least one pixel wide, so the line doesn't break far away
        let edge = pixel.clamp(EDGE_WIDTH, EDGE_MAX_WIDTH);
        let dash = (point.z / DASH).floor() as i32;

        // the dashes forget where the middle is as the trip gets stranger
        let lost = (salted(dash, 22) - 0.5) * 2.2 * smooth((strange - 0.45) * 2.0);
        if dash.rem_euclid(2) == 0
            && (side - lost).abs() < LINE_HALF_WIDTH.max(pixel * 0.4).min(0.2)
        {
            return split(LINE);
        }
        if across > ROAD_HALF_WIDTH - edge {
            // the edges are worn out
            let worn = noise(point.z * 0.9, side.signum() * 5.0, 23);
            if worn > 0.18 + strange * 0.3 {
                return split(EDGE);
            }
        }
        // patches and old tire marks
        let wear = noise(point.x * 1.3, point.z * 0.35, 24) * 0.35;
        let tracks = smooth(1.0 - ((across - 0.8) / 0.35).abs()) * 0.18;
        return split(ROAD) * (1.05 - wear - tracks);
    }

    let grass = noise(point.x * 0.7, point.z * 0.7, 25) * 0.6
        + noise(point.x * 3.1, point.z * 3.1, 26) * 0.4;
    // the gravel next to the road is lighter
    let gravel = smooth(1.0 - (across - ROAD_HALF_WIDTH) / 1.4) * 0.5;
    let blend = blend(point.z);
    let dark = blend.color(|land| colors(land)[0]);
    let light = blend.color(|land| colors(land)[1]);
    // the rows where the wheat was planted
    let rows = blend.mix(|land| (land == Biome::Fields) as i32 as f32);
    let furrow = (side * 4.2).sin() * 0.3 * rows * (1.0 - pixel).max(0.0);
    dark.lerp(light, (grass + gravel + furrow).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_lies_on_the_ground() {
        for i in 0..4000 {
            let z = i as f32 * 1.7;
            for side in [-2.0, 0.0, 2.0] {
                let gap = ground_height(road_center(z) + side, z) - road_height(z);
                assert!(gap.abs() < 0.3, "{gap} at {z}");
            }
        }
    }

    #[test]
    fn the_ground_has_no_steps() {
        for i in 0..4000 {
            let (x, z) = (i as f32 * 0.031 - 60.0, i as f32 * 0.047);
            let gap = ground_height(x, z) - ground_height(x + 0.01, z + 0.01);
            assert!(gap.abs() < 0.05, "{gap}");
        }
    }
}
