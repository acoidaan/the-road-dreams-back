use crate::color::{join, split};
use crate::mood::Mood;
use crate::vec3::{Vec3, vec3};
use std::sync::atomic::{AtomicU32, Ordering};

/// 4x4 bayer matrix: neighbouring values are far apart, so the dots spread evenly
const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// how far apart dithering pushes the colors, from 0 to 255
const SPREAD: f32 = 26.0;
/// steps per channel of the table with the answers
const STEPS: usize = 32;
/// no color looks like this
const UNKNOWN: u32 = u32::MAX;
/// how much the sky changes before choosing the colors again, from 0 to 255
const REFRESH: f32 = 4.0;

/// colors that are always there: lamps, rust, blood and bone
const FIXED: [u32; 13] = [
    0x00050409, 0x00121019, 0x00242230, 0x003C3A48, 0x00625E70, 0x009A96A0, 0x003A2414, 0x007A4A1E,
    0x00C88A3A, 0x00F6DC96, 0x00501218, 0x00B02C2C, 0x00E8E4D8,
];

/// what has a brand on it brings its own colors, only close to a shop
const BRANDS: [u32; 17] = [
    0x00104C30, 0x00288050, 0x00501060, 0x00882C94, 0x0018186C, 0x003848B0, 0x00840C10, 0x00D41C1C,
    0x00F05848, 0x00A86810, 0x00F0B830, 0x00F8DC70, 0x00F0B0D0, 0x00C070A8, 0x00301408, 0x00704028,
    0x00C8A868,
];

/// the only colors that can reach the screen
pub struct Palette {
    /// colors of the sky the last time they were chosen
    sky: (Vec3, Vec3),
    /// true with the colors of the brands
    shop: bool,
    /// all of them
    colors: Vec<Vec3>,
    /// the closest one for every possible color, found the first time that it is needed. Looking
    /// for all of them at once stopped the picture each time that the sky changed
    table: Vec<AtomicU32>,
}

impl Palette {
    pub fn new(mood: &Mood) -> Palette {
        let mut palette = Palette {
            sky: (mood.top, mood.fog),
            shop: false,
            colors: Vec::new(),
            table: (0..STEPS * STEPS * STEPS).map(|_| UNKNOWN.into()).collect(),
        };
        palette.fill(mood);
        palette
    }

    /// follow the mood, only when it has changed enough to notice
    pub fn update(&mut self, mood: &Mood, shop: bool) {
        let (top, fog) = self.sky;
        let changed = (mood.top - top).length() + (mood.fog - fog).length() > REFRESH;
        if changed || shop != self.shop {
            self.shop = shop;
            self.sky = (mood.top, mood.fog);
            self.fill(mood);
        }
    }

    fn fill(&mut self, mood: &Mood) {
        let mut colors: Vec<Vec3> = FIXED.iter().map(|&color| split(color)).collect();
        if self.shop {
            colors.extend(BRANDS.map(split));
        }
        // the sky needs more steps than anything else, it is a big gradient
        for i in 0..6 {
            colors.push(mood.top.lerp(mood.fog, i as f32 / 5.0));
        }
        for k in [0.25, 0.5, 0.75, 1.35] {
            colors.push(mood.fog * k);
        }
        colors.push(mood.top * 0.5);
        colors.push(mood.moon);
        colors.push(mood.moon.lerp(mood.fog, 0.5));

        self.colors = colors;
        self.table.fill_with(|| AtomicU32::new(UNKNOWN));
    }

    /// the closest one to a step of the table
    fn closest(&self, i: usize) -> u32 {
        let level = |i: usize| (i as f32 + 0.5) * 256.0 / STEPS as f32;
        let wanted = vec3(
            level(i / STEPS / STEPS),
            level(i / STEPS % STEPS),
            level(i % STEPS),
        );
        // the eye notices green the most and blue the least
        let distance = |color: &Vec3| {
            let gap = *color - wanted;
            gap.x * gap.x * 0.35 + gap.y * gap.y * 0.5 + gap.z * gap.z * 0.15
        };
        let closest = self
            .colors
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        closest.map_or(0, |&color| join(color))
    }

    /// the color of the palette for this pixel, neighbours take turns to imitate the ones between
    pub fn pick(&self, color: Vec3, x: usize, y: usize) -> u32 {
        let push = ((BAYER[y % 4][x % 4] + 0.5) / 16.0 - 0.5) * SPREAD;
        let index = |value: f32| ((value + push).clamp(0.0, 255.0) as usize) * STEPS / 256;
        let i = (index(color.x) * STEPS + index(color.y)) * STEPS + index(color.z);
        // if two cores look for the same one, both find the same
        let known = self.table[i].load(Ordering::Relaxed);
        if known != UNKNOWN {
            return known;
        }
        let found = self.closest(i);
        self.table[i].store(found, Ordering::Relaxed);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn only_a_few_colors_reach_the_screen() {
        let palette = Palette::new(&Mood::at(1700.0));
        let mut seen = HashSet::new();
        for i in 0..40_000 {
            let color = vec3(
                (i % 256) as f32,
                (i / 7 % 256) as f32,
                (i / 31 % 256) as f32,
            );
            seen.insert(palette.pick(color, i, i / 9));
        }
        assert!(seen.len() > 8 && seen.len() <= 26, "{}", seen.len());
    }
}
