use crate::dreams;
use crate::spanish::said;

const FILE: &str = "settings.txt";
/// the highest value of everything that can be changed
pub const MOST: u32 = 10;
/// with this one the mouse moves the head as it always did
const NORMAL_MOUSE: u32 = 5;

/// with this one the picture is as it was drawn
const NORMAL_LIGHT: u32 = 5;
/// each one in its own words
pub const LANGUAGES: [&str; 2] = ["ENGLISH", "ESPAÑOL"];

/// what the player prefers, it is the same in every dream
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// 0 is silence, for everything and for each of its halves
    pub volume: u32,
    pub music: u32,
    pub effects: u32,
    pub brightness: u32,
    /// how much the head turns with the mouse, 0 would leave it still
    pub mouse: u32,
    /// pushing the mouse looks down
    pub invert: bool,
    /// the game fills the screen
    pub full: bool,
    pub spanish: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            volume: MOST,
            music: MOST,
            effects: MOST,
            brightness: NORMAL_LIGHT,
            mouse: NORMAL_MOUSE,
            invert: false,
            full: false,
            spanish: false,
        }
    }
}

/// one line of the settings
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Setting {
    Volume,
    Music,
    Effects,
    Brightness,
    Mouse,
    Invert,
    Full,
    Language,
}

impl Setting {
    /// the language is the last one, the menu has it in another place
    pub const ALL: [Setting; 8] = [
        Setting::Volume,
        Setting::Music,
        Setting::Effects,
        Setting::Brightness,
        Setting::Mouse,
        Setting::Invert,
        Setting::Full,
        Setting::Language,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Setting::Volume => "VOLUME",
            Setting::Music => "MUSIC",
            Setting::Effects => "EFFECTS",
            Setting::Brightness => "BRIGHTNESS",
            Setting::Mouse => "MOUSE SPEED",
            Setting::Invert => "INVERT MOUSE",
            Setting::Full => "FULL SCREEN",
            Setting::Language => "LANGUAGE",
        }
    }
}

impl Settings {
    pub fn value(&self, setting: Setting) -> String {
        let yes = |on: bool| said(if on { "YES" } else { "NO" }).to_string();
        match setting {
            Setting::Volume => self.volume.to_string(),
            Setting::Music => self.music.to_string(),
            Setting::Effects => self.effects.to_string(),
            Setting::Brightness => self.brightness.to_string(),
            Setting::Mouse => self.mouse.to_string(),
            Setting::Invert => yes(self.invert),
            Setting::Full => yes(self.full),
            Setting::Language => LANGUAGES[self.spanish as usize].into(),
        }
    }

    /// one step to a side, what only has two values changes to the other one
    pub fn change(&mut self, setting: Setting, more: bool) {
        let step = |value: &mut u32, least: u32| {
            *value = (*value + more as u32)
                .saturating_sub(!more as u32)
                .clamp(least, MOST);
        };
        match setting {
            Setting::Volume => step(&mut self.volume, 0),
            Setting::Music => step(&mut self.music, 0),
            Setting::Effects => step(&mut self.effects, 0),
            Setting::Brightness => step(&mut self.brightness, 0),
            Setting::Mouse => step(&mut self.mouse, 1),
            Setting::Invert => self.invert = !self.invert,
            Setting::Full => self.full = !self.full,
            Setting::Language => self.spanish = !self.spanish,
        }
    }

    /// how loud everything, the music and the rest are
    pub fn loudness(&self) -> [f32; 3] {
        // from 0 to 1, squared because the ear notices the quiet steps more
        [self.volume, self.music, self.effects].map(|one| (one as f32 / MOST as f32).powi(2))
    }

    /// how much the head turns to the side and up
    pub fn mouse_speed(&self) -> (f32, f32) {
        let speed = self.mouse as f32 / NORMAL_MOUSE as f32;
        (speed, if self.invert { -speed } else { speed })
    }

    /// make a finished picture lighter or darker, black is always black
    pub fn brighten(&self, pixels: &mut [u32]) {
        if self.brightness == NORMAL_LIGHT {
            return;
        }
        let power = 2f32.powf((NORMAL_LIGHT as f32 - self.brightness as f32) * 0.15);
        let new: [u32; 256] =
            std::array::from_fn(|i| ((i as f32 / 255.0).powf(power) * 255.0).round() as u32);
        for pixel in pixels {
            let part = |shift: u32| new[(*pixel >> shift & 255) as usize] << shift;
            *pixel = part(16) | part(8) | part(0);
        }
    }
}

pub fn load() -> Settings {
    read(&dreams::recall(FILE))
}

pub fn save(settings: &Settings) {
    dreams::keep(FILE, &write(settings));
}

fn write(settings: &Settings) -> String {
    let Settings {
        volume,
        music,
        effects,
        brightness,
        mouse,
        invert,
        full,
        spanish,
    } = *settings;
    [
        ("volume", volume),
        ("music", music),
        ("effects", effects),
        ("brightness", brightness),
        ("mouse", mouse),
        ("invert", invert as u32),
        ("full", full as u32),
        ("spanish", spanish as u32),
    ]
    .map(|(name, value)| format!("{name} {value}\n"))
    .concat()
}

/// anything that can't be understood stays as it comes
fn read(text: &str) -> Settings {
    let mut settings = Settings::default();
    for line in text.lines() {
        let Some((name, value)) = line.split_once(' ') else {
            continue;
        };
        let Ok(value) = value.trim().parse::<u32>() else {
            continue;
        };
        match name {
            "volume" => settings.volume = value.min(MOST),
            "music" => settings.music = value.min(MOST),
            "effects" => settings.effects = value.min(MOST),
            "brightness" => settings.brightness = value.min(MOST),
            "invert" => settings.invert = value > 0,
            "full" => settings.full = value > 0,
            "mouse" => settings.mouse = value.clamp(1, MOST),
            "spanish" => settings.spanish = value > 0,
            _ => {}
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_read_as_they_were_written() {
        let settings = Settings {
            volume: 0,
            music: 3,
            effects: 7,
            brightness: 8,
            mouse: 9,
            invert: true,
            full: true,
            spanish: true,
        };
        assert_eq!(read(&write(&settings)), settings);
        assert_eq!(read("volume loud\nmouse\n\nnothing 3"), Settings::default());
        let wild = read("volume 900\nmouse 0");
        assert_eq!((wild.volume, wild.mouse), (MOST, 1));
    }

    #[test]
    fn the_light_changes_without_losing_the_black() {
        let light = |brightness: u32| {
            let mut pixels = [0x0000_0000, 0x0040_8020, 0x00FF_FFFF];
            Settings {
                brightness,
                ..Settings::default()
            }
            .brighten(&mut pixels);
            pixels
        };
        assert_eq!(light(5), [0, 0x0040_8020, 0x00FF_FFFF]);
        let (dark, bright) = (light(0), light(MOST));
        assert_eq!(
            (dark[0], dark[2], bright[0], bright[2]),
            (0, 0x00FF_FFFF, 0, 0x00FF_FFFF)
        );
        for shift in [0, 8, 16] {
            let part = |pixel: u32| pixel >> shift & 255;
            assert!(part(dark[1]) < part(0x0040_8020) && part(bright[1]) > part(0x0040_8020));
        }
    }
}
