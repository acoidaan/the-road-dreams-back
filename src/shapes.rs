use crate::snacks::Picture;
use crate::text::squares;
use crate::triangles::Triangle;
use crate::vec3::{Basis, UP, Vec3, vec3};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// a pile of triangles around its own origin, y is up and z is its front
#[derive(Clone, Default)]
pub struct Model {
    pub triangles: Vec<Triangle>,
    /// flat drawings that go with it
    pub pictures: Vec<Picture>,
    groups: Groups,
}

/// how many triangles are left out at once when they can't be seen
pub const GROUP: usize = 24;

/// a ball around every few triangles, a middle and a radius. It is worked out the first time that
/// a model is drawn, and a copy starts without it because it is going to change
#[derive(Default)]
struct Groups(OnceLock<Vec<(Vec3, f32)>>);

impl Clone for Groups {
    fn clone(&self) -> Groups {
        Groups::default()
    }
}

/// a slice of something round, seen from the front
#[derive(Clone, Copy)]
pub struct Slice {
    /// middle of the slice
    pub at: Vec3,
    /// half of its width and half of its height
    pub half: (f32, f32),
}

/// a point of a surface and where it looks
pub type Point = (Vec3, Vec3);

impl Model {
    /// the balls around its triangles, each one has GROUP of them
    pub fn groups(&self) -> &[(Vec3, f32)] {
        let ball = |group: &[Triangle]| {
            let corners = || group.iter().flat_map(|triangle| triangle.corners);
            let count = 1.0 / (group.len() * 3) as f32;
            let middle = corners().fold(Vec3::default(), |sum, corner| sum + corner * count);
            let far = corners().map(|corner| (corner - middle).length());
            (middle, far.fold(0.0, f32::max))
        };
        let all = || self.triangles.chunks(GROUP).map(ball).collect();
        self.groups.0.get_or_init(all)
    }

    /// how far it gets from its origin
    pub fn reach(&self) -> f32 {
        let all = self.triangles.iter().flat_map(|triangle| triangle.corners);
        all.map(|corner| corner.length()).fold(0.0, f32::max)
    }

    /// say that it is different after it has been drawn
    pub fn changed(&mut self) {
        self.groups = Groups::default();
    }

    /// a flat triangle
    pub fn triangle(&mut self, corners: [Vec3; 3], color: u32) {
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalized();
        self.triangles.push(Triangle {
            corners,
            normals: [normal; 3],
            color,
        });
    }

    /// four corners, given in order around the edge
    pub fn quad(&mut self, [a, b, c, d]: [Vec3; 4], color: u32) {
        self.triangle([a, b, c], color);
        self.triangle([a, c, d], color);
    }

    /// the same with a direction on each corner, to make round things
    pub fn round_quad(&mut self, [a, b, c, d]: [Point; 4], color: u32) {
        for [p, q, r] in [[a, b, c], [a, c, d]] {
            // the tips of round things have empty triangles
            if (p.0 - q.0).length() < 1e-5
                || (q.0 - r.0).length() < 1e-5
                || (r.0 - p.0).length() < 1e-5
            {
                continue;
            }
            self.triangles.push(Triangle {
                corners: [p.0, q.0, r.0],
                normals: [p.1, q.1, r.1],
                color,
            });
        }
    }

    /// join rings of points one after another
    fn skin(&mut self, rings: &[Vec<Point>], color: u32) {
        for pair in rings.windows(2) {
            let count = pair[0].len();
            for i in 0..count {
                let j = (i + 1) % count;
                self.round_quad([pair[0][i], pair[0][j], pair[1][j], pair[1][i]], color);
            }
        }
    }

    /// a box, at is the middle of its bottom face
    pub fn block(&mut self, at: Vec3, size: Vec3, color: u32) {
        self.wedge(at, size, 1.0, color);
    }

    /// a box whose top is smaller or bigger than its bottom
    pub fn wedge(&mut self, at: Vec3, size: Vec3, top: f32, color: u32) {
        // the corners go around, seen from above
        let ring = |y: f32, k: f32| {
            [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                .map(|(x, z)| at + vec3(x * size.x * k, y, z * size.z * k))
        };
        let (low, high) = (ring(0.0, 1.0), ring(size.y, top));
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad([low[i], low[j], high[j], high[i]], color);
        }
        self.quad(low, color);
        self.quad(high, color);
    }

