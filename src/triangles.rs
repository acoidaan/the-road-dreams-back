use crate::camera::View;
use crate::sprite::Sprite;
use crate::vec3::{Basis, Vec3, vec3};

/// closer than this nothing is drawn, in meters
const NEAR: f32 = 0.08;

// the top byte of a color says what the pixel is made of, light.rs reads it.
// its low half is the kind, 0 is something that needs light to be seen
pub const KIND: u32 = 0x0F00_0000;
/// something that shines on its own
pub const GLOW: u32 = 0x0100_0000;
/// the ground, its color is decided later from the point of the world
pub const GROUND: u32 = 0x0200_0000;
/// nothing was drawn here
pub const SKY: u32 = 0x0300_0000;
/// shows what is behind the car
pub const MIRROR: u32 = 0x0400_0000;
/// dark glass, the sky can be seen on it
pub const GLASS: u32 = 0x0500_0000;
/// the noise of a television
pub const STATIC: u32 = 0x0700_0000;
/// painted metal, it shines a bit where a lamp hits it
pub const PAINT: u32 = 0x0600_0000;

#[derive(Clone, Copy)]
pub struct Triangle {
    pub corners: [Vec3; 3],
    /// where the surface looks at each corner, if they are different it looks round
    pub normals: [Vec3; 3],
    pub color: u32,
}

/// how much higher something looks because of the bend of the world, in meters
pub fn bend(gap: Vec3, amount: f32) -> f32 {
    (gap.x * gap.x + gap.z * gap.z) * amount
}

/// what the eyes see before any light: a color and a distance for each pixel
pub struct Screen {
    pub width: usize,
    pub height: usize,
    /// pixels that one meter takes when it is one meter away
    pub focal: f32,
    pub color: Vec<u32>,
    /// 1 / meters ahead, so 0 is infinitely far
    pub closeness: Vec<f32>,
    /// where the surface of each pixel looks, its length can be anything
    pub normal: Vec<Vec3>,
}

impl Screen {
    pub fn new(width: usize, height: usize, focal: f32) -> Screen {
        Screen {
            width,
            height,
            focal,
            color: vec![SKY; width * height],
            closeness: vec![0.0; width * height],
            normal: vec![Vec3::default(); width * height],
        }
    }

    pub fn clear(&mut self) {
        self.color.fill(SKY);
        self.closeness.fill(0.0);
    }

    /// what moves on the world when moving to the next column, the next row, and the first pixel
    ///
    /// the eye plus this ray, times the meters ahead, is the point seen through a pixel
    pub fn rays(&self, view: &View) -> (Vec3, Vec3, Vec3) {
        let column = view.basis.right * (1.0 / self.focal);
        let row = view.basis.up * (-1.0 / self.focal);
        let first = view.basis.forward
            + column * (0.5 - self.width as f32 / 2.0)
            + row * (0.5 - self.height as f32 / 2.0);
        (column, row, first)
    }

    /// false if nothing this close to a point can be on the screen
    pub fn sees(&self, view: &View, point: Vec3, radius: f32) -> bool {
        let mut gap = point - view.eye;
        gap.y += bend(gap, view.bend);
        let seen = view.basis.undo(gap);
        // the bend moves each part of it a different distance
        let radius = radius * 1.3;
        let wide = self.width as f32 / 2.0 / self.focal;
        seen.z > -radius && seen.x.abs() - seen.z * wide < radius * wide.hypot(1.0)
    }

    /// add what another screen of the same size has seen
    pub fn join(&mut self, other: &Screen) {
        for (i, &closeness) in other.closeness.iter().enumerate() {
            if closeness > self.closeness[i] {
                self.closeness[i] = closeness;
                self.color[i] = other.color[i];
                self.normal[i] = other.normal[i];
            }
        }
    }

    /// draw a triangle given in world coordinates
    pub fn triangle(&mut self, view: &View, triangle: &Triangle) {
        self.turned(view, triangle, |normal| normal);
    }

    /// the same, but turn says where its normals look, only the ones that are seen need it
    fn turned(&mut self, view: &View, triangle: &Triangle, turn: impl Fn(Vec3) -> Vec3) {
        let seen = triangle.corners.map(|corner| {
            let mut gap = corner - view.eye;
            gap.y += bend(gap, view.bend);
            view.basis.undo(gap)
        });
        // most of them are behind the eyes or to one side, forget those soon
        let wide = self.width as f32 / 2.0 / self.focal;
        if seen.iter().all(|p| p.z < NEAR)
            || seen.iter().all(|p| p.x > p.z * wide)
            || seen.iter().all(|p| -p.x > p.z * wide)
        {
            return;
        }
        let normals = triangle.normals.map(turn);

        // cut off the part that is behind the eyes, a triangle can become a quad
        let mut cut = [(Vec3::default(), Vec3::default()); 4];
        let mut count = 0;
        for i in 0..3 {
            let j = (i + 1) % 3;
            let (a, b) = (seen[i], seen[j]);
            if a.z >= NEAR {
                cut[count] = (a, normals[i]);
                count += 1;
            }
            if (a.z >= NEAR) != (b.z >= NEAR) {
                let t = (NEAR - a.z) / (b.z - a.z);
                let normal = normals[i].lerp(normals[j], t);
                cut[count] = (a.lerp(b, t), normal);
                count += 1;
            }
        }

        for i in 2..count {
            let corners = [cut[0], cut[i - 1], cut[i]];
            let points = corners.map(|(p, _)| {
                vec3(
                    self.width as f32 / 2.0 + p.x / p.z * self.focal,
                    self.height as f32 / 2.0 - p.y / p.z * self.focal,
                    1.0 / p.z,
                )
            });
            self.fill(points, corners.map(|(_, normal)| normal), triangle.color);
        }
    }

