use crate::camera::View;
use crate::color::split;
use crate::ground;
use crate::mood::Mood;
use crate::palette::Palette;
use crate::random::{self, noise, salted2};
use crate::sky;
use crate::surface;
use crate::triangles::{GLASS, GLOW, GROUND, KIND, PAINT, SKY, STATIC, Screen, bend};
use crate::vec3::{Vec3, vec3};
use std::sync::Mutex;

/// distance where the fog starts to win, in meters
const FOG: f32 = 58.0;
/// how high the fog goes, in meters, tall things come out of it
const FOG_HEIGHT: f32 = 26.0;

/// light that arrives at a surface that doesn't look at the lamp, from 0 to 1
const SOFT: f32 = 0.3;
/// how much light the moon gives, from 0 to 1
const MOONLIGHT: f32 = 0.34;

/// more cores than this don't help, starting them takes longer
const MAX_CORES: usize = 8;
/// rows that a core takes each time. The sky is faster than the ground, so who ends takes more
const ROWS: usize = 6;

/// something that lights what is around it
#[derive(Clone, Copy)]
pub struct Light {
    pub at: Vec3,
    /// 1 is a normal lamp, each channel on its own
    pub color: Vec3,
    /// it lights nothing further than this, in meters
    pub reach: f32,
    /// where it points and how narrow it is, from 0 (half a sphere) to 1 (a line)
    pub beam: Option<(Vec3, f32)>,
    /// how much of it stays in the fog, 0 is nothing
    pub haze: f32,
}

impl Light {
    /// how much light arrives at a surface, from 0 to 1, normal says where it looks
    fn on(&self, point: Vec3, normal: Vec3) -> f32 {
        let gap = point - self.at;
        let far = gap.dot(gap) / (self.reach * self.reach);
        if far >= 1.0 {
            return 0.0;
        }
        let to_lamp = -gap.normalized();
        // no side is completely black, there is always some light from the rest of the world
        let facing = SOFT + (1.0 - SOFT) * normal.dot(to_lamp).max(0.0);
        let power = (1.0 - far) * (1.0 - far) * facing;
        match self.beam {
            None => power,
            Some((direction, narrow)) => {
                let aim = -to_lamp.dot(direction);
                power * ((aim - narrow) / (1.0 - narrow)).clamp(0.0, 1.0).sqrt()
            }
        }
    }
}