    /// a box with its edges worn down, cut is how much is missing in meters
    pub fn soft_block(&mut self, at: Vec3, size: Vec3, cut: f32, color: u32) {
        let cut = cut.min(size.x.min(size.y).min(size.z) * 0.45);
        // eight corners around instead of four
        let ring = |y: f32, inside: f32| {
            let (w, d) = (size.x / 2.0 - inside, size.z / 2.0 - inside);
            let c = cut;
            [
                (-w + c, -d),
                (w - c, -d),
                (w, -d + c),
                (w, d - c),
                (w - c, d),
                (-w + c, d),
                (-w, d - c),
                (-w, -d + c),
            ]
            .map(|(x, z)| at + vec3(x, y, z))
        };
        let rings = [
            ring(0.0, cut),
            ring(cut, 0.0),
            ring(size.y - cut, 0.0),
            ring(size.y, cut),
        ];
        for pair in rings.windows(2) {
            for i in 0..8 {
                let j = (i + 1) % 8;
                self.quad([pair[0][i], pair[0][j], pair[1][j], pair[1][i]], color);
            }
        }
        for ring in [rings[0], rings[3]] {
            for i in 1..7 {
                self.triangle([ring[0], ring[i], ring[i + 1]], color);
            }
        }
    }

    /// a stick from one point to another, with a thickness on each end
    pub fn stick(&mut self, from: Vec3, to: Vec3, thick: (f32, f32), sides: usize, color: u32) {
        self.pipe(&[(from, thick.0), (to, thick.1)], sides, color);
    }

    /// a round thing that follows a path, each point has its own thickness
    pub fn pipe(&mut self, path: &[(Vec3, f32)], sides: usize, color: u32) {
        let last = path.len() - 1;
        let first_way = (path[1].0 - path[0].0).normalized();
        // any direction works to start, as long as it is not the one of the path
        let mut across = if first_way.y.abs() > 0.9 {
            vec3(1.0, 0.0, 0.0)
        } else {
            UP
        };
        let rings: Vec<Vec<Point>> = path
            .iter()
            .enumerate()
            .map(|(i, &(at, radius))| {
                let way = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalized();
                let a = way.cross(across).normalized();
                let b = way.cross(a);
                // keep the same side up along the path, or it would twist
                across = -b;
                (0..sides)
                    .map(|side| {
                        let angle = side as f32 / sides as f32 * TAU;
                        let out = a * angle.cos() + b * angle.sin();
                        (at + out * radius, out)
                    })
                    .collect()
            })
            .collect();
        self.skin(&rings, color);
    }

    /// an egg, size is half of each side
    pub fn ball(&mut self, at: Vec3, size: Vec3, detail: usize, color: u32) {
        let rings: Vec<Vec<Point>> = (0..=detail)
            .map(|i| {
                let up = i as f32 / detail as f32 * PI;
                (0..detail * 2)
                    .map(|j| {
                        let around = j as f32 / (detail * 2) as f32 * TAU;
                        let out = vec3(up.sin() * around.cos(), -up.cos(), up.sin() * around.sin());
                        let normal = vec3(out.x / size.x, out.y / size.y, out.z / size.z);
                        (at + out.times(size), normal.normalized())
                    })
                    .collect()
            })
            .collect();
        self.skin(&rings, color);
    }

    /// something made on a potter's wheel: radius and height of each step
    pub fn turned(&mut self, at: Vec3, profile: &[(f32, f32)], sides: usize, color: u32) {
        let last = profile.len() - 1;
        let rings: Vec<Vec<Point>> = profile
            .iter()
            .enumerate()
            .map(|(i, &(radius, height))| {
                let (a, b) = (profile[i.saturating_sub(1)], profile[(i + 1).min(last)]);
                // perpendicular to the outline
                let (out, up) = (b.1 - a.1, a.0 - b.0);
                (0..sides)
                    .map(|side| {
                        let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
                        let normal = vec3(cos * out, up, sin * out).normalized();
                        (at + vec3(cos * radius, height, sin * radius), normal)
                    })
                    .collect()
            })
            .collect();
        self.skin(&rings, color);
    }

