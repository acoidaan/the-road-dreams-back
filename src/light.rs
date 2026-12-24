use crate::camera::View;
use crate::color::split;
use crate::crew;
use crate::ground::Strip;
use crate::mood::Mood;
use crate::palette::Palette;
use crate::random::{self, noise, salted2};
use crate::sky::{self, Sky};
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

/// rows that a core takes each time. The sky is faster than the ground, so who ends takes more
const ROWS: usize = 6;
/// most of the sky is looked at once every so many pixels, the ones between are a mix
const SOFT_SKY: usize = 3;
/// less fog than this can't be seen, and more than this hides everything
const NO_FOG: f32 = 0.004;
const ALL_FOG: f32 = 0.995;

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
    /// how much light arrives at a surface, from 0 to 1, normal says where it looks. Without it
    /// the surface looks at the lamp
    fn on(&self, point: Vec3, normal: Option<Vec3>) -> f32 {
        let gap = point - self.at;
        let far = gap.dot(gap) / (self.reach * self.reach);
        if far >= 1.0 {
            return 0.0;
        }
        let to_lamp = -gap.normalized();
        // no side is completely black, there is always some light from the rest of the world
        let facing = normal.map_or(1.0, |normal| normal.dot(to_lamp).max(0.0));
        let facing = SOFT + (1.0 - SOFT) * facing;
        let power = (1.0 - far) * (1.0 - far) * facing;
        match self.beam {
            None => power,
            Some((direction, narrow)) => {
                let aim = -to_lamp.dot(direction);
                if aim <= narrow {
                    return 0.0;
                }
                power * ((aim - narrow) / (1.0 - narrow)).min(1.0).sqrt()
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
    let sky = Sky::new(mood, time, pulse);
    let strip = Strip::new(view.eye.z);
    // most lamps are behind you, or light something that is
    let seen = |light: &&Light, reach: f32| screen.sees(view, light.at, light.reach * reach);
    let near: Vec<Light> = lights
        .iter()
        .filter(|one| seen(one, 1.0))
        .copied()
        .collect();
    // the water shows the ones that are further
    let on_water = |one: &&Light| one.beam.is_none() && seen(one, 2.0);
    let far: Vec<Light> = lights.iter().filter(on_water).copied().collect();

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
    let seed = random::seed();
    let paint = |start: usize, pixels: &mut [u32]| {
        let across = screen.width / SOFT_SKY + 2;
        let soft: Vec<(Vec3, f32)> = (0..across * (ROWS / SOFT_SKY + 1))
            .map(|i| {
                let (x, y) = (i % across * SOFT_SKY, start + i / across * SOFT_SKY);
                let ray = (first + column * x as f32 + row * y as f32).normalized();
                // under the horizon it is the one that the water shows
                sky.soft(vec3(ray.x, ray.y.abs(), ray.z))
            })
            .collect();
        let soft = |x: usize, y: usize| {
            let i = (y - start) / SOFT_SKY * across + x / SOFT_SKY;
            let part = |k: usize| (k % SOFT_SKY) as f32 / SOFT_SKY as f32;
            let mix = |(a, seen_a): (Vec3, f32), (b, seen_b): (Vec3, f32), t: f32| {
                (a.lerp(b, t), seen_a + (seen_b - seen_a) * t)
            };
            let up = mix(soft[i], soft[i + 1], part(x));
            let down = mix(soft[i + across], soft[i + across + 1], part(x));
            mix(up, down, part(y - start))
        };
        // only the lamps whose shine gets to these rows
        let (top, bottom) = (start as f32, (start + ROWS) as f32);
        let near_rows = |shine: &&(Vec3, f32, f32, Vec3)| {
            shine.0.y + shine.1 > top && shine.0.y - shine.1 < bottom
        };
        let shines: Vec<_> = shines.iter().filter(near_rows).collect();
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let i = start * screen.width + i;
            let (x, y) = (i % screen.width, i / screen.width);
            let ray = first + column * x as f32 + row * y as f32;
            let long = ray.length();
            let toward = ray * (1.0 / long);
            let behind = || sky.with(toward, || soft(x, y));
            let packed = screen.color[i];
            let kind = packed & KIND;

            let mut color = if kind == SKY {
                behind()
            } else {
                let ahead = 1.0 / screen.closeness[i];
                let mut point = view.eye + ray * ahead;
                // the lamps are where they were before the world was bent
                point.y -= bend(ray * ahead, view.bend);
                let distance = ahead * long;
                let above = (point.y - view.eye.y).max(0.0);
                let mut thick = distance / FOG;
                if above > 0.0 {
                    thick *= (-above / FOG_HEIGHT).exp();
                }
                let fog = 1.0 - (-thick * thick).exp();
                let pixel = ahead / screen.focal;
                let mut normal = screen.normal[i].normalized();
                if normal.dot(ray) > 0.0 {
                    normal = -normal;
                }

                let lit = if fog > ALL_FOG {
                    Vec3::default()
                } else if kind == GLOW {
                    split(packed)
                } else if kind == STATIC {
                    // another dot of noise in each moment, and dark bands that go down
                    let moment = (time * 24.0) as i32;
                    let dot = salted2(x as i32, y as i32 + moment * 977, 302);
                    let band = ((point.y * 9.0 + time * 1.7).sin() * 0.5 + 0.5).powi(3);
                    split(packed) * (0.12 + dot * dot * (1.1 - band * 0.6))
                } else {
                    let ground = kind == GROUND;
                    let (base, wet) = if ground {
                        let (base, wet) = strip.look(point, pixel, mood.strange);
                        (base * (1.0 - wet * 0.55), wet)
                    } else {
                        let shade = surface::shade(packed, point, normal, pixel);
                        (split(packed) * shade, 0.0)
                    };
                    // more light comes from above, and a bit from the moon
                    let above = mood.ambient * (0.8 + 0.3 * normal.y);
                    let from_moon = mood.moon * (normal.dot(moon).max(0.0) * MOONLIGHT / 255.0);
                    let mut shine = Vec3::default();
                    let light = near.iter().fold(above + from_moon, |sum, light| {
                        // a flat road seen from a low lamp would be black
                        let power = light.on(point, (!ground).then_some(normal));
                        if kind == PAINT && power > 0.0 {
                            let half = (light.at - point).normalized() - toward;
                            let glare = normal.dot(half.normalized()).max(0.0).powi(24);
                            shine += light.color * (glare * power * 90.0);
                        }
                        sum + light.color * power
                    });
                    let mut lit = base.times(light) + shine;

                    if kind == GLASS || kind == PAINT {
                        // the sky bounces on it, more when seen from one side
                        let along = 1.0 + toward.dot(normal);
                        let bounced = toward - normal * (2.0 * toward.dot(normal));
                        let amount = 0.12 + 0.75 * along * along * along;
                        let amount = if kind == GLASS { amount } else { amount * 0.35 };
                        lit = lit.lerp(sky.color(bounced), amount.min(0.9));
                    }
                    if wet > 0.0 {
                        // small waves, they can't be seen far away
                        let calm = 0.05 * (1.0 - pixel * 6.0).max(0.0);
                        let wave = |salt| {
                            noise(point.x * 2.2 + time * 0.4, point.z * 2.2 + time * 0.3, salt)
                                - 0.5
                        };
                        let along = 1.0 - toward.y.abs();
                        let mut bounced = vec3(toward.x, toward.y.abs() + 0.01, toward.z);
                        let mut shown = (x, y);
                        if calm > 0.0 {
                            let waves = (wave(36) * calm, wave(37) * calm);
                            bounced.x += waves.0;
                            bounced.z += waves.1;
                            bounced = bounced.normalized();
                            // the soft part of the sky moves the same, inside these rows
                            let moved = |at: usize, by: f32, low: usize, count: usize| {
                                let at = (at as f32 + by * screen.focal).max(low as f32);
                                (at as usize).min(low + count - 1)
                            };
                            shown.0 = moved(x, waves.0, 0, screen.width);
                            shown.1 = moved(y, waves.1, start, ROWS);
                        }
                        let shown = sky.with(bounced, || soft(shown.0, shown.1));
                        let amount = wet * (0.2 + 0.65 * along * along * along);
                        lit = lit.lerp(shown, amount);
                        // a lamp in front is a long line of light on the water
                        for light in &far {
                            let gap = light.at - point;
                            let away = gap.length();
                            let near = 1.0 - away / (light.reach * 2.0);
                            if near > 0.0 {
                                let glare = (gap.dot(bounced) / away.max(1e-6)).max(0.0);
                                lit += light.color * (glare.powi(60) * near * wet * 150.0);
                            }
                        }
                    }
                    lit
                };

                // behind the fog there is sky, a limit here would cut the moon with a line
                if fog < NO_FOG {
                    lit
                } else {
                    lit.lerp(behind(), fog)
                }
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
    crew::share(crew::hands(), &|_| work());
}
