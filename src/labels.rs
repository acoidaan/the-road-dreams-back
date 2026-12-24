use crate::color::{join, split};
use crate::random::{noise, salted, smooth};
use crate::sprite::{Sprite, long, near_shape};
use crate::triangles::GLOW;
use crate::vec3::{Vec3, vec3};

// what the packets of the shop look like. They are painted once, very big, like a real print,
// and then the light and the folds of the plastic go over it. Here y goes down

type Point = (f32, f32);

/// a drawing that is not finished, it knows how much of each pixel is covered
struct Paper {
    width: usize,
    height: usize,
    /// pixels in a unit
    fine: f32,
    color: Vec<Vec3>,
    solid: Vec<f32>,
}

impl Paper {
    fn new(wide: f32, high: f32, fine: f32) -> Paper {
        let (width, height) = ((wide * fine) as usize, (high * fine) as usize);
        Paper {
            width,
            height,
            fine,
            color: vec![Vec3::default(); width * height],
            solid: vec![0.0; width * height],
        }
    }

    /// change every pixel: its point, its color and how solid it is
    fn each(&mut self, change: impl Fn(f32, f32, &mut Vec3, &mut f32)) {
        for (i, (color, solid)) in self.color.iter_mut().zip(&mut self.solid).enumerate() {
            let x = ((i % self.width) as f32 + 0.5) / self.fine;
            let y = ((i / self.width) as f32 + 0.5) / self.fine;
            change(x, y, color, solid);
        }
    }

    /// paint a shape, soft is how blurred its edge is
    fn blur(
        &mut self,
        shape: &dyn Fn(f32, f32) -> f32,
        soft: f32,
        paint: impl Fn(f32, f32) -> (Vec3, f32),
    ) {
        let soft = soft.max(1.0 / self.fine);
        let (size, fine) = ((self.width, self.height), self.fine);
        let far = |x: f32, y: f32| shape((x + 0.5) / fine, (y + 0.5) / fine);
        near_shape(size, far, soft / 2.0, fine, |x, y| {
            let much = (0.5 - far(x as f32, y as f32) / soft).clamp(0.0, 1.0);
            if much > 0.0 {
                let (new, strong) = paint((x as f32 + 0.5) / fine, (y as f32 + 0.5) / fine);
                let i = y * size.0 + x;
                let (color, solid) = (&mut self.color[i], &mut self.solid[i]);
                *color = color.lerp(new, if *solid > 0.0 { much * strong } else { 1.0 });
                *solid = solid.max(much * strong);
            }
        });
    }

    fn fill(&mut self, shape: &dyn Fn(f32, f32) -> f32, paint: impl Fn(f32, f32) -> Vec3) {
        self.blur(shape, 0.0, |x, y| (paint(x, y), 1.0));
    }

    fn flat(&mut self, shape: &dyn Fn(f32, f32) -> f32, color: u32) {
        let color = split(color);
        self.fill(shape, |_, _| color);
    }

    /// the same shape with a line around it
    fn drawn(&mut self, shape: &dyn Fn(f32, f32) -> f32, line: f32, color: u32) {
        self.flat(&|x, y| shape(x, y) - line, INK);
        self.flat(shape, color);
    }

    /// light on something that is not flat, height is in the same units
    fn relief(&mut self, height: impl Fn(f32, f32) -> f32, wet: f32) {
        let light = vec3(-0.45, -0.62, 0.64).normalized();
        let half = (light + vec3(0.0, 0.0, 1.0)).normalized();
        self.each(|x, y, color, solid| {
            if *solid <= 0.0 {
                return;
            }
            let normal = vec3(
                height(x - 1.0, y) - height(x + 1.0, y),
                height(x, y - 1.0) - height(x, y + 1.0),
                2.0,
            )
            .normalized();
            let tone = 0.42 + 0.78 * normal.dot(light).max(0.0);
            let glint = normal.dot(half).max(0.0).powi(38) * wet;
            *color = (*color * tone.min(1.18)).lerp(vec3(255.0, 250.0, 245.0), glint.min(0.85));
        });
    }

    /// the finished drawing and smaller copies of it, for when it is far
    fn finish(self, high: f32) -> Label {
        let mut sizes = Vec::new();
        let (mut w, mut h) = (self.width, self.height);
        let (mut color, mut solid) = (self.color, self.solid);
        loop {
            let pixel = |(c, s): (&Vec3, &f32)| if *s > 0.5 { join(*c).max(1) } else { 0 };
            sizes.push(Sprite {
                width: w,
                height: h,
                pixels: color.iter().zip(&solid).map(pixel).collect(),
                dots: h as f32 / high,
                origin: (w as f32 / 2.0, 0.0),
            });
            if h < 12 || w < 6 {
                return Label { sizes };
            }
            let (nw, nh) = (w / 2, h / 2);
            let (mut small, mut thin) = (Vec::new(), Vec::new());
            for y in 0..nh {
                for x in 0..nw {
                    let four = [0, 1, w, w + 1].map(|k| (y * 2) * w + x * 2 + k);
                    let sum: f32 = four.iter().map(|&i| solid[i]).sum();
                    let mix = four
                        .iter()
                        .fold(Vec3::default(), |all, &i| all + color[i] * solid[i]);
                    small.push(mix * (1.0 / sum.max(1e-3)));
                    thin.push(sum / 4.0);
                }
            }
            (color, solid, w, h) = (small, thin, nw, nh);
        }
    }
}

/// the same drawing in several sizes, the first one is the biggest
pub struct Label {
    pub sizes: Vec<Sprite>,
}

impl Label {
    /// how high it is, in meters
    pub fn high(&self) -> f32 {
        self.sizes[0].height as f32 / self.sizes[0].dots
    }

    /// the same with its own light
    pub fn lit(mut self, much: f32) -> Label {
        for pixel in self.sizes.iter_mut().flat_map(|sprite| &mut sprite.pixels) {
            if *pixel != 0 {
                *pixel = GLOW | join(split(*pixel) * much);
            }
        }
        self
    }

    /// the one that has as many dots as pixels it is going to take
    pub fn seen_with(&self, dots: f32) -> &Sprite {
        let enough = |sprite: &&Sprite| sprite.dots >= dots * 0.8;
        self.sizes
            .iter()
            .rev()
            .find(enough)
            .unwrap_or(&self.sizes[0])
    }
}

const INK: u32 = 0x00181418;
const WHITE: u32 = 0x00F6F4EC;
const NAVY: u32 = 0x001E1C82;

/// a line that goes through all the points without corners
fn curve(points: &[Point], closed: bool) -> Vec<Point> {
    let n = points.len() as i32;
    let p = |i: i32| {
        let i = if closed {
            i.rem_euclid(n)
        } else {
            i.clamp(0, n - 1)
        };
        points[i as usize]
    };
    let mut all = Vec::new();
    for i in 0..if closed { n } else { n - 1 } {
        let [a, b, c, d] = [p(i - 1), p(i), p(i + 1), p(i + 2)];
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let at = |a: f32, b: f32, c: f32, d: f32| {
                b + 0.5
                    * t
                    * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
            };
            all.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
        }
    }
    if !closed {
        all.push(points[points.len() - 1]);
    }
    all
}

fn to_segment(x: f32, y: f32, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-9);
    let t = t.clamp(0.0, 1.0);
    long(x - a.0 - dx * t, y - a.1 - dy * t)
}

/// the box around some points, further than this from it nobody asks
fn around(points: &[Point]) -> impl Fn(f32, f32) -> f32 + use<> {
    let big = f32::INFINITY;
    let [l, r, t, b] = points.iter().fold([big, -big, big, -big], |e, p| {
        [e[0].min(p.0), e[1].max(p.0), e[2].min(p.1), e[3].max(p.1)]
    });
    move |x, y| (l - x).max(x - r).max(t - y).max(y - b)
}

/// the inside of some points
fn area(points: Vec<Point>) -> impl Fn(f32, f32) -> f32 {
    let far = around(&points);
    move |x, y| {
        let out = far(x, y);
        if out > 60.0 {
            return out;
        }
        let (mut best, mut inside) = (f32::INFINITY, false);
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            best = best.min(to_segment(x, y, a, b));
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
        if inside { -best } else { best }
    }
}

fn blob(points: &[Point]) -> impl Fn(f32, f32) -> f32 + use<> {
    area(curve(points, true))
}

