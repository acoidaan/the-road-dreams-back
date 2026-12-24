use crate::dreams;

const FILE: &str = "settings.txt";
/// the highest value of everything that can be changed
pub const MOST: u32 = 10;
/// with this one the mouse moves the head as it always did
const NORMAL_MOUSE: u32 = 5;

/// what the player prefers, it is the same in every dream
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// 0 is silence
    pub volume: u32,
    /// how much the head turns with the mouse, 0 would leave it still
    pub mouse: u32,
    pub spanish: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            volume: MOST,
            mouse: NORMAL_MOUSE,
            spanish: false,
        }
    }
}

impl Settings {
    /// from 0 to 1, squared because the ear notices the quiet steps more
    pub fn loudness(&self) -> f32 {
        (self.volume as f32 / MOST as f32).powi(2)
    }

    pub fn mouse_speed(&self) -> f32 {
        self.mouse as f32 / NORMAL_MOUSE as f32
    }
}

pub fn load() -> Settings {
    read(&dreams::recall(FILE))
}

pub fn save(settings: &Settings) {
    dreams::keep(FILE, &write(settings));
}

fn write(settings: &Settings) -> String {
    let (volume, mouse) = (settings.volume, settings.mouse);
    let spanish = settings.spanish as u32;
    format!("volume {volume}\nmouse {mouse}\nspanish {spanish}\n")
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
            mouse: 9,
            spanish: true,
        };
        assert_eq!(read(&write(&settings)), settings);
        assert_eq!(read("volume loud\nmouse\n\nnothing 3"), Settings::default());
        let wild = read("volume 900\nmouse 0");
        assert_eq!((wild.volume, wild.mouse), (MOST, 1));
    }
}