    /// fill a triangle in screen coordinates, z is the closeness
    fn fill(&mut self, [a, b, c]: [Vec3; 3], normals: [Vec3; 3], color: u32) {
        // twice the area, the sign says which way the corners go around
        let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area.abs() < 1e-6 {
            return;
        }

        let low = |a: f32, b: f32, c: f32| a.min(b).min(c).floor().max(0.0) as usize;
        let high = |a: f32, b: f32, c: f32, limit: usize| {
            (a.max(b).max(c).ceil().max(0.0) as usize).min(limit)
        };
        let (left, right) = (low(a.x, b.x, c.x), high(a.x, b.x, c.x, self.width));
        let (top, bottom) = (low(a.y, b.y, c.y), high(a.y, b.y, c.y, self.height));
        if left >= right || top >= bottom {
            return;
        }

        // how much each corner weighs on a pixel, it changes by a fixed step per column and row
        let step = |p: Vec3, q: Vec3| ((p.y - q.y) / area, (q.x - p.x) / area);
        let (ax, ay) = step(b, c);
        let (bx, by) = step(c, a);
        let start =
            |p: Vec3, x: f32, y: f32| (left as f32 + 0.5 - p.x) * x + (top as f32 + 0.5 - p.y) * y;
        let (mut row_a, mut row_b) = (start(c, ax, ay), start(c, bx, by));

        for y in top..bottom {
            let (mut wa, mut wb) = (row_a, row_b);
            let line = y * self.width;
            for i in line + left..line + right {
                let wc = 1.0 - wa - wb;
                if wa >= 0.0 && wb >= 0.0 && wc >= 0.0 {
                    let closeness = wa * a.z + wb * b.z + wc * c.z;
                    if closeness > self.closeness[i] {
                        self.closeness[i] = closeness;
                        self.color[i] = color;
                        self.normal[i] = normals[0] * wa + normals[1] * wb + normals[2] * wc;
                    }
                }
                wa += ax;
                wb += bx;
            }
            row_a += ay;
            row_b += by;
        }
    }

    /// draw a flat drawing: right and up say where a meter of it goes, forward is where it looks
    pub fn sprite(&mut self, view: &View, sprite: &Sprite, at: Vec3, basis: &Basis) {
        let mut gap = at - view.eye;
        gap.y += bend(gap, view.bend);
        let normal = basis.right.cross(basis.up);
        let [left, right, bottom, top] = sprite.edges();

        // the part of the screen that it covers
        let mut area = [f32::INFINITY, -f32::INFINITY, f32::INFINITY, -f32::INFINITY];
        let mut cut = 0;
        for (x, y) in [(left, bottom), (right, bottom), (left, top), (right, top)] {
            let seen = view.basis.undo(gap + basis.right * x + basis.up * y);
            if seen.z < NEAR {
                cut += 1;
                continue;
            }
            let column = self.width as f32 / 2.0 + seen.x / seen.z * self.focal;
            let row = self.height as f32 / 2.0 - seen.y / seen.z * self.focal;
            area[0] = area[0].min(column);
            area[1] = area[1].max(column);
            area[2] = area[2].min(row);
            area[3] = area[3].max(row);
        }
        if cut == 4 {
            return;
        }
        if cut > 0 {
            // a corner is behind the eyes, it could be anywhere
            area = [0.0, self.width as f32, 0.0, self.height as f32];
        }
        let pixel = |value: f32, limit: usize| value.clamp(0.0, limit as f32) as usize;
        let columns = pixel(area[0], self.width)..pixel(area[1] + 1.0, self.width);
        let rows = pixel(area[2], self.height)..pixel(area[3] + 1.0, self.height);

        let (column, row, first) = self.rays(view);
        let (wide, high) = (basis.right.dot(basis.right), basis.up.dot(basis.up));
        let depth = gap.dot(normal);
        for y in rows {
            for x in columns.clone() {
                let ray = first + column * x as f32 + row * y as f32;
                // where the ray goes through the paper
                let ahead = depth / ray.dot(normal);
                let i = y * self.width + x;
                // written like this, a number that is not a number is also out
                if !(ahead > NEAR && 1.0 / ahead > self.closeness[i]) {
                    continue;
                }
                let point = ray * ahead - gap;
                let color = sprite.at(point.dot(basis.right) / wide, point.dot(basis.up) / high);
                if color != 0 {
                    self.closeness[i] = 1.0 / ahead;
                    self.color[i] = color;
                    self.normal[i] = basis.forward;
                }
            }
        }
    }