fn egg(x: f32, y: f32, wide: f32, high: f32, turn: f32) -> impl Fn(f32, f32) -> f32 {
    let (sin, cos) = turn.sin_cos();
    move |px, py| {
        let (dx, dy) = (px - x, py - y);
        let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
        (long(u / wide, v / high) - 1.0) * wide.min(high)
    }
}

/// strokes of a brush, each one with its own thickness
#[derive(Default)]
struct Strokes(Vec<(Vec<Point>, f32)>);

impl Strokes {
    fn add(mut self, points: &[Point], thick: f32) -> Strokes {
        self.0.push((curve(points, false), thick));
        self
    }

    fn shape(self) -> impl Fn(f32, f32) -> f32 {
        let each: Vec<_> = self
            .0
            .into_iter()
            .map(|(line, thick)| (around(&line), line, thick))
            .collect();
        move |x, y| {
            each.iter().fold(f32::INFINITY, |best, (far, line, thick)| {
                let out = far(x, y) - thick;
                if out > best.min(60.0) {
                    return best.min(out);
                }
                line.windows(2).fold(best, |best, two| {
                    best.min(to_segment(x, y, two[0], two[1]) - thick)
                })
            })
        }
    }
}

/// how each letter is written with a brush, a capital is 1 high and a small letter 0.64
fn letter(letter: char) -> &'static [&'static [Point]] {
    match letter {
        'a' => &[
            &[(0.46, 0.64), (0.46, 0.32), (0.46, 0.0)],
            &[
                (0.45, 0.48),
                (0.26, 0.64),
                (0.06, 0.52),
                (0.0, 0.31),
                (0.07, 0.09),
                (0.25, 0.0),
                (0.45, 0.16),
            ],
        ],
        'c' => &[&[
            (0.42, 0.52),
            (0.26, 0.64),
            (0.07, 0.52),
            (0.0, 0.31),
            (0.08, 0.09),
            (0.26, 0.0),
            (0.43, 0.11),
        ]],
        'e' => &[
            &[(0.03, 0.33), (0.46, 0.34)],
            &[
                (0.46, 0.34),
                (0.42, 0.55),
                (0.25, 0.65),
                (0.07, 0.53),
                (0.0, 0.31),
                (0.08, 0.09),
                (0.27, 0.0),
                (0.45, 0.1),
            ],
        ],
        'g' => &[
            &[
                (0.46, 0.64),
                (0.46, 0.0),
                (0.4, -0.24),
                (0.2, -0.3),
                (0.03, -0.2),
            ],
            &[
                (0.45, 0.48),
                (0.26, 0.64),
                (0.06, 0.52),
                (0.0, 0.31),
                (0.07, 0.09),
                (0.25, 0.0),
                (0.45, 0.16),
            ],
        ],
        'i' => &[&[(0.0, 0.62), (0.0, 0.0)], &[(0.0, 0.93), (0.0, 0.95)]],
        'í' => &[&[(0.0, 0.62), (0.0, 0.0)], &[(0.0, 0.86), (0.14, 1.06)]],
        'l' | 'I' => &[&[(0.0, 1.0), (0.0, 0.0)]],
        'm' => &[
            &[(0.0, 0.64), (0.0, 0.0)],
            &[
                (0.0, 0.46),
                (0.13, 0.63),
                (0.28, 0.58),
                (0.33, 0.42),
                (0.33, 0.0),
            ],
            &[
                (0.33, 0.46),
                (0.46, 0.63),
                (0.61, 0.58),
                (0.66, 0.42),
                (0.66, 0.0),
            ],
        ],
        'n' => &[
            &[(0.0, 0.64), (0.0, 0.0)],
            &[
                (0.0, 0.44),
                (0.16, 0.63),
                (0.36, 0.59),
                (0.45, 0.42),
                (0.45, 0.0),
            ],
        ],
        'o' => &[&[
            (0.26, 0.64),
            (0.07, 0.54),
            (0.0, 0.32),
            (0.07, 0.1),
            (0.26, 0.0),
            (0.45, 0.1),
            (0.52, 0.32),
            (0.45, 0.54),
            (0.26, 0.64),
        ]],
        'p' => &[
            &[(0.0, 0.64), (0.0, -0.32)],
            &[
                (0.0, 0.48),
                (0.2, 0.64),
                (0.4, 0.54),
                (0.47, 0.32),
                (0.4, 0.1),
                (0.2, 0.0),
                (0.0, 0.14),
            ],
        ],
        'r' => &[
            &[(0.0, 0.64), (0.0, 0.0)],
            &[(0.0, 0.4), (0.12, 0.59), (0.32, 0.62)],
        ],
        'S' => &[&[
            (0.5, 0.86),
            (0.28, 1.0),
            (0.05, 0.88),
            (0.04, 0.66),
            (0.26, 0.52),
            (0.5, 0.38),
            (0.5, 0.13),
            (0.26, 0.0),
            (0.0, 0.13),
        ]],
        's' => &[&[
            (0.42, 0.53),
            (0.24, 0.64),
            (0.06, 0.55),
            (0.07, 0.4),
            (0.23, 0.32),
            (0.4, 0.23),
            (0.4, 0.08),
            (0.22, 0.0),
            (0.02, 0.1),
        ]],
        't' => &[
            &[(0.14, 0.9), (0.14, 0.2), (0.22, 0.03), (0.38, 0.03)],
            &[(0.0, 0.62), (0.36, 0.62)],
        ],
        'u' => &[
            &[
                (0.0, 0.64),
                (0.0, 0.2),
                (0.1, 0.02),
                (0.3, 0.02),
                (0.45, 0.2),
            ],
            &[(0.45, 0.64), (0.45, 0.0)],
        ],
        'A' => &[
            &[(0.0, 0.0), (0.3, 1.0)],
            &[(0.3, 1.0), (0.6, 0.0)],
            &[(0.12, 0.33), (0.48, 0.33)],
        ],
        'B' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[
                (0.0, 1.0),
                (0.28, 0.99),
                (0.43, 0.85),
                (0.4, 0.62),
                (0.25, 0.54),
                (0.0, 0.54),
            ],
            &[
                (0.25, 0.54),
                (0.46, 0.44),
                (0.5, 0.22),
                (0.38, 0.03),
                (0.0, 0.0),
            ],
        ],
        'C' => &[&[
            (0.6, 0.84),
            (0.36, 1.0),
            (0.1, 0.84),
            (0.0, 0.5),
            (0.1, 0.16),
            (0.36, 0.0),
            (0.6, 0.16),
        ]],
        'D' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[
                (0.0, 1.0),
                (0.3, 0.98),
                (0.54, 0.82),
                (0.63, 0.5),
                (0.54, 0.18),
                (0.3, 0.02),
                (0.0, 0.0),
            ],
        ],
        'E' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[(0.0, 1.0), (0.5, 1.0)],
            &[(0.0, 0.52), (0.42, 0.52)],
            &[(0.0, 0.0), (0.52, 0.0)],
        ],
        'F' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[(0.0, 1.0), (0.5, 1.0)],
            &[(0.0, 0.52), (0.42, 0.52)],
        ],
        'H' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[(0.62, 1.0), (0.62, 0.0)],
            &[(0.0, 0.52), (0.62, 0.52)],
        ],
        'L' => &[&[(0.0, 1.0), (0.0, 0.0)], &[(0.0, 0.0), (0.46, 0.0)]],
        'M' => &[
            &[(0.0, 0.0), (0.05, 1.0)],
            &[(0.05, 1.0), (0.36, 0.25)],
            &[(0.36, 0.25), (0.67, 1.0)],
            &[(0.67, 1.0), (0.72, 0.0)],
        ],
        'N' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(0.0, 1.0), (0.56, 0.0)],
            &[(0.56, 0.0), (0.56, 1.0)],
        ],
        'O' => &[&[
            (0.34, 1.0),
            (0.09, 0.85),
            (0.0, 0.5),
            (0.09, 0.15),
            (0.34, 0.0),
            (0.59, 0.15),
            (0.68, 0.5),
            (0.59, 0.85),
            (0.34, 1.0),
        ]],
        'R' => &[
            &[(0.0, 1.0), (0.0, 0.0)],
            &[
                (0.0, 1.0),
                (0.3, 0.99),
                (0.47, 0.84),
                (0.45, 0.6),
                (0.28, 0.48),
                (0.0, 0.48),
            ],
            &[(0.26, 0.48), (0.52, 0.0)],
        ],
        'T' => &[&[(0.0, 1.0), (0.66, 1.0)], &[(0.33, 1.0), (0.33, 0.0)]],
        'U' => &[&[
            (0.0, 1.0),
            (0.0, 0.3),
            (0.1, 0.05),
            (0.28, 0.0),
            (0.46, 0.05),
            (0.56, 0.3),
            (0.56, 1.0),
        ]],
        '1' => &[&[(0.0, 0.76), (0.24, 1.0)], &[(0.24, 1.0), (0.24, 0.0)]],
        '4' => &[
            &[(0.42, 0.0), (0.42, 1.0)],
            &[(0.42, 1.0), (0.0, 0.3)],
            &[(0.0, 0.3), (0.58, 0.3)],
        ],
        _ => &[],
    }
}

