use crate::color::{join, split};
use crate::random::noise;
use crate::triangles::GLOW;
use crate::vec3::{Vec3, vec3};

/// where the light of the drawings comes from, up and to the left
const LIGHT: Vec3 = vec3(-0.52, 0.62, 0.59);
/// color of the shadows, they are not only darker, they are colder
const SHADOW: u32 = 0x00100C1C;
/// how many tones a painted shape has
const TONES: f32 = 7.0;

/// a flat drawing, 0 is nothing
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
    /// pixels in a meter
    pub dots: f32,
    /// where the point (0, 0) of the drawing is, in pixels from the left and from the bottom
    pub origin: (f32, f32),
}

impl Sprite {
    /// the pixel at a point in meters
    pub fn at(&self, x: f32, y: f32) -> u32 {
        let column = x * self.dots + self.origin.0;
        let row = self.height as f32 - (y * self.dots + self.origin.1);
        if column < 0.0 || row < 0.0 {
            return 0;
        }
        let (column, row) = (column as usize, row as usize);
        if column < self.width && row < self.height {
            self.pixels[row * self.width + column]
        } else {
            0
        }
    }

    /// the edges in meters: left, right, bottom, top
    pub fn edges(&self) -> [f32; 4] {
        let (x, y) = self.origin;
        [
            -x / self.dots,
            (self.width as f32 - x) / self.dots,
            -y / self.dots,
            (self.height as f32 - y) / self.dots,
        ]
    }
}

/// a shape says how far a point is from its edge, inside it is negative
pub trait Shape: Fn(f32, f32) -> f32 {}
impl<T: Fn(f32, f32) -> f32> Shape for T {}

/// the same as hypot, that one takes much longer to be right in the last digit
pub fn long(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

pub fn oval(x: f32, y: f32, wide: f32, high: f32) -> impl Shape {
    move |px, py| (long((px - x) / wide, (py - y) / high) - 1.0) * wide.min(high)
}

/// a line that goes through some points, each one has its own thickness
pub fn limb<const N: usize>(points: [(f32, f32, f32); N]) -> impl Shape {
    move |px, py| {
        points.windows(2).fold(f32::INFINITY, |best, pair| {
            let ((ax, ay, ar), (bx, by, br)) = (pair[0], pair[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let t = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-9);
            let t = t.clamp(0.0, 1.0);
            let gap = long(px - ax - dx * t, py - ay - dy * t);
            best.min(gap - ar - (br - ar) * t)
        })
    }
}

/// a shape given by where its left and right sides are at some heights, from the bottom up
pub fn outline<const N: usize>(rows: [(f32, f32, f32); N]) -> impl Shape {
    move |px, py| {
        let (low, high) = (rows[0].0, rows[N - 1].0);
        if py < low || py > high {
            return (low - py).max(py - high) + 0.001;
        }
        let i = rows[1..N - 1].iter().filter(|row| row.0 <= py).count();
        let t = (py - rows[i].0) / (rows[i + 1].0 - rows[i].0);
        // a curve that goes through all the points without corners
        let side = |pick: fn(&(f32, f32, f32)) -> f32| {
            let p = |k: usize| pick(&rows[k.min(N - 1)]);
            let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
            b + 0.5
                * t
                * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        };
        let (left, right) = (side(|row| row.1), side(|row| row.2));
        // cloth is cut there, it doesn't curve
        (left - px)
            .max(px - right)
            .max((low - py) * 5.0)
            .max((py - high) * 5.0)
    }
}

/// any shape with straight sides
pub fn polygon<const N: usize>(points: [(f32, f32); N]) -> impl Shape {
    move |px, py| {
        let (mut best, mut inside) = (f32::INFINITY, false);
        for i in 0..N {
            let ((ax, ay), (bx, by)) = (points[i], points[(i + 1) % N]);
            let (dx, dy) = (bx - ax, by - ay);
            let t = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy);
            let t = t.clamp(0.0, 1.0);
            best = best.min(long(px - ax - dx * t, py - ay - dy * t));
            if (ay > py) != (by > py) && px < ax + (py - ay) / dy * dx {
                inside = !inside;
            }
        }
        if inside { -best } else { best }
    }
}

/// a sleeve starts at the seam of the shoulder, not in the middle of the chest
pub fn sleeve(arm: impl Shape) -> impl Shape {
    move |x, y| {
        let seam = 0.158 + (y - 1.25) * 0.09 - x.abs();
        let clip = if y > 1.2 { seam } else { -1.0 };
        arm(x, y).max(clip)
    }
}

/// clothes hang and break, hung is how vertical the folds are
pub fn folds(size: f32, hung: f32, salt: i32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let bend = noise(x * 9.0 / size, y * 4.0 / size, salt) * 2.6;
        let wave = ((x * hung + y * (1.0 - hung)) * 26.0 / size + bend).sin();
        // sharp on one side and soft on the other, like a brush
        let crease = (1.0 - wave.abs()).powi(3);
        let weave = noise(x * 160.0, y * 160.0, salt + 1) - 0.5;
        wave * 0.07 - crease * 0.2 + weave * 0.1
    }
}