/// light a finished screen, add the fog and turn it into the colors of the palette
pub fn resolve(
    screen: &Screen,
    view: &View,
    lights: &[Light],
    mood: &Mood,
    palette: &Palette,
    (time, pulse): (f32, f32),
    pixels: &mut [u32],
) {
    let (column, row, first) = screen.rays(view);
    let moon = sky::moon_direction(mood.strange);

    // the shine of the lamps inside the fog, in pixels of the screen
    let shines: Vec<(Vec3, f32, f32, Vec3)> = lights
        .iter()
        .filter(|light| light.haze > 0.0)
        .filter_map(|light| {
            let mut gap = light.at - view.eye;
            gap.y += bend(gap, view.bend);
            let seen = view.basis.undo(gap);
            if seen.z < 0.2 {
                return None;
            }
            let on_screen = Vec3 {
                x: screen.width as f32 / 2.0 + seen.x / seen.z * screen.focal,
                y: screen.height as f32 / 2.0 - seen.y / seen.z * screen.focal,
                z: 1.0 / seen.z,
            };
            let size = screen.focal * light.haze / seen.z + 2.0;
            let fade = (-(seen.z / FOG / 1.6).powi(2)).exp();
            Some((on_screen, size, fade, light.color * 110.0))
        })
        .collect();

    // the rows don't depend on each other, so each core takes some of them until there are no more
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get().min(MAX_CORES));
    let seed = random::seed();
    let paint = |start: usize, pixels: &mut [u32]| {
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let i = start * screen.width + i;
            let (x, y) = (i % screen.width, i / screen.width);
            let ray = first + column * x as f32 + row * y as f32;
            let packed = screen.color[i];
            let kind = packed & KIND;

            let mut color = if kind == SKY {
                sky::color(ray, mood, time, pulse)
            } else {
                let ahead = 1.0 / screen.closeness[i];
                let mut point = view.eye + ray * ahead;
                // the lamps are where they were before the world was bent
                point.y -= bend(ray * ahead, view.bend);
                let pixel = ahead / screen.focal;
                let mut normal = screen.normal[i].normalized();
                if normal.dot(ray) > 0.0 {
                    normal = -normal;
                }

                let lit = if kind == GLOW {
                    split(packed)
                } else if kind == STATIC {
                    // another dot of noise in each moment, and dark bands that go down
                    let moment = (time * 24.0) as i32;
                    let dot = salted2(x as i32, y as i32 + moment * 977, 302);
                    let band = ((point.y * 9.0 + time * 1.7).sin() * 0.5 + 0.5).powi(3);
                    split(packed) * (0.12 + dot * dot * (1.1 - band * 0.6))
                } else {
                    let ground = kind == GROUND;
                    let wet = if ground {
                        ground::wetness(point.x, point.z)
                    } else {
                        0.0
                    };
                    let base = if ground {
                        ground::color(point, pixel, mood.strange) * (1.0 - wet * 0.55)
                    } else {
                        split(packed) * surface::shade(packed, point, normal, pixel)
                    };
                    // more light comes from above, and a bit from the moon
                    let above = mood.ambient * (0.8 + 0.3 * normal.y);
                    let from_moon = mood.moon * (normal.dot(moon).max(0.0) * MOONLIGHT / 255.0);
                    let mut shine = Vec3::default();
                    let light = lights.iter().fold(above + from_moon, |sum, light| {
                        // a flat road seen from a low lamp would be black
                        let toward = if ground { light.at - point } else { normal };
                        let power =
                            light.on(point, if ground { toward.normalized() } else { normal });
                        if kind == PAINT && power > 0.0 {
                            let half = (light.at - point).normalized() - ray.normalized();
                            let glare = normal.dot(half.normalized()).max(0.0).powi(24);
                            shine += light.color * (glare * power * 90.0);
                        }
                        sum + light.color * power
                    });
                    let mut lit = base.times(light) + shine;

                    if kind == GLASS || kind == PAINT {
                        // the sky bounces on it, more when seen from one side
                        let ray = ray.normalized();
                        let along = 1.0 + ray.dot(normal);
                        let bounced = ray - normal * (2.0 * ray.dot(normal));
                        let amount = 0.12 + 0.75 * along * along * along;
                        let amount = if kind == GLASS { amount } else { amount * 0.35 };
                        lit = lit.lerp(sky::color(bounced, mood, time, pulse), amount.min(0.9));
                    }
                    if wet > 0.0 {
                        // small waves, they can't be seen far away
                        let calm = 0.05 * (1.0 - pixel * 6.0).max(0.0);
                        let wave = |salt| {
                            noise(point.x * 2.2 + time * 0.4, point.z * 2.2 + time * 0.3, salt)
                                - 0.5
                        };
                        let ray = ray.normalized();
                        let along = 1.0 - ray.y.abs();
                        let bounced = vec3(
                            ray.x + wave(36) * calm,
                            ray.y.abs() + 0.01,
                            ray.z + wave(37) * calm,
                        );
                        let amount = wet * (0.2 + 0.65 * along * along * along);
                        lit = lit.lerp(sky::color(bounced, mood, time, pulse), amount);
                        // a lamp in front is a long line of light on the water
                        for light in lights {
                            let gap = light.at - point;
                            let glare = gap.normalized().dot(bounced.normalized()).max(0.0);
                            let near = (1.0 - gap.length() / (light.reach * 2.0)).max(0.0);
                            if light.beam.is_none() {
                                lit += light.color * (glare.powi(60) * near * wet * 150.0);
                            }
                        }
                    }
                    lit
                };

                let distance = ahead * ray.length();
                let above = (point.y - view.eye.y).max(0.0);
                let thick = distance / FOG * (-above / FOG_HEIGHT).exp();
                let fog = 1.0 - (-thick * thick).exp();
                // behind the fog there is sky, a limit here would cut the moon with a line
                let behind = sky::color(ray, mood, time, pulse);
                lit.lerp(behind, fog)
            };

            for (at, size, fade, shine) in &shines {
                let (dx, dy) = ((x as f32 - at.x) / size, (y as f32 - at.y) / size);
                let near = 1.0 - (dx * dx + dy * dy);
                if near > 0.0 {
                    // things in front of the lamp hide most of its shine
                    let hidden = if screen.closeness[i] > at.z * 1.15 {
                        0.25
                    } else {
                        1.0
                    };
                    color += *shine * (near * near * near * fade * hidden);
                }
            }

            *pixel = palette.pick(color, x, y);
        }
    };
    let left = Mutex::new(pixels.chunks_mut(ROWS * screen.width).enumerate());
    let work = || {
        random::set_seed(seed);
        loop {
            let next = left.lock().unwrap().next();
            let Some((part, pixels)) = next else { break };
            paint(part * ROWS, pixels);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(work);
        }
    });
}
