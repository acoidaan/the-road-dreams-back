use crate::mood::Mood;
use crate::random::{noise, salted2, smooth};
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

/// color of the sky in one direction, ray doesn't need to have length 1
///
/// pulse goes from 0 to 1 with the music
pub fn color(ray: Vec3, mood: &Mood, time: f32, pulse: f32) -> Vec3 {
    let ray = ray.normalized();
    if ray.y <= 0.0 {
        return mood.fog;
    }

    // most of the change happens near the ground
    let height = 1.0 - (1.0 - ray.y).powi(3);
    let mut color = mood.fog.lerp(mood.top, height);

    let moon = moon_direction(mood.strange);
    let size = MOON.0 + (MOON.1 - MOON.0) * smooth(mood.strange);
    let away = (ray - moon).length();
    if away > size {
        // stars, one for some of the squares of a grid over the sky
        let (u, v) = (ray.x / (ray.y + 0.4) * 60.0, ray.z / (ray.y + 0.4) * 60.0);
        let star = salted2(u.floor() as i32, v.floor() as i32, 30);
        if star > 0.985 {
            let blink = (time * (1.0 + star * 40.0 % 3.0) + star * 900.0).sin();
            let near = 1.0 - (u.fract().abs() - 0.5).hypot(v.fract().abs() - 0.5) * 3.0;
            color += mood.moon * (near.max(0.0) * smooth(ray.y * 3.0) * (0.55 + 0.25 * blink));
        }
        // the light around the moon breathes with the music
        let halo = (1.0 - (away - size) / (0.25 + 0.2 * pulse)).max(0.0);
        color += mood.moon * (halo * halo * 0.22);
    } else {
        color = moon_color(ray, moon, away / size, mood, time);
    }

    // clouds on a flat ceiling, far away they get lost in the fog
    let (x, z) = (ray.x / (ray.y + 0.08), ray.z / (ray.y + 0.08));
    let drift = time * WIND;
    // the wind makes them turn on themselves when things get strange
    let twist = noise(x * 0.6, z * 0.6 + drift, 31) * mood.strange * 3.0;
    let cloud = noise(x * 1.1 + drift + twist, z * 1.1, 32) * 0.65
        + noise(x * 2.7 + drift * 2.0, z * 2.7 - twist, 33) * 0.35;
    let cover = smooth((cloud - 0.45) * 3.2) * smooth(ray.y * 5.0) * 0.8;
    let color = color.lerp(mood.top.lerp(mood.fog, 0.25) * 0.8, cover);
    // everything sinks in the fog before it touches the ground, also the moon
    mood.fog.lerp(color, smooth(ray.y * 9.0))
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
