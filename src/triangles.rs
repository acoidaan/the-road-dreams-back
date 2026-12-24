use crate::camera::View;
use crate::shapes::{GROUP, Model};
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

    /// where the sides and the top of the screen are, one meter ahead
    fn edges(&self) -> (f32, f32) {
        let half = 0.5 / self.focal;
        (self.width as f32 * half, self.height as f32 * half)
    }

    /// false if nothing this close to a point can be on the screen
    pub fn sees(&self, view: &View, point: Vec3, radius: f32) -> bool {
        let mut gap = point - view.eye;
        gap.y += bend(gap, view.bend);
        let seen = view.basis.undo(gap);
        // the bend moves each part of it a different distance
        let radius = if view.bend == 0.0 {
            radius
        } else {
            radius * 1.3
        };
        let (wide, high) = self.edges();
        seen.z > NEAR - radius
            && seen.x.abs() - seen.z * wide < radius * (wide * wide + 1.0).sqrt()
            && seen.y.abs() - seen.z * high < radius * (high * high + 1.0).sqrt()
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

    /// draw some triangles given in world coordinates
    pub fn triangles(&mut self, view: &View, all: impl IntoIterator<Item = Triangle>) {
        let still = Basis::new(0.0, 0.0);
        let stand = Stand::new(view, Vec3::default(), &still);
        for triangle in all {
            self.turned(&stand, &triangle);
        }
    }

    fn turned(&mut self, stand: &Stand, triangle: &Triangle) {
        let seen = triangle.corners.map(|corner| stand.see(corner));
        // most of them are behind the eyes or to one side, forget those soon
        let (wide, high) = self.edges();
        let [a, b, c] = seen;
        let all =
            |out: fn(Vec3, f32) -> bool, edge: f32| out(a, edge) && out(b, edge) && out(c, edge);
        if all(|p, near| p.z < near, NEAR)
            || all(|p, wide| p.x > p.z * wide, wide)
            || all(|p, wide| -p.x > p.z * wide, wide)
            || all(|p, high| p.y > p.z * high, high)
            || all(|p, high| -p.y > p.z * high, high)
        {
            return;
        }
        let (middle_x, middle_y) = (self.width as f32 / 2.0, self.height as f32 / 2.0);
        let focal = self.focal;
        let project = |p: Vec3| {
            let closeness = 1.0 / p.z;
            vec3(
                middle_x + p.x * closeness * focal,
                middle_y - p.y * closeness * focal,
                closeness,
            )
        };
        let color = triangle.color;
        if a.z >= NEAR && b.z >= NEAR && c.z >= NEAR {
            let turn = || triangle.normals.map(|normal| stand.basis.apply(normal));
            self.fill(seen.map(project), turn, color);
            return;
        }

        // cut off the part that is behind the eyes, a triangle can become a quad
        let normals = triangle.normals.map(|normal| stand.basis.apply(normal));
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
            let points = corners.map(|(p, _)| project(p));
            self.fill(points, || corners.map(|(_, normal)| normal), color);
        }
    }

    /// fill a triangle in screen coordinates, z is the closeness. The normals are only asked for
    /// when some pixel needs them, most triangles are smaller than one
    fn fill(&mut self, [a, b, c]: [Vec3; 3], normals: impl Fn() -> [Vec3; 3], color: u32) {
        // the first and the last pixel whose middle is between the corners
        let pixels = |a: f32, b: f32, c: f32, limit: usize| {
            let (low, high) = (a.min(b).min(c) - 0.5, a.max(b).max(c) - 0.5);
            if high < 0.0 {
                return 0..0;
            }
            let first = low.max(0.0) as usize;
            let first = first + ((first as f32) < low) as usize;
            first..(high as usize).saturating_add(1).min(limit)
        };
        let columns = pixels(a.x, b.x, c.x, self.width);
        let rows = pixels(a.y, b.y, c.y, self.height);
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        // twice the area, the sign says which way the corners go around
        let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area.abs() < 1e-6 {
            return;
        }

        // how much each corner weighs on a pixel, it changes by a fixed step per column and row
        let step = |p: Vec3, q: Vec3| ((p.y - q.y) / area, (q.x - p.x) / area);
        let (ax, ay) = step(b, c);
        let (bx, by) = step(c, a);
        let (left, top) = (columns.start as f32 + 0.5, rows.start as f32 + 0.5);
        let start = |p: Vec3, x: f32, y: f32| (left - p.x) * x + (top - p.y) * y;
        let (first_a, first_b) = (start(c, ax, ay), start(c, bx, by));
        let mut turned = None;

        for (down, y) in rows.enumerate() {
            let row_a = first_a + ay * down as f32;
            let row_b = first_b + by * down as f32;
            // the part of the row that is inside, with one more pixel to each side to be sure
            let (mut from, mut to) = (0.0, columns.len() as f32);
            if to > 8.0 {
                for (weight, step) in [(row_a, ax), (row_b, bx), (1.0 - row_a - row_b, -ax - bx)] {
                    let edge = -weight / step;
                    if step > 0.0 {
                        from = edge.max(from);
                    } else if step < 0.0 {
                        to = edge.min(to);
                    }
                }
                (from, to) = ((from - 1.0).max(0.0), (to + 2.0).min(columns.len() as f32));
            }
            let line = y * self.width + columns.start;
            for column in from as usize..to.max(0.0) as usize {
                let (wa, wb) = (row_a + ax * column as f32, row_b + bx * column as f32);
                let wc = 1.0 - wa - wb;
                if wa >= 0.0 && wb >= 0.0 && wc >= 0.0 {
                    let i = line + column;
                    let closeness = wa * a.z + wb * b.z + wc * c.z;
                    if closeness > self.closeness[i] {
                        let [na, nb, nc] = *turned.get_or_insert_with(&normals);
                        self.closeness[i] = closeness;
                        self.color[i] = color;
                        self.normal[i] = na * wa + nb * wb + nc * wc;
                    }
                }
            }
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
        // how much of each direction of the paper a ray has, it changes by a fixed step
        let part = |way: Vec3| (first.dot(way), column.dot(way), row.dot(way));
        let (across, up, through) = (part(basis.right), part(basis.up), part(normal));
        let at =
            |(first, column, row): (f32, f32, f32), x: f32, y: f32| first + column * x + row * y;
        let (gap_x, gap_y) = (gap.dot(basis.right), gap.dot(basis.up));
        for y in rows {
            for x in columns.clone() {
                let (fx, fy) = (x as f32, y as f32);
                // where the ray goes through the paper
                let ahead = depth / at(through, fx, fy);
                let i = y * self.width + x;
                // written like this, a number that is not a number is also out
                if !(ahead > NEAR && 1.0 / ahead > self.closeness[i]) {
                    continue;
                }
                let color = sprite.at(
                    (at(across, fx, fy) * ahead - gap_x) / wide,
                    (at(up, fx, fy) * ahead - gap_y) / high,
                );
                if color != 0 {
                    self.closeness[i] = 1.0 / ahead;
                    self.color[i] = color;
                    self.normal[i] = basis.forward;
                }
            }
        }
    }

    /// draw a model standing at a point, turned like basis
    pub fn model(&mut self, view: &View, model: &Model, at: Vec3, basis: &Basis) {
        self.groups(view, model, at, basis, |_| true);
    }

    /// the same for something closed: the sides that look away are behind the others
    pub fn closed_model(&mut self, view: &View, model: &Model, at: Vec3, basis: &Basis) {
        // where the eye is for the model, that is cheaper than moving all of it
        let size = basis.up.dot(basis.up);
        let eye = basis.undo(view.eye - at) * (1.0 / size);
        self.groups(view, model, at, basis, |triangle| {
            let mut corners = triangle.normals.iter().zip(&triangle.corners);
            corners.any(|(normal, &corner)| normal.dot(eye - corner) > 0.0)
        });
    }

    fn groups(
        &mut self,
        view: &View,
        model: &Model,
        at: Vec3,
        basis: &Basis,
        shown: impl Fn(&Triangle) -> bool,
    ) {
        let long = |way: Vec3| way.dot(way);
        let size = long(basis.right)
            .max(long(basis.up))
            .max(long(basis.forward));
        // the wind bends the plants a bit, then they are longer than each side on its own
        let size = size.sqrt() * 1.15;
        let stand = Stand::new(view, at, basis);
        let groups = model.triangles.chunks(GROUP).zip(model.groups());
        for (triangles, &(middle, radius)) in groups {
            if !self.sees(view, at + basis.apply(middle), radius * size) {
                continue;
            }
            for triangle in triangles.iter().filter(|triangle| shown(triangle)) {
                self.turned(&stand, triangle);
            }
        }
    }
}

/// something standing in front of the eyes, ready to move its corners
struct Stand {
    /// where its origin is from the eyes, in the directions of the world and of the eyes
    gap: Vec3,
    at: Vec3,
    /// how it is turned in the world, and for the eyes
    basis: Basis,
    seen: Basis,
    /// what one meter up is for the eyes
    up: Vec3,
    bend: f32,
}

impl Stand {
    fn new(view: &View, at: Vec3, basis: &Basis) -> Stand {
        let (gap, eyes) = (at - view.eye, &view.basis);
        Stand {
            gap,
            at: eyes.undo(gap),
            basis: *basis,
            seen: Basis {
                right: eyes.undo(basis.right),
                up: eyes.undo(basis.up),
                forward: eyes.undo(basis.forward),
            },
            up: eyes.undo(vec3(0.0, 1.0, 0.0)),
            bend: view.bend,
        }
    }

    /// where the eyes see one of its corners
    fn see(&self, corner: Vec3) -> Vec3 {
        let seen = self.at + self.seen.apply(corner);
        if self.bend == 0.0 {
            return seen;
        }
        seen + self.up * bend(self.gap + self.basis.apply(corner), self.bend)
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
            screen.triangles(&view, [triangle]);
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
        screen.triangles(&view, [floor]);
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