/// a word written along x, place says where each point of it goes, up is positive for it
fn word(text: &str, gap: f32, thick: f32, place: impl Fn(f32, f32) -> Point) -> Strokes {
    let mut all = Strokes::default();
    let mut left = 0.0;
    for one in text.chars() {
        let mut right = left + if one == ' ' { 0.3 } else { 0.0 };
        for stroke in letter(one) {
            let points: Vec<Point> = curve(stroke, false)
                .into_iter()
                .map(|(x, y)| {
                    right = f32::max(right, left + x);
                    place(left + x, y)
                })
                .collect();
            all.0.push((points, thick));
        }
        left = right + gap;
    }
    all
}

/// a straight word: where it starts, how high it is, how much it climbs and how much it leans
fn row(text: &str, at: Point, high: f32, climb: f32, lean: f32, gap: f32, thick: f32) -> Strokes {
    word(text, gap, thick, move |x, y| {
        let x = x + y * lean;
        (at.0 + high * x, at.1 - high * (y + x * climb))
    })
}

/// fried potato: it bends like a saddle, has bubbles and a toasted edge
fn crisp(paper: &mut Paper, x: f32, y: f32, wide: f32, high: f32, turn: f32, salt: i32) {
    let base = egg(x, y, wide, high, turn);
    let shape =
        move |px: f32, py: f32| base(px, py) + (noise(px * 0.022, py * 0.022, salt) - 0.5) * 34.0;
    paper.blur(&|px, py| shape(px - 7.0, py - 11.0), 26.0, |_, _| {
        (vec3(70.0, 8.0, 6.0), 0.55)
    });
    let (sin, cos) = (turn + 0.5).sin_cos();
    let height = move |px: f32, py: f32| {
        let (dx, dy) = (px - x, py - y);
        let (u, v) = ((dx * cos + dy * sin) / wide, (dy * cos - dx * sin) / high);
        (u * u * 0.9 - v * v * 0.8 + u * 0.25) * 42.0
            + noise(px * 0.05, py * 0.05, salt + 1) * 7.0
            + noise(px * 0.17, py * 0.17, salt + 2) * 1.6
    };
    paper.fill(&shape, |px, py| {
        let normal = vec3(
            height(px - 1.5, py) - height(px + 1.5, py),
            height(px, py - 1.5) - height(px, py + 1.5),
            3.0,
        )
        .normalized();
        let light = normal.dot(vec3(-0.5, -0.62, 0.6)).clamp(0.0, 1.0);
        let edge = (1.0 + shape(px, py) / 13.0).clamp(0.0, 1.0);
        let color = vec3(198.0, 118.0, 16.0).lerp(vec3(255.0, 226.0, 104.0), smooth(light * 1.12));
        color.lerp(vec3(226.0, 150.0, 34.0), edge * edge * 0.55)
            * (0.97 + noise(px * 0.3, py * 0.3, salt + 3) * 0.06)
    });
}