    /// draw a model standing at a point, turned like basis
    pub fn model(&mut self, view: &View, model: &[Triangle], at: Vec3, basis: &Basis) {
        for triangle in model {
            let moved = Triangle {
                corners: triangle.corners.map(|corner| at + basis.apply(corner)),
                ..*triangle
            };
            self.turned(view, &moved, |normal| basis.apply(normal));
        }
    }

    /// the same for something closed: the sides that look away are behind the others
    pub fn closed_model(&mut self, view: &View, model: &[Triangle], at: Vec3, basis: &Basis) {
        // where the eye is for the model, that is cheaper than moving all of it
        let size = basis.up.dot(basis.up);
        let eye = basis.undo(view.eye - at) * (1.0 / size);
        for triangle in model {
            let mut corners = triangle.normals.iter().zip(&triangle.corners);
            if corners.any(|(normal, &corner)| normal.dot(eye - corner) > 0.0) {
                self.model(view, std::slice::from_ref(triangle), at, basis);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::{Canvas, oval};

    fn front_view() -> View {
        View {
            eye: Vec3::default(),
            basis: Basis::new(0.0, 0.0),
            bend: 0.0,
        }
    }

    /// a big square straight ahead
    fn wall(screen: &mut Screen, distance: f32, color: u32) {
        let corner = |x: f32, y: f32| vec3(x * 50.0, y * 50.0, distance);
        let view = front_view();
        let (a, b) = (corner(-1.0, -1.0), corner(1.0, 1.0));
        for other in [corner(1.0, -1.0), corner(-1.0, 1.0)] {
            let triangle = Triangle {
                corners: [a, b, other],
                normals: [vec3(0.0, 0.0, -1.0); 3],
                color,
            };
            screen.triangle(&view, &triangle);
        }
    }

    #[test]
    fn a_drawing_is_flat_and_can_be_seen_through() {
        let mut canvas = Canvas::new([-1.0, 1.0, 0.0, 2.0], 20.0);
        canvas.paint(oval(0.5, 1.0, 0.3, 0.3), 0.1, 0x00FF_FFFF, |_, _| 0.0);
        let sprite = canvas.finish();
        let mut screen = Screen::new(64, 64, 32.0);
        let view = View {
            eye: vec3(0.0, 1.0, 0.0),
            basis: Basis::new(0.0, 0.0),
            bend: 0.0,
        };
        let still = Basis::new(0.0, 0.0);
        screen.sprite(&view, &sprite, vec3(0.0, 0.0, 2.0), &still);
        // half a meter to the right, two meters ahead
        let i = 32 * 64 + 32 + 8;
        assert!(screen.color[i] != SKY && (screen.closeness[i] - 0.5).abs() < 1e-3);
        assert_eq!(screen.color[32 * 64 + 32 - 8], SKY);
        // behind the eyes there is nothing
        screen.clear();
        screen.sprite(&view, &sprite, vec3(0.0, 0.0, -2.0), &still);
        assert!(screen.color.iter().all(|&color| color == SKY));
    }

    #[test]
    fn near_things_cover_far_things_in_any_order() {
        for order in [[2.0, 5.0], [5.0, 2.0]] {
            let mut screen = Screen::new(16, 9, 8.0);
            for distance in order {
                wall(&mut screen, distance, distance as u32);
            }
            assert!(screen.color.iter().all(|&color| color == 2));
            assert!(screen.closeness.iter().all(|c| (c - 0.5).abs() < 1e-4));
        }
    }

    #[test]
    fn rays_go_back_to_the_point_that_was_drawn() {
        let mut screen = Screen::new(32, 18, 14.0);
        let view = View {
            eye: vec3(1.0, 2.0, 3.0),
            basis: Basis::new(0.4, -0.5),
            bend: 0.0,
        };
        // the floor, it goes behind the eyes so it has to be cut
        let corners = [
            vec3(-90.0, 0.0, -90.0),
            vec3(90.0, 0.0, -90.0),
            vec3(0.0, 0.0, 200.0),
        ];
        let floor = Triangle {
            corners,
            normals: [vec3(0.0, 1.0, 0.0); 3],
            color: 1,
        };
        screen.triangle(&view, &floor);
        let (column, row, first) = screen.rays(&view);
        let mut seen = 0;
        for y in 0..18 {
            for x in 0..32 {
                let closeness = screen.closeness[y * 32 + x];
                if closeness > 0.0 {
                    let ray = first + column * x as f32 + row * y as f32;
                    let point = view.eye + ray * (1.0 / closeness);
                    assert!(point.y.abs() < 0.01, "{point:?}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 200);
    }
}