pub fn plain(_: f32, _: f32) -> f32 {
    0.0
}

/// side of the squares that are looked at before their pixels, in pixels
const TILE: usize = 8;
/// a shape can say that it is a bit further than it is, this many times at most
const LIAR: f32 = 3.0;

/// call each with the column and the row of the pixels that could be closer than soft to a shape,
/// far gives the distance of a pixel. Most shapes are small and the drawings are big
pub fn near_shape(
    (width, height): (usize, usize),
    far: impl Fn(f32, f32) -> f32,
    soft: f32,
    dots: f32,
    mut each: impl FnMut(usize, usize),
) {
    let limit = soft + LIAR * (TILE as f32 / 2.0 + 1.0) / dots;
    for top in (0..height).step_by(TILE) {
        for left in (0..width).step_by(TILE) {
            let (right, bottom) = ((left + TILE).min(width), (top + TILE).min(height));
            let (x, y) = ([left, right - 1], [top, bottom - 1]);
            let corners = [(x[0], y[0]), (x[1], y[0]), (x[0], y[1]), (x[1], y[1])];
            let middle = ((left + right) / 2, (top + bottom) / 2);
            let mut points = corners.into_iter().chain([middle]);
            if points.all(|(x, y)| far(x as f32, y as f32) > limit) {
                continue;
            }
            for y in top..bottom {
                for x in left..right {
                    each(x, y);
                }
            }
        }
    }
}

/// where a sprite is painted, in meters, one shape over another
pub struct Canvas {
    sprite: Sprite,
    /// how much higher everything is painted, in meters
    pub lift: f32,
}

impl Canvas {
    pub fn new([left, right, bottom, top]: [f32; 4], dots: f32) -> Canvas {
        let (width, height) = (
            ((right - left) * dots) as usize,
            ((top - bottom) * dots) as usize,
        );
        Canvas {
            sprite: Sprite {
                width,
                height,
                pixels: vec![0; width * height],
                dots,
                origin: (-left * dots, -bottom * dots),
            },
            lift: 0.0,
        }
    }

    fn each(&mut self, shape: &impl Shape, mut change: impl FnMut(f32, f32, &mut u32)) {
        let sprite = &mut self.sprite;
        let (size, dots, origin, lift) = (
            (sprite.width, sprite.height),
            sprite.dots,
            sprite.origin,
            self.lift,
        );
        let point = |column: f32, row: f32| {
            let row = size.1 as f32 - 1.0 - row;
            let x = (column + 0.5 - origin.0) / dots;
            (x, (row + 0.5 - origin.1) / dots - lift)
        };
        let far = |column, row| {
            let (x, y) = point(column, row);
            shape(x, y)
        };
        near_shape(size, far, 0.0, dots, |column, row| {
            let (x, y) = point(column as f32, row as f32);
            change(x, y, &mut sprite.pixels[row * size.0 + column]);
        });
    }