/// a bag of crisps from the front, 640 by 1080
pub fn munchitos() -> Label {
    let mut p = Paper::new(640.0, 1080.0, 0.62);
    let mut bag: Vec<Point> = curve(
        &[
            (628.0, 60.0),
            (606.0, 200.0),
            (590.0, 420.0),
            (588.0, 640.0),
            (600.0, 860.0),
            (630.0, 1020.0),
        ],
        false,
    );
    let teeth = |bag: &mut Vec<Point>, from: f32, to: f32, y: f32, out: f32| {
        for i in 0..=52 {
            let x = from + (to - from) * i as f32 / 52.0;
            bag.push((x, y + if i % 2 == 0 { 0.0 } else { out }));
        }
    };
    teeth(&mut bag, 634.0, 6.0, 1074.0, -8.0);
    bag.extend(curve(
        &[
            (10.0, 1020.0),
            (38.0, 860.0),
            (54.0, 640.0),
            (50.0, 420.0),
            (34.0, 200.0),
            (12.0, 60.0),
        ],
        false,
    ));
    teeth(&mut bag, 6.0, 634.0, 6.0, 8.0);
    let bag = area(bag);
    p.fill(&bag, |_, y| {
        vec3(226.0, 34.0, 26.0).lerp(vec3(190.0, 18.0, 20.0), y / 1080.0)
    });

    // what is inside, on the outside
    for (i, (x, y, wide, high, turn)) in [
        (120.0, 760.0, 78.0, 108.0, 0.5),
        (505.0, 742.0, 92.0, 82.0, -0.3),
        (232.0, 838.0, 112.0, 98.0, 0.25),
        (548.0, 850.0, 66.0, 96.0, 0.4),
        (392.0, 812.0, 96.0, 74.0, -0.15),
        (396.0, 918.0, 146.0, 82.0, 0.06),
    ]
    .into_iter()
    .enumerate()
    {
        crisp(&mut p, x, y, wide, high, turn, 400 + i as i32 * 7);
    }

    // the band with the name, traced over a real one
    let (ox, oy) = (12.0, 200.0);
    let moved = |points: &[Point]| {
        points
            .iter()
            .map(|&(x, y)| (x + ox, y + oy))
            .collect::<Vec<_>>()
    };
    let shade = |shape: &dyn Fn(f32, f32) -> f32, p: &mut Paper| {
        p.blur(&|x, y| shape(x - 3.0, y - 8.0), 18.0, |_, _| {
            (vec3(90.0, 4.0, 10.0), 0.5)
        });
    };
    let band = area(moved(&[
        (28.0, 88.0),
        (100.0, 74.0),
        (200.0, 78.0),
        (320.0, 100.0),
        (420.0, 106.0),
        (500.0, 88.0),
        (542.0, 44.0),
        (560.0, 90.0),
        (586.0, 160.0),
        (600.0, 214.0),
        (572.0, 246.0),
        (568.0, 278.0),
        (450.0, 292.0),
        (300.0, 284.0),
        (200.0, 272.0),
        (150.0, 286.0),
        (148.0, 306.0),
        (90.0, 316.0),
        (44.0, 338.0),
    ]));
    shade(&band, &mut p);
    p.fill(&band, |x, y| {
        vec3(34.0, 24.0, 148.0).lerp(vec3(16.0, 12.0, 104.0), ((x + y) / 900.0).min(1.0))
    });
    for stripe in [
        &[
            (30.0, 74.0),
            (100.0, 59.0),
            (200.0, 60.0),
            (300.0, 84.0),
            (400.0, 92.0),
            (494.0, 74.0),
            (500.0, 94.0),
            (420.0, 110.0),
            (310.0, 103.0),
            (200.0, 78.0),
            (100.0, 76.0),
            (30.0, 93.0),
        ][..],
        &[
            (388.0, 70.0),
            (455.0, 61.0),
            (526.0, 28.0),
            (542.0, 44.0),
            (480.0, 78.0),
            (398.0, 90.0),
        ],
        &[
            (46.0, 288.0),
            (120.0, 259.0),
            (200.0, 258.0),
            (300.0, 272.0),
            (430.0, 285.0),
            (562.0, 264.0),
            (570.0, 286.0),
            (450.0, 310.0),
            (330.0, 302.0),
            (200.0, 289.0),
            (120.0, 291.0),
            (52.0, 315.0),
        ],
        &[
            (46.0, 325.0),
            (90.0, 304.0),
            (147.0, 294.0),
            (149.0, 321.0),
            (90.0, 332.0),
            (48.0, 357.0),
        ],
        &[
            (558.0, 242.0),
            (600.0, 212.0),
            (600.0, 236.0),
            (570.0, 260.0),
        ],
    ] {
        p.flat(&area(moved(stripe)), WHITE);
    }
    let name = |thin: f32| {
        let m = area(moved(&[
            (26.0, 118.0),
            (55.0, 98.0),
            (63.0, 165.0),
            (74.0, 160.0),
            (82.0, 112.0),
            (77.0, 92.0),
            (140.0, 91.0),
            (139.0, 115.0),
            (111.0, 118.0),
            (110.0, 190.0),
            (115.0, 247.0),
            (80.0, 256.0),
            (83.0, 200.0),
            (80.0, 165.0),
            (64.0, 232.0),
            (50.0, 237.0),
            (42.0, 175.0),
            (41.0, 244.0),
            (33.0, 258.0),
            (30.0, 180.0),
        ]));
        let mut rest = Strokes::default();
        for (line, thick) in [
            (
                &[
                    (131.0, 128.0),
                    (124.0, 180.0),
                    (131.0, 212.0),
                    (150.0, 219.0),
                    (166.0, 206.0),
                    (172.0, 165.0),
                    (171.0, 110.0),
                ][..],
                11.0,
            ),
            (&[(199.0, 117.0), (206.0, 165.0), (205.0, 219.0)], 11.0),
            (
                &[
                    (208.0, 132.0),
                    (226.0, 124.0),
                    (242.0, 134.0),
                    (247.0, 175.0),
                    (251.0, 214.0),
                    (272.0, 238.0),
                    (302.0, 246.0),
                    (330.0, 256.0),
                ],
                10.0,
            ),
            (
                &[
                    (311.0, 178.0),
                    (310.0, 146.0),
                    (297.0, 131.0),
                    (279.0, 134.0),
                    (272.0, 160.0),
                    (279.0, 194.0),
                    (300.0, 211.0),
                    (325.0, 222.0),
                ],
                10.5,
            ),
            (
                &[
                    (321.0, 112.0),
                    (333.0, 150.0),
                    (343.0, 190.0),
                    (352.0, 231.0),
                ],
                10.5,
            ),
            (
                &[
                    (340.0, 180.0),
                    (354.0, 168.0),
                    (367.0, 175.0),
                    (377.0, 207.0),
                    (388.0, 243.0),
                ],
                9.5,
            ),
            (&[(371.0, 139.0), (378.0, 141.0)], 13.5),
            (&[(389.0, 170.0), (399.0, 205.0), (410.0, 236.0)], 10.0),
            (
                &[
                    (413.0, 130.0),
                    (422.0, 165.0),
                    (431.0, 214.0),
                    (445.0, 239.0),
                    (466.0, 243.0),
                ],
                10.5,
            ),
            (&[(404.0, 184.0), (452.0, 171.0)], 8.0),
            (
                &[
                    (494.0, 156.0),
                    (474.0, 170.0),
                    (470.0, 200.0),
                    (482.0, 230.0),
                    (502.0, 237.0),
                    (517.0, 218.0),
                    (516.0, 185.0),
                    (505.0, 162.0),
                    (494.0, 156.0),
                ],
                11.0,
            ),
            (
                &[
                    (561.0, 144.0),
                    (545.0, 137.0),
                    (528.0, 146.0),
                    (531.0, 166.0),
                    (551.0, 176.0),
                    (572.0, 191.0),
                    (572.0, 214.0),
                    (555.0, 224.0),
                    (537.0, 212.0),
                ],
                10.5,
            ),
        ] {
            rest = rest.add(&moved(line), thick);
        }
        let rest = rest.shape();
        move |x: f32, y: f32| m(x, y).min(rest(x, y)) + thin
    };
    p.blur(&|x, y| name(0.0)(x, y), 0.0, |_, _| (Vec3::default(), 0.0));
    let (edge, face) = (name(0.0), name(2.6));
    p.blur(&|x, y| edge(x - 3.0, y - 5.0), 9.0, |_, _| {
        (vec3(6.0, 4.0, 50.0), 0.8)
    });
    p.flat(&edge, 0x00A8A8AC);
    p.fill(&face, |x, _| {
        vec3(196.0, 196.0, 192.0).lerp(vec3(250.0, 249.0, 242.0), smooth((x - 60.0) / 260.0))
    });

    // the boy of the brand
    let (x, y) = (322.0, 172.0);
    p.blur(&egg(x, y + 6.0, 104.0, 104.0, 0.0), 14.0, |_, _| {
        (vec3(120.0, 8.0, 10.0), 0.6)
    });
    p.fill(&egg(x, y, 102.0, 102.0, 0.0), |px, py| {
        let near = 1.0 - ((px - x + 30.0).hypot(py - y + 40.0) / 150.0).min(1.0);
        vec3(214.0, 26.0, 22.0).lerp(vec3(255.0, 120.0, 92.0), near)
    });
    p.flat(&egg(x + 2.0, y - 28.0, 63.0, 60.0, 0.0), INK);
    p.flat(&egg(x + 2.0, y - 26.0, 54.0, 52.0, 0.0), WHITE);
    for side in [-1.0, 1.0] {
        p.flat(&egg(x + side * 33.0, y - 34.0, 10.0, 9.0, 0.0), 0x00E8403C);
        p.flat(&egg(x + 2.0 + side * 16.0, y - 50.0, 4.0, 5.0, 0.0), INK);
    }
    p.flat(
        &Strokes::default()
            .add(
                &[
                    (x - 44.0, y - 62.0),
                    (x - 10.0, y - 72.0),
                    (x + 22.0, y - 66.0),
                    (x + 46.0, y - 78.0),
                ],
                6.0,
            )
            .add(
                &[
                    (x - 4.0, y - 40.0),
                    (x + 3.0, y - 37.0),
                    (x + 9.0, y - 41.0),
                ],
                2.0,
            )
            .shape(),
        INK,
    );
    let smile = blob(&[
        (x - 34.0, y - 26.0),
        (x, y - 20.0),
        (x + 36.0, y - 28.0),
        (x + 27.0, y + 4.0),
        (x + 2.0, y + 15.0),
        (x - 24.0, y + 5.0),
    ]);
    p.flat(&smile, INK);
    p.flat(&|px, py| smile(px, py) + 5.0, WHITE);
    let ring = word("matutano", 0.3, 3.3, |u, v| {
        let angle = 2.62 - u * 0.375;
        let far = 68.0 + (0.64 - v) * 34.0;
        (x + angle.cos() * far, y - 6.0 + angle.sin() * far)
    });
    p.flat(&ring.shape(), WHITE);
    let kind = row("Original", (352.0, 640.0), 66.0, 0.12, 0.34, 0.13, 3.4)
        .add(
            &[
                (362.0, 662.0),
                (430.0, 648.0),
                (530.0, 636.0),
                (470.0, 656.0),
                (420.0, 662.0),
            ],
            2.4,
        )
        .shape();
    p.blur(&|x, y| kind(x - 2.0, y - 3.0), 5.0, |_, _| {
        (vec3(110.0, 6.0, 8.0), 0.6)
    });
    p.flat(&kind, WHITE);

    // the air inside, and the plastic that pulls from the seams
    let mut creases = Vec::new();
    for i in 0..26 {
        let at = |salt| salted(i, 500 + salt);
        let top = i % 2 == 0;
        let (x, long) = (40.0 + at(0) * 560.0, 60.0 + at(1) * 210.0);
        let lean = (320.0 - x) * 0.35 + (at(2) - 0.5) * 90.0;
        let (from, to) = if top {
            (58.0, 58.0 + long)
        } else {
            (1022.0, 1022.0 - long)
        };
        creases.push((
            (x, from),
            (x + lean, to),
            5.0 + at(3) * 9.0,
            (at(4) - 0.35) * 11.0,
        ));
    }
    for (from, to, wide, deep) in [
        ((70.0, 250.0), (190.0, 560.0), 9.0, 7.0),
        ((560.0, 330.0), (430.0, 470.0), 8.0, 6.0),
        ((90.0, 620.0), (300.0, 690.0), 10.0, 6.0),
        ((575.0, 560.0), (470.0, 700.0), 9.0, -7.0),
        ((160.0, 90.0), (250.0, 420.0), 6.0, 6.0),
    ] {
        creases.push((from, to, wide, deep));
    }
    p.relief(
        move |x, y| {
            let (u, v) = ((x - 320.0) / 300.0, (y - 540.0) / 500.0);
            let air = (1.0 - u.powi(4)).max(0.0) * (1.0 - v.powi(6)).max(0.0) * 78.0;
            if !(56.0..1024.0).contains(&y) {
                // pressed flat, with little lines
                return (y * 0.75).sin() * 1.1;
            }
            let folds: f32 = creases
                .iter()
                .map(|&(a, b, wide, deep)| {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = ((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy);
                    if !(0.0..1.0).contains(&t) {
                        return 0.0;
                    }
                    // it bends a bit and gets wider
                    let bend = (t * std::f32::consts::PI).sin() * wide * 1.4;
                    let d = ((x - a.0) * dy - (y - a.1) * dx) / dx.hypot(dy) + bend;
                    let d = d / (wide * (0.8 + t));
                    let fade = (1.0 - t).powf(1.4) * (t * 9.0).min(1.0);
                    if d.abs() > 3.0 {
                        0.0
                    } else {
                        deep * fade * (-d * d).exp()
                    }
                })
                .sum();
            air + folds + noise(x * 0.018, y * 0.012, 520) * 22.0
        },
        0.8,
    );
    p.finish(0.3)
}

/// half of the width of the bottle at a height
fn bottle(y: f32) -> f32 {
    let rows = [
        (0.0, 27.0),
        (6.0, 30.0),
        (46.0, 30.0),
        (47.0, 27.0),
        (52.0, 27.0),
        (53.0, 34.0),
        (60.0, 34.0),
        (61.0, 26.0),
        (84.0, 26.0),
        (110.0, 32.0),
        (150.0, 52.0),
        (200.0, 78.0),
        (250.0, 92.0),
        (290.0, 96.0),
        (300.0, 93.0),
        (520.0, 93.0),
        (530.0, 96.0),
        (600.0, 97.0),
        (660.0, 95.0),
        (690.0, 86.0),
        (704.0, 72.0),
    ];
    let i = rows
        .iter()
        .rposition(|row| row.0 <= y)
        .unwrap_or(0)
        .min(rows.len() - 2);
    let t = ((y - rows[i].0) / (rows[i + 1].0 - rows[i].0)).clamp(0.0, 1.0);
    rows[i].1 + (rows[i + 1].1 - rows[i].1) * t
}

/// the print of the bottle, before going around it, 660 by 560
fn clipper_print() -> Paper {
    let mut p = Paper::new(660.0, 560.0, 1.0);
    p.fill(&|_, _| -9.0, |x, y| {
        let near = 1.0 - ((x - 260.0).hypot(y - 230.0) / 420.0).min(1.0);
        vec3(214.0, 96.0, 160.0).lerp(
            vec3(250.0, 206.0, 226.0),
            near + noise(x * 0.02, y * 0.02, 540) * 0.2,
        )
    });
    let wave = blob(&[
        (-20.0, 330.0),
        (60.0, 400.0),
        (150.0, 442.0),
        (270.0, 430.0),
        (390.0, 392.0),
        (480.0, 340.0),
        (560.0, 270.0),
        (630.0, 200.0),
        (700.0, 120.0),
        (720.0, 300.0),
        (700.0, 470.0),
        (500.0, 500.0),
        (300.0, 530.0),
        (100.0, 520.0),
        (-40.0, 470.0),
    ]);
    let big = {
        let outer = egg(196.0, 235.0, 162.0, 168.0, -0.2);
        let inner = egg(222.0, 232.0, 98.0, 118.0, -0.2);
        let mouth = area(vec![
            (236.0, 236.0),
            (262.0, 60.0),
            (470.0, 20.0),
            (470.0, 330.0),
            (300.0, 330.0),
        ]);
        move |x: f32, y: f32| outer(x, y).max(-inner(x, y)).max(-mouth(x, y))
    };
    let hook = Strokes::default()
        .add(&[(206.0, 96.0), (252.0, 100.0), (268.0, 134.0)], 16.0)
        .shape();
    let blue = |x: f32, y: f32| big(x, y).min(hook(x, y)).min(wave(x, y));
    for (grow, color) in [(17.0, 0x00E068A4), (10.0, 0x00F8E8F4)] {
        p.flat(&|x, y| blue(x, y) - grow, color);
    }
    p.fill(&blue, |_, y| {
        vec3(40.0, 44.0, 176.0).lerp(vec3(22.0, 20.0, 120.0), y / 560.0)
    });
    let rest = row("lipper", (250.0, 352.0), 118.0, 0.52, 0.2, 0.3, 11.5).shape();
    for (grow, color) in [(13.0, 0x00E068A4), (8.0, 0x00FAF0F8), (0.0, 0x0020208C)] {
        p.flat(&|x, y| rest(x, y) - grow, color);
    }
    let taste = word("FRESA", 0.2, 6.5, |u, v| {
        let angle = 0.32 - u * 0.17;
        let far = 470.0 - v * 58.0;
        (276.0 - angle.sin() * far, 22.0 + angle.cos() * far)
    })
    .shape();
    p.flat(&|x, y| taste(x, y) - 4.0, 0x00701838);
    p.flat(&taste, 0x00F8707C);
    // two of the little things that nobody reads
    p.flat(&egg(556.0, 446.0, 74.0, 34.0, -0.25), 0x00D83018);
    let little = row("SIN", (520.0, 448.0), 24.0, 0.2, 0.1, 0.3, 2.4).shape();
    p.flat(&little, 0x00F8D048);
    p
}

/// a bottle of clipper, cold, 200 by 706
pub fn clipper() -> Label {
    let print = clipper_print();
    let mut p = Paper::new(210.0, 706.0, 1.0);
    let middle = 105.0;
    let shape = |x: f32, y: f32| (x - middle).abs() - bottle(y);
    let (top, bottom) = (300.0, 520.0);
    p.fill(&shape, |x, y| {
        let u = ((x - middle) / bottle(y)).clamp(-1.0, 1.0);
        let round = (1.0 - u * u).sqrt();
        // a window on the left and a lamp on the right
        let shine = |at: f32, wide: f32| (-((u - at) / wide).powi(2)).exp();
        if y < 47.0 {
            let ridge = 0.86 + 0.22 * (u.asin() * 26.0).sin();
            let color = vec3(44.0, 60.0, 196.0)
                * ((0.35 + 0.75 * round) * if y > 8.0 { ridge } else { 1.1 });
            return color.lerp(vec3(235.0, 240.0, 255.0), shine(-0.45, 0.14) * 0.6);
        }
        if (top..bottom).contains(&y) {
            let along = u.asin() * 93.0 / 0.36 + 318.0;
            let (px, py) = (
                along.clamp(0.0, 659.0) as usize,
                ((y - top) / (bottom - top) * 559.0) as usize,
            );
            let paper = print.color[py * print.width + px];
            // paper that has been wet, with an edge
            let edge = ((y - top).min(bottom - y) / 3.0).min(1.0);
            let light = (0.3 + 0.8 * round) * (0.75 + 0.25 * edge);
            return (paper * light).lerp(
                vec3(255.0, 250.0, 255.0),
                shine(-0.52, 0.1) * 0.42 + shine(0.7, 0.05) * 0.2,
            );
        }
        // the drink is lighter where the light goes out
        let level = 128.0 + u * u * 5.0;
        let full = y > level;
        let through = (0.5 + 0.5 * (u * 1.15 + 0.25)).clamp(0.0, 1.0);
        let mut color = if full {
            let deep = vec3(96.0, 4.0, 14.0).lerp(
                vec3(232.0, 30.0, 40.0),
                smooth(through) * 0.75 + 0.25 * noise(x * 0.03, y * 0.012, 541),
            );
            // the bottom has feet, each one makes its own light
            let low = smooth(((y - 610.0) / 60.0).clamp(0.0, 1.0));
            let feet = 1.0 + low * (0.5 * (u.asin() * 5.0).cos().abs() - 0.35);
            deep * feet
        } else {
            // empty glass
            vec3(78.0, 74.0, 88.0) * (0.45 + 0.4 * (1.0 - round)) + vec3(24.0, 8.0, 12.0)
        };
        if full && y < level + 5.0 {
            color = vec3(255.0, 120.0, 124.0);
        }
        // the edge of the glass is dark, and right after it there is a line of light
        color = color * (0.25 + 0.75 * smooth((round * 2.6).min(1.0)));
        color = color.lerp(vec3(255.0, 180.0, 178.0), shine(0.9, 0.035) * 0.5);
        let broken = 0.55 + 0.45 * noise(x * 0.02, y * 0.03, 542);
        let glass = shine(-0.55, 0.09) * 0.85 * broken
            + shine(-0.32, 0.03) * 0.35
            + shine(0.62, 0.05) * 0.45 * broken;
        color.lerp(vec3(255.0, 246.0, 246.0), glass.min(0.9))
    });
    // small drops of water
    for i in 0..230 {
        let at = |salt| salted(i, 550 + salt);
        let y = 140.0 + at(0) * 540.0;
        let x = middle + (at(1) * 2.0 - 1.0) * (bottle(y) - 6.0);
        let size = 1.2 + at(2).powi(3) * 3.6;
        p.blur(
            &egg(x + 0.7, y + 1.2, size, size * 1.25, 0.0),
            1.6,
            |_, _| (vec3(30.0, 0.0, 10.0), 0.35),
        );
        p.blur(
            &egg(
                x - size * 0.25,
                y - size * 0.35,
                size * 0.5,
                size * 0.5,
                0.0,
            ),
            1.2,
            |_, _| (vec3(255.0, 236.0, 240.0), 0.75),
        );
    }
    p.finish(0.3)
}

/// what they write on everything
fn tirma_name(p: &mut Paper, at: Point, k: f32) {
    let word = row("Tirma", at, 26.0 * k, 0.06, 0.25, 0.17, 2.9 * k);
    let word = word
        .add(
            &[
                (at.0 - 6.0 * k, at.1 + 7.0 * k),
                (at.0 + 62.0 * k, at.1 + 1.0 * k),
            ],
            1.8 * k,
        )
        .shape();
    p.flat(&word, WHITE);
}

/// the big letters, traced over a real one
fn ambrosias_name(p: &mut Paper, at: Point, k: f32) {
    let place = |x: f32, y: f32| (at.0 + x * k, at.1 + y * k);
    let climb = 0.165;
    let first = word("a", 0.0, 17.0 * k, |u, v| {
        place(40.0 + u * 176.0, 250.0 - v * 176.0 - u * 176.0 * climb)
    });
    let mut all = first;
    let second = word("mBROsías", 0.2, 12.5 * k, |u, v| {
        let (x, y) = (166.0 + u * 114.0, v * 112.0);
        place(x, 218.0 - y - (x - 160.0) * climb * 1.05)
    });
    let line = [
        place(168.0, 252.0),
        place(420.0, 206.0),
        place(690.0, 158.0),
    ];
    let third = word("TiRma", 0.26, 17.0 * k, |u, v| {
        let (x, y) = (206.0 + u * 152.0 + v * 26.0, v * 152.0);
        place(x, 446.0 - y - (x - 200.0) * climb * 1.05)
    });
    all.0.extend(second.0);
    all.0.extend(third.0);
    let all = all.add(&line, 8.0 * k).shape();
    let cream = |x: f32, y: f32| {
        let t = smooth(((x - at.0) / k - 40.0) / 330.0);
        let sheen = 0.94 + 0.08 * ((x * 0.6 + y) * 0.02 / k).sin();
        vec3(204.0, 162.0, 66.0).lerp(vec3(250.0, 244.0, 208.0), t) * sheen
    };
    p.blur(
        &|x, y| all(x - 6.0 * k, y - 9.0 * k) - 20.0 * k,
        16.0 * k,
        |_, _| (vec3(30.0, 0.0, 36.0), 0.6),
    );
    p.fill(&|x, y| all(x, y) - 21.0 * k, |x, y| cream(x, y) * 0.97);
    p.flat(&|x, y| all(x, y) - 15.0 * k, 0x00401C14);
    p.fill(&|x, y| all(x, y) - 4.0 * k, |_, _| vec3(116.0, 60.0, 34.0));
    p.fill(&all, cream);
}

/// the cut of the wafer: chocolate, and cream between thin biscuits
fn wafer(p: &mut Paper, corners: [Point; 4], salt: i32) {
    let [a, b, c, d] = corners;
    let shape = area(corners.to_vec());
    p.fill(&|x, y| shape(x, y) - 7.0, |x, y| {
        vec3(74.0, 36.0, 22.0) * (0.8 + noise(x * 0.09, y * 0.09, salt) * 0.5)
    });
    p.fill(&shape, |x, y| {
        let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let (top, low) = (a.1 + (b.1 - a.1) * t, d.1 + (c.1 - d.1) * t);
        let v = (y - top) / (low - top) + (noise(x * 0.07, y * 0.02, salt + 1) - 0.5) * 0.03;
        let part = (v * 5.0).rem_euclid(1.0);
        let crumb = 0.82 + noise(x * 0.45, y * 0.45, salt + 2) * 0.36;
        if part < 0.6 {
            // the cream comes out a bit
            vec3(246.0, 236.0, 208.0) * (0.78 + 0.26 * (part / 0.6 * std::f32::consts::PI).sin())
        } else {
            vec3(172.0, 112.0, 58.0) * crumb
        }
    });
}

/// the box of fourteen, 760 by 400
pub fn ambrosias() -> Label {
    let mut p = Paper::new(760.0, 400.0, 0.62);
    p.fill(
        &|x, y| ((x - 380.0).abs() - 380.0).max((y - 200.0).abs() - 200.0),
        |x, y| {
            let light = 1.0 - ((x - 180.0).hypot(y - 60.0) / 780.0).min(1.0);
            vec3(74.0, 10.0, 88.0).lerp(vec3(142.0, 28.0, 150.0), light)
        },
    );
    ambrosias_name(&mut p, (14.0, 10.0), 0.72);
    p.flat(
        &area(vec![
            (96.0, 20.0),
            (216.0, 14.0),
            (218.0, 60.0),
            (98.0, 66.0),
        ]),
        NAVY,
    );
    tirma_name(&mut p, (112.0, 50.0), 1.25);
    p.fill(&egg(42.0, 40.0, 30.0, 30.0, 0.0), |x, _| {
        vec3(70.0, 190.0, 240.0).lerp(vec3(20.0, 110.0, 200.0), x / 72.0)
    });
    p.flat(
        &row("14", (27.0, 52.0), 24.0, 0.1, 0.2, 0.2, 3.2).shape(),
        WHITE,
    );
    // one of them, open
    let wrap = area(vec![
        (655.0, 20.0),
        (738.0, 14.0),
        (748.0, 190.0),
        (590.0, 206.0),
        (578.0, 190.0),
    ]);
    p.blur(&|x, y| wrap(x - 8.0, y - 10.0), 26.0, |_, _| {
        (vec3(24.0, 0.0, 30.0), 0.6)
    });
    p.fill(&wrap, |x, y| {
        let t = ((x - 580.0) / 170.0 + (y - 20.0) / 600.0).clamp(0.0, 1.0);
        vec3(150.0, 40.0, 160.0).lerp(vec3(62.0, 10.0, 84.0), t)
            * (0.85 + noise(x * 0.05, y * 0.02, 560) * 0.35)
    });
    p.flat(
        &area(vec![
            (672.0, 116.0),
            (726.0, 110.0),
            (730.0, 142.0),
            (672.0, 150.0),
        ]),
        NAVY,
    );
    tirma_name(&mut p, (680.0, 140.0), 0.7);
    let top = blob(&[
        (588.0, 200.0),
        (640.0, 196.0),
        (700.0, 190.0),
        (748.0, 190.0),
        (742.0, 224.0),
        (690.0, 230.0),
        (630.0, 236.0),
        (578.0, 240.0),
    ]);
    p.fill(&top, |x, y| {
        vec3(58.0, 26.0, 16.0).lerp(
            vec3(150.0, 86.0, 52.0),
            smooth(0.5 + 0.5 * (x * 0.1 + (y * 0.12).sin() * 2.0).sin()) * 0.75,
        )
    });
    wafer(
        &mut p,
        [
            (582.0, 240.0),
            (738.0, 224.0),
            (726.0, 330.0),
            (590.0, 338.0),
        ],
        561,
    );
    for (i, line) in ["RELLENAS", "CUBIERTAS DE", "CHOCOLATE", "CON LECHE"]
        .into_iter()
        .enumerate()
    {
        let at = (582.0 + i as f32 * 2.0, 352.0 + i as f32 * 13.0);
        p.flat(&row(line, at, 9.5, 0.0, 0.1, 0.26, 1.0).shape(), 0x00E8D8E8);
    }
    // cardboard: soft light, a worn edge and a fold
    p.each(|x, y, color, _| {
        let edge = x.min(760.0 - x).min(y).min(400.0 - y);
        let worn =
            (1.0 - edge / 5.0).clamp(0.0, 1.0) * (0.35 + noise(x * 0.08, y * 0.08, 562) * 0.5);
        *color = color.lerp(vec3(236.0, 214.0, 236.0), worn) * (1.05 - y / 400.0 * 0.22);
        let glare = (-((x * 0.8 + y - 330.0) / 70.0).powi(2)).exp() * 0.13;
        *color = color.lerp(vec3(255.0, 255.0, 255.0), glare);
    });
    p.finish(0.13)
}

/// one bar with a bite, 760 by 200
pub fn ambrosia() -> Label {
    let mut p = Paper::new(760.0, 200.0, 0.8);
    // the chocolate goes out of the paper
    let bar = area(vec![
        (500.0, 40.0),
        (668.0, 42.0),
        (676.0, 60.0),
        (664.0, 80.0),
        (676.0, 104.0),
        (662.0, 128.0),
        (672.0, 158.0),
        (500.0, 162.0),
    ]);
    p.fill(&bar, |x, y| {
        let wave = 0.5 + 0.5 * ((x - y * 0.5) * 0.12 + noise(x * 0.03, y * 0.03, 570) * 5.0).sin();
        vec3(62.0, 28.0, 18.0).lerp(vec3(152.0, 88.0, 54.0), smooth(wave) * (0.95 - y / 260.0))
    });
    wafer(
        &mut p,
        [(664.0, 50.0), (726.0, 58.0), (722.0, 146.0), (664.0, 152.0)],
        571,
    );
    let mut paper: Vec<Point> = vec![(64.0, 24.0), (300.0, 20.0), (540.0, 22.0)];
    // torn by someone in a hurry
    for i in 0..15 {
        paper.push((540.0 + salted(i, 572) * 34.0 - 10.0, 24.0 + i as f32 * 11.0));
    }
    paper.extend([(300.0, 184.0), (64.0, 180.0)]);
    for i in 0..19 {
        paper.push((8.0 + (i % 2) as f32 * 7.0, 178.0 - i as f32 * 8.4));
    }
    let paper = area(paper);
    p.blur(&|x, y| paper(x - 7.0, y - 4.0), 14.0, |_, _| {
        (vec3(24.0, 6.0, 10.0), 0.5)
    });
    p.fill(&paper, |x, _| {
        if x < 62.0 {
            vec3(196.0, 176.0, 204.0)
        } else {
            vec3(124.0, 24.0, 136.0)
        }
    });
    ambrosias_name(&mut p, (130.0, 8.0), 0.39);
    p.flat(
        &area(vec![
            (424.0, 66.0),
            (518.0, 60.0),
            (520.0, 98.0),
            (426.0, 102.0),
        ]),
        NAVY,
    );
    tirma_name(&mut p, (434.0, 90.0), 1.05);
    p.relief(
        |x, y| {
            if x < 62.0 {
                return (x * 0.7).sin() * 1.2;
            }
            let v = (y - 100.0) / 84.0;
            if x > 575.0 {
                return (1.0 - v * v).max(0.0) * 24.0 + noise(x * 0.06, y * 0.06, 573) * 5.0;
            }
            let pull = (-(x - 62.0) / 70.0).exp() + (-(560.0 - x) / 50.0).exp() * 0.8;
            (1.0 - v.powi(4)).max(0.0) * 30.0
                + noise(x * 0.012, y * 0.09, 574) * (6.0 + pull * 26.0)
        },
        0.75,
    );
    p.finish(0.045)
}

/// the dinosaur of the shop, traced over a real sign, 1200 by 1220
pub fn dino() -> Label {
    let mut p = Paper::new(1180.0, 1200.0, 0.5);
    let (green, yellow) = (0x003E7C5A, 0x00F6CC74);
    let line = 13.0;
    let lines = |p: &mut Paper, all: &[&[Point]], thick: f32| {
        let strokes = all
            .iter()
            .fold(Strokes::default(), |sum, one| sum.add(one, thick));
        p.flat(&strokes.shape(), INK);
    };
    p.drawn(
        &blob(&[
            (862.0, 735.0),
            (905.0, 748.0),
            (924.0, 795.0),
            (914.0, 860.0),
            (890.0, 920.0),
            (872.0, 974.0),
            (930.0, 972.0),
            (1000.0, 985.0),
            (1040.0, 1010.0),
            (1040.0, 1038.0),
            (1010.0, 1047.0),
            (960.0, 1045.0),
            (880.0, 1035.0),
            (800.0, 1018.0),
            (740.0, 1012.0),
            (722.0, 985.0),
            (735.0, 955.0),
            (790.0, 910.0),
            (830.0, 860.0),
            (850.0, 800.0),
        ]),
        line,
        green,
    );
    p.drawn(
        &blob(&[
            (800.0, 480.0),
            (860.0, 490.0),
            (906.0, 518.0),
            (950.0, 476.0),
            (1000.0, 450.0),
            (1006.0, 420.0),
            (1034.0, 398.0),
            (1070.0, 378.0),
            (1083.0, 394.0),
            (1074.0, 424.0),
            (1108.0, 426.0),
            (1130.0, 444.0),
            (1116.0, 461.0),
            (1126.0, 484.0),
            (1096.0, 493.0),
            (1080.0, 498.0),
            (1078.0, 518.0),
            (1040.0, 524.0),
            (1010.0, 570.0),
            (980.0, 600.0),
            (920.0, 605.0),
            (865.0, 592.0),
            (820.0, 560.0),
        ]),
        line,
        green,
    );
    lines(
        &mut p,
        &[
            &[(906.0, 518.0), (896.0, 536.0)],
            &[(1074.0, 424.0), (1070.0, 440.0)],
            &[(1116.0, 461.0), (1094.0, 460.0)],
            &[(1096.0, 493.0), (1078.0, 484.0)],
        ],
        5.0,
    );
    p.drawn(
        &blob(&[
            (700.0, 440.0),
            (730.0, 405.0),
            (800.0, 425.0),
            (826.0, 470.0),
            (846.0, 550.0),
            (860.0, 620.0),
            (858.0, 720.0),
            (840.0, 800.0),
            (800.0, 880.0),
            (740.0, 940.0),
            (660.0, 992.0),
            (600.0, 1018.0),
            (530.0, 1045.0),
            (440.0, 1052.0),
            (330.0, 1055.0),
            (250.0, 1035.0),
            (180.0, 985.0),
            (145.0, 910.0),
            (138.0, 830.0),
            (150.0, 750.0),
            (166.0, 700.0),
            (130.0, 703.0),
            (90.0, 735.0),
            (54.0, 750.0),
            (72.0, 718.0),
            (110.0, 670.0),
            (150.0, 612.0),
            (190.0, 590.0),
            (228.0, 600.0),
            (240.0, 640.0),
            (240.0, 720.0),
            (245.0, 800.0),
            (260.0, 862.0),
            (290.0, 893.0),
            (318.0, 870.0),
            (340.0, 800.0),
            (365.0, 730.0),
            (400.0, 660.0),
            (460.0, 590.0),
            (530.0, 540.0),
            (600.0, 495.0),
        ]),
        line,
        green,
    );
    p.drawn(
        &blob(&[
            (805.0, 548.0),
            (838.0, 568.0),
            (854.0, 640.0),
            (851.0, 720.0),
            (833.0, 800.0),
            (788.0, 870.0),
            (720.0, 930.0),
            (650.0, 982.0),
            (604.0, 1006.0),
            (612.0, 940.0),
            (626.0, 870.0),
            (622.0, 810.0),
            (650.0, 770.0),
            (698.0, 712.0),
            (700.0, 662.0),
            (725.0, 615.0),
            (765.0, 570.0),
        ]),
        9.0,
        yellow,
    );
    // the leg in front
    p.flat(
        &blob(&[
            (470.0, 822.0),
            (500.0, 797.0),
            (555.0, 785.0),
            (600.0, 796.0),
            (620.0, 840.0),
            (623.0, 900.0),
            (603.0, 980.0),
            (574.0, 1076.0),
            (640.0, 1068.0),
            (705.0, 1077.0),
            (750.0, 1096.0),
            (784.0, 1130.0),
            (780.0, 1154.0),
            (740.0, 1165.0),
            (640.0, 1157.0),
            (540.0, 1159.0),
            (480.0, 1168.0),
            (453.0, 1144.0),
            (446.0, 1090.0),
            (449.0, 1040.0),
            (466.0, 985.0),
            (440.0, 900.0),
        ]),
        green,
    );
    lines(
        &mut p,
        &[&[
            (470.0, 822.0),
            (500.0, 795.0),
            (555.0, 783.0),
            (600.0, 795.0),
            (622.0, 840.0),
            (625.0, 900.0),
            (605.0, 980.0),
            (573.0, 1078.0),
        ]],
        8.0,
    );
    lines(
        &mut p,
        &[
            &[
                (573.0, 1076.0),
                (640.0, 1066.0),
                (705.0, 1075.0),
                (752.0, 1096.0),
                (786.0, 1130.0),
                (781.0, 1156.0),
                (740.0, 1168.0),
                (640.0, 1160.0),
                (540.0, 1162.0),
                (480.0, 1171.0),
                (451.0, 1146.0),
                (443.0, 1090.0),
                (447.0, 1040.0),
                (464.0, 985.0),
                (482.0, 940.0),
                (510.0, 898.0),
            ],
            &[(458.0, 1000.0), (432.0, 978.0), (418.0, 935.0)],
            &[(752.0, 1096.0), (715.0, 1092.0)],
        ],
        7.0,
    );
    // the arm in front
    p.flat(
        &blob(&[
            (602.0, 620.0),
            (680.0, 620.0),
            (704.0, 704.0),
            (745.0, 764.0),
            (800.0, 787.0),
            (808.0, 802.0),
            (795.0, 815.0),
            (800.0, 832.0),
            (782.0, 850.0),
            (778.0, 870.0),
            (750.0, 884.0),
            (715.0, 882.0),
            (685.0, 855.0),
            (664.0, 812.0),
            (650.0, 775.0),
            (620.0, 730.0),
        ]),
        green,
    );
    lines(
        &mut p,
        &[
            &[
                (676.0, 606.0),
                (688.0, 660.0),
                (709.0, 718.0),
                (750.0, 768.0),
                (803.0, 788.0),
                (809.0, 802.0),
                (795.0, 815.0),
                (801.0, 832.0),
                (781.0, 850.0),
                (779.0, 872.0),
                (750.0, 886.0),
                (715.0, 884.0),
                (685.0, 855.0),
                (664.0, 812.0),
                (654.0, 775.0),
            ],
            &[
                (585.0, 658.0),
                (601.0, 662.0),
                (611.0, 712.0),
                (634.0, 786.0),
            ],
        ],
        6.5,
    );
    for (x, y, wide, high) in [
        (630.0, 535.0, 34.0, 43.0),
        (532.0, 593.0, 31.0, 38.0),
        (590.0, 607.0, 18.0, 28.0),
        (479.0, 627.0, 14.0, 19.0),
        (541.0, 655.0, 14.0, 20.0),
        (480.0, 686.0, 24.0, 31.0),
        (410.0, 745.0, 30.0, 40.0),
        (502.0, 760.0, 19.0, 26.0),
        (403.0, 832.0, 29.0, 39.0),
        (545.0, 842.0, 23.0, 29.0),
    ] {
        p.flat(&egg(x, y, wide, high, 0.5), yellow);
    }
    // the head
    p.drawn(
        &blob(&[
            (742.0, 290.0),
            (790.0, 290.0),
            (814.0, 345.0),
            (812.0, 420.0),
            (770.0, 432.0),
            (728.0, 408.0),
            (722.0, 385.0),
            (748.0, 345.0),
        ]),
        line,
        green,
    );
    p.drawn(
        &blob(&[
            (805.0, 232.0),
            (860.0, 262.0),
            (915.0, 288.0),
            (970.0, 296.0),
            (1010.0, 288.0),
            (985.0, 330.0),
            (945.0, 350.0),
            (930.0, 380.0),
            (890.0, 380.0),
            (850.0, 330.0),
            (822.0, 270.0),
        ]),
        9.0,
        0x00201820,
    );
    p.drawn(
        &blob(&[
            (838.0, 290.0),
            (880.0, 287.0),
            (915.0, 300.0),
            (940.0, 340.0),
            (946.0, 390.0),
            (930.0, 420.0),
            (906.0, 415.0),
            (888.0, 370.0),
            (865.0, 332.0),
        ]),
        7.0,
        0x00D0302C,
    );
    lines(
        &mut p,
        &[&[(876.0, 300.0), (900.0, 322.0), (912.0, 345.0)]],
        3.0,
    );
    p.flat(&egg(948.0, 328.0, 6.0, 17.0, 0.0), yellow);
    p.drawn(
        &blob(&[
            (735.0, 205.0),
            (725.0, 150.0),
            (736.0, 108.0),
            (768.0, 84.0),
            (805.0, 94.0),
            (845.0, 86.0),
            (880.0, 86.0),
            (904.0, 120.0),
            (906.0, 170.0),
            (860.0, 215.0),
            (800.0, 230.0),
            (764.0, 240.0),
        ]),
        line,
        green,
    );
    p.flat(
        &area(vec![
            (722.0, 118.0),
            (738.0, 82.0),
            (752.0, 84.0),
            (764.0, 66.0),
            (776.0, 76.0),
            (788.0, 60.0),
            (800.0, 72.0),
            (820.0, 66.0),
            (822.0, 82.0),
            (790.0, 86.0),
            (752.0, 100.0),
        ]),
        INK,
    );
    p.drawn(
        &blob(&[
            (745.0, 222.0),
            (768.0, 197.0),
            (815.0, 205.0),
            (862.0, 208.0),
            (905.0, 186.0),
            (970.0, 184.0),
            (1040.0, 183.0),
            (1070.0, 206.0),
            (1064.0, 250.0),
            (1030.0, 284.0),
            (970.0, 299.0),
            (912.0, 291.0),
            (862.0, 266.0),
            (822.0, 234.0),
            (806.0, 230.0),
            (818.0, 262.0),
            (838.0, 304.0),
            (866.0, 346.0),
            (882.0, 368.0),
            (868.0, 372.0),
            (838.0, 350.0),
            (800.0, 312.0),
            (762.0, 274.0),
            (744.0, 248.0),
        ]),
        9.0,
        yellow,
    );
    lines(
        &mut p,
        &[&[(796.0, 240.0), (802.0, 226.0), (818.0, 223.0)]],
        4.0,
    );
    p.drawn(&egg(822.0, 164.0, 34.0, 46.0, -0.25), 9.0, WHITE);
    p.drawn(&egg(874.0, 144.0, 33.0, 42.0, -0.2), 9.0, WHITE);
    for (x, y) in [(838.0, 186.0), (883.0, 163.0)] {
        p.flat(&egg(x, y, 16.0, 22.0, 0.0), INK);
        p.flat(&egg(x, y - 1.0, 7.0, 11.0, 0.0), WHITE);
        p.flat(&egg(x + 1.0, y + 1.0, 3.0, 5.0, 0.0), INK);
    }
    p.flat(&egg(1013.0, 215.0, 20.0, 14.0, -0.4), INK);
    p.flat(&egg(1017.0, 211.0, 7.0, 5.0, -0.4), yellow);
    // his collar
    p.drawn(
        &area(vec![
            (728.0, 366.0),
            (768.0, 372.0),
            (764.0, 414.0),
            (726.0, 402.0),
        ]),
        7.0,
        0x00344C70,
    );
    let buckle = Strokes::default()
        .add(&[(786.0, 374.0), (780.0, 430.0)], 10.0)
        .add(
            &[
                (786.0, 374.0),
                (812.0, 374.0),
                (823.0, 396.0),
                (812.0, 422.0),
                (780.0, 430.0),
            ],
            10.0,
        )
        .shape();
    p.drawn(&buckle, 9.0, yellow);
    // painted metal that has been years under the sun
    p.each(|x, y, color, _| {
        let old = noise(x * 0.01, y * 0.006, 580) * 0.18 + noise(x * 0.09, y * 0.03, 581) * 0.08;
        *color = *color * (1.08 - old - y / 1200.0 * 0.12);
    });
    p.finish(1.0)
}

/// the name of the shop in heavy letters, 1180 by 250
pub fn hiperdino() -> Label {
    let mut p = Paper::new(1180.0, 260.0, 0.6);
    let name = row("HiperDino", (42.0, 188.0), 146.0, 0.0, 0.0, 0.4, 19.5).shape();
    p.flat(&|x, y| name(x - 6.0, y - 7.0) - 3.0, 0x00142C20);
    p.fill(&name, |x, y| {
        vec3(26.0, 112.0, 70.0)
            * (1.08 - y / 260.0 * 0.25 + (noise(x * 0.02, y * 0.02, 582) - 0.5) * 0.12)
    });
    p.finish(1.0)
}