    /// join slices from back to front, square goes from 0 (oval) to 1 (almost a box)
    ///
    /// up is the direction where the height of the slices goes, right is always +x
    pub fn body(&mut self, slices: &[Slice], up: Vec3, square: f32, sides: usize, color: u32) {
        let last = slices.len() - 1;
        let power = 1.0 - square * 0.8;
        let bulge = |value: f32| value.signum() * value.abs().powf(power);
        let rings: Vec<Vec<Point>> = slices
            .iter()
            .enumerate()
            .map(|(i, slice)| {
                let (a, b) = (slices[i.saturating_sub(1)], slices[(i + 1).min(last)]);
                let way = (b.at - a.at).normalized();
                let grows = (b.half.0 + b.half.1 - a.half.0 - a.half.1)
                    / (b.at - a.at).length().max(1e-3)
                    / 2.0;
                (0..sides)
                    .map(|side| {
                        let (sin, cos) = ((side as f32 + 0.5) / sides as f32 * TAU).sin_cos();
                        let out = vec3(1.0, 0.0, 0.0) * (bulge(cos) * slice.half.0)
                            + up * (bulge(sin) * slice.half.1);
                        // a normal of the oval, between its shape and the one of a box
                        let flat = |v: f32| v.signum() * v.abs().powf(1.0 + square * 2.0);
                        let normal = vec3(1.0, 0.0, 0.0) * (flat(cos) / slice.half.0.max(1e-3))
                            + up * (flat(sin) / slice.half.1.max(1e-3));
                        let normal = normal.normalized() - way * grows;
                        (slice.at + out, normal.normalized())
                    })
                    .collect()
            })
            .collect();
        self.skin(&rings, color);
        // close both ends
        for (ring, slice, way) in [(0, slices[0], -1.0), (last, slices[last], 1.0)] {
            let normal = (slices[last].at - slices[0].at).normalized() * way;
            let points = &rings[ring];
            for i in 0..sides {
                self.triangles.push(Triangle {
                    corners: [slice.at, points[i].0, points[(i + 1) % sides].0],
                    normals: [normal; 3],
                    color,
                });
            }
        }
    }

    /// letters made of little squares, right and up say where they grow
    pub fn letters(&mut self, text: &str, at: Vec3, right: Vec3, up: Vec3, dot: f32, color: u32) {
        for (i, letter) in text.chars().enumerate() {
            for (column, row) in squares(letter) {
                let corner = at
                    + right * ((i as i32 * 6 + column) as f32 * dot)
                    + up * ((6 - row) as f32 * dot);
                let (r, u) = (right * dot, up * dot);
                self.quad([corner, corner + r, corner + r + u, corner + u], color);
            }
        }
    }

    /// cut it in two: what is in front of every plane, and the rest. A plane is where it looks
    /// and how far it is from the origin
    pub fn split(&self, planes: &[(Vec3, f32)]) -> (Model, Model) {
        let (mut kept, mut rest) = (Model::default(), Model::default());
        for triangle in &self.triangles {
            let mut piece: Vec<Point> = (0..3)
                .map(|i| (triangle.corners[i], triangle.normals[i]))
                .collect();
            for &(way, far) in planes {
                let (mut front, mut back) = (Vec::new(), Vec::new());
                for (i, &a) in piece.iter().enumerate() {
                    let b = piece[(i + 1) % piece.len()];
                    let (da, db) = (way.dot(a.0) - far, way.dot(b.0) - far);
                    if da >= 0.0 {
                        front.push(a);
                    } else {
                        back.push(a);
                    }
                    if (da >= 0.0) != (db >= 0.0) {
                        let t = da / (da - db);
                        let middle = (a.0.lerp(b.0, t), a.1.lerp(b.1, t));
                        front.push(middle);
                        back.push(middle);
                    }
                }
                rest.fan(&back, triangle.color);
                piece = front;
            }
            kept.fan(&piece, triangle.color);
        }
        (kept, rest)
    }

    fn fan(&mut self, points: &[Point], color: u32) {
        for i in 2..points.len() {
            let corners = [points[0], points[i - 1], points[i]];
            self.triangles.push(Triangle {
                corners: corners.map(|point| point.0),
                normals: corners.map(|point| point.1),
                color,
            });
        }
    }

    /// copy another model inside this one
    pub fn add(&mut self, model: &Model, at: Vec3, basis: &Basis) {
        self.triangles
            .extend(model.triangles.iter().map(|t| Triangle {
                corners: t.corners.map(|corner| at + basis.apply(corner)),
                normals: t.normals.map(|normal| basis.apply(normal)),
                color: t.color,
            }));
        let pictures = model.pictures.iter().map(|p| p.moved(at, basis));
        self.pictures.extend(pictures);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitting_a_model_loses_nothing() {
        let area = |model: &Model| -> f32 {
            let sizes = model.triangles.iter().map(|t| {
                let [a, b, c] = t.corners;
                (b - a).cross(c - a).length() / 2.0
            });
            sizes.sum()
        };
        let mut ball = Model::default();
        ball.ball(Vec3::default(), vec3(1.0, 1.0, 1.0), 10, 0);
        let (front, rest) = ball.split(&[(vec3(0.0, 1.0, 0.0), 0.2), (vec3(1.0, 0.0, 0.0), 0.1)]);
        assert!((area(&front) + area(&rest) - area(&ball)).abs() < 0.01);
        let inside = |p: &Vec3| p.y > 0.199 && p.x > 0.099;
        assert!(front.triangles.iter().flat_map(|t| &t.corners).all(inside));
    }
}
