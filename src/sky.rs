use crate::mood::Mood;
use crate::random::{floor, noise, salted2, smooth};
use crate::vec3::{Vec3, vec3};

/// how fast the clouds drift
const WIND: f32 = 0.035;
/// how big the moon looks at the start and at the end, in radians, the real one is 0.0045
const MOON: (f32, f32) = (0.07, 0.42);

/// where the moon is, it comes down to look closer
pub fn moon_direction(strange: f32) -> Vec3 {
    let height = 0.62 - strange * 0.3;
    vec3(0.28, height, 0.8).normalized()
}

/// the sky of a moment, with what is the same for all of it already worked out
pub struct Sky<'a> {
    mood: &'a Mood,
    time: f32,
    pulse: f32,
    moon: Vec3,
    size: f32,
    /// the clouds are painted with this one
    cloud: Vec3,
}

impl Sky<'_> {
    /// pulse goes from 0 to 1 with the music
    pub fn new(mood: &Mood, time: f32, pulse: f32) -> Sky<'_> {
        Sky {
            mood,
            time,
            pulse,
            moon: moon_direction(mood.strange),
            size: MOON.0 + (MOON.1 - MOON.0) * smooth(mood.strange),
            cloud: mood.top.lerp(mood.fog, 0.25) * 0.8,
        }
    }

    /// the color that is seen in a direction, its length has to be 1
    pub fn color(&self, ray: Vec3) -> Vec3 {
        self.with(ray, || self.soft(ray))
    }

    /// everything but the stars and the moon, and how much of them can be seen through it, from
    /// 0 to 1. It is the slowest part, and directions that are close have almost the same
    pub fn soft(&self, ray: Vec3) -> (Vec3, f32) {
        let mood = self.mood;
        if ray.y <= 0.0 {
            return (mood.fog, 0.0);
        }
        // most of the change happens near the ground
        let high = 1.0 - ray.y;
        let color = mood.fog.lerp(mood.top, 1.0 - high * high * high);
        // the light around the moon breathes with the music
        let away = (ray - self.moon).length();
        let halo = (1.0 - (away - self.size).max(0.0) / (0.25 + 0.2 * self.pulse)).max(0.0);
        let color = color + mood.moon * (halo * halo * 0.22);
        let clouds = self.clouds(ray);
        // everything sinks in the fog before it touches the ground, also the moon
        let clear = smooth(ray.y * 9.0);
        let color = mood.fog.lerp(color.lerp(self.cloud, clouds), clear);
        (color, (1.0 - clouds) * clear)
    }

    /// how much of the sky the clouds hide, from 0 to 1
    fn clouds(&self, ray: Vec3) -> f32 {
        // clouds on a flat ceiling, far away they get lost in the fog
        let (x, z) = (ray.x / (ray.y + 0.08), ray.z / (ray.y + 0.08));
        let drift = self.time * WIND;
        // the wind makes them turn on themselves when things get strange
        let twist = noise(x * 0.6, z * 0.6 + drift, 31) * self.mood.strange * 3.0;
        let cloud = noise(x * 1.1 + drift + twist, z * 1.1, 32) * 0.65
            + noise(x * 2.7 + drift * 2.0, z * 2.7 - twist, 33) * 0.35;
        smooth((cloud - 0.45) * 3.2) * smooth(ray.y * 5.0) * 0.8
    }

    /// the color of a direction when its soft part is known
    pub fn with(&self, ray: Vec3, soft: impl Fn() -> (Vec3, f32)) -> Vec3 {
        if ray.y <= 0.0 {
            return self.mood.fog;
        }
        let gap = ray - self.moon;
        let away = gap.dot(gap);
        if away < self.size * self.size {
            // it covers what is behind, and the soft part is a mix with what is around it
            let (mood, clear) = (self.mood, smooth(ray.y * 9.0));
            let moon = moon_color(ray, self.moon, away.sqrt() / self.size, mood, self.time);
            return mood
                .fog
                .lerp(moon.lerp(self.cloud, self.clouds(ray)), clear);
        }
        let (color, seen) = soft();
        // stars, one for some of the squares of a grid over the sky
        let scale = 60.0 / (ray.y + 0.4);
        let (u, v) = (ray.x * scale, ray.z * scale);
        let (column, row) = (floor(u), floor(v));
        let star = salted2(column as i32, row as i32, 30);
        if star <= 0.985 {
            return color;
        }
        let blink = (self.time * (1.0 + star * 40.0 % 3.0) + star * 900.0).sin();
        let near = 1.0 - (u.fract().abs() - 0.5).hypot(v.fract().abs() - 0.5) * 3.0;
        let shine = near.max(0.0) * smooth(ray.y * 3.0) * (0.55 + 0.25 * blink);
        color + self.mood.moon * (shine * seen)
    }
}

/// inside the moon, edge goes from 0 in the middle to 1
fn moon_color(ray: Vec3, moon: Vec3, edge: f32, mood: &Mood, time: f32) -> Vec3 {
    let gap = (ray - moon) * 30.0;
    let spots = noise(gap.x + gap.z, gap.y, 34);
    let plain = mood.moon * (0.8 + 0.2 * smooth(spots * 1.6 - 0.2));

    // after a while there is something in the middle, and it blinks
    let open =
        smooth((mood.strange - 0.5) * 4.0) * smooth(((time * 0.23).sin().abs() - 0.03) * 12.0);
    let up = (ray.y - moon.y) / (ray - moon).length().max(1e-4) * edge;
    let across = (edge * edge - up * up).max(0.0) / 0.72;
    if up.abs() > 0.46 * open * (1.0 - across) {
        return plain;
    }
    if edge < 0.17 {
        mood.top * 0.2
    } else if edge < 0.4 {
        // the iris has thin rays
        let ray = (up.atan2(across) * 23.0).sin() * 0.15;
        mood.fog * (0.75 + ray)
    } else {
        mood.moon.lerp(vec3(232.0, 228.0, 216.0), 0.8)
    }
}