    /// paint a shape with volume, round is how far from the edge it stops curving, in meters
    ///
    /// detail makes some points lighter or darker
    pub fn paint(
        &mut self,
        shape: impl Shape,
        round: f32,
        color: u32,
        detail: impl Fn(f32, f32) -> f32,
    ) {
        let dots = self.sprite.dots;
        let (base, shadow) = (split(color), split(SHADOW));
        self.each(&shape, |x, y, pixel| {
            let depth = -shape(x, y);
            if depth <= 0.0 {
                return;
            }
            let step = 0.5 / dots;
            let out = vec3(
                shape(x + step, y) - shape(x - step, y),
                shape(x, y + step) - shape(x, y - step),
                0.0,
            );
            let edge = (1.0 - depth / round).clamp(0.0, 1.0);
            let normal = out.normalized() * edge + vec3(0.0, 0.0, (1.0 - edge * edge).sqrt());
            let mut tone = 0.3 + 0.85 * normal.dot(LIGHT).max(0.0) + detail(x, y);
            // a dirty line between one tone and the next, like a dry brush
            let dirt = noise(x * dots * 0.7, y * dots * 0.7, 230) - 0.5;
            tone = ((tone * TONES + dirt * 0.9).round() / TONES).clamp(0.08, 1.25);
            // the ink of the outline
            if depth < 0.9 / dots {
                tone *= 0.5;
            }
            *pixel = join(shadow.lerp(base, tone.min(1.0)) * tone.max(1.0)).max(1);
        });
    }

    /// darken or lighten what is already painted, soft goes from the edge to the inside
    pub fn shade(&mut self, shape: impl Shape, soft: f32, amount: f32) {
        self.each(&shape, |x, y, pixel| {
            let depth = -shape(x, y);
            if *pixel != 0 && depth > 0.0 {
                let t = (depth / soft.max(1e-6)).min(1.0);
                *pixel = join(split(*pixel) * (1.0 + (amount - 1.0) * t)).max(1);
            }
        });
    }

    /// a flat color over what is already painted
    pub fn ink(&mut self, shape: impl Shape, color: u32) {
        // smaller than a pixel it would be lost
        let least = 0.45 / self.sprite.dots;
        self.each(&shape, |x, y, pixel| {
            if *pixel != 0 && shape(x, y) < least {
                *pixel = color.max(1);
            }
        });
    }

    /// something that shines in the dark
    pub fn shine(&mut self, shape: impl Shape, color: u32) {
        self.ink(shape, GLOW | color);
    }

    pub fn finish(self) -> Sprite {
        self.sprite
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_know_their_inside() {
        assert!(oval(0.0, 0.0, 1.0, 2.0)(0.0, 1.5) < 0.0);
        assert!(oval(0.0, 0.0, 1.0, 2.0)(1.5, 0.0) > 0.0);
        assert!(limb([(0.0, 0.0, 0.2), (1.0, 0.0, 0.4)])(0.9, 0.3) < 0.0);
        assert!(limb([(0.0, 0.0, 0.2), (1.0, 0.0, 0.4)])(0.0, 0.3) > 0.0);
        let square = polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        assert!(square(0.5, 0.5) < -0.4 && square(1.2, 0.5) > 0.1);
        let vase = outline([(0.0, -1.0, 1.0), (1.0, -0.2, 0.2), (2.0, -1.0, 1.0)]);
        assert!(vase(0.5, 0.1) < 0.0 && vase(0.5, 1.0) > 0.0 && vase(0.0, 2.5) > 0.0);
    }

    #[test]
    fn a_painted_point_is_where_it_should() {
        let mut canvas = Canvas::new([-1.0, 1.0, -0.5, 1.5], 50.0);
        canvas.paint(oval(0.4, 1.0, 0.2, 0.2), 0.1, 0x00FF_FFFF, plain);
        let sprite = canvas.finish();
        assert!(sprite.at(0.4, 1.0) != 0 && sprite.at(-0.4, 1.0) == 0);
        assert!(sprite.at(0.4, 0.0) == 0 && sprite.at(9.0, 9.0) == 0);
    }
}
