use super::*;
use crate::settings::MOST;

// escape stops the dream, to change the volume or to see the keys

const KEYS: [(&str, &str); 9] = [
    ("W A S D", "WALK, OR DRIVE"),
    ("MOUSE", "LOOK AROUND"),
    ("SHIFT", "RUN"),
    ("SPACE", "JUMP"),
    ("E", "USE, GET IN, GET OUT"),
    ("TAB", "HOLD IT TO SEE WHAT YOU HAVE"),
    ("1 2", "ANSWER"),
    ("F11", "FULL SCREEN"),
    ("ESC", "GO BACK"),
];
/// where the second column starts, in pixels
const COLUMN: usize = 20 + LETTER * 10;

impl Game {
    pub fn is_paused(&self) -> bool {
        self.pause.is_some()
    }

    /// true while the dream has to wait
    pub(super) fn use_pause(&mut self, input: &Input) -> bool {
        if input.was_pressed(KeyCode::Escape) {
            self.pause = if self.is_paused() { None } else { Some(0) };
            self.sound.play(Event::Click);
        }
        let Some(line) = &mut self.pause else {
            return false;
        };
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        // there are only two lines, up and down do the same
        if pressed(KeyCode::ArrowDown, KeyCode::KeyS) || pressed(KeyCode::ArrowUp, KeyCode::KeyW) {
            *line = 1 - *line;
        }
        let less = pressed(KeyCode::ArrowLeft, KeyCode::KeyA) as u32;
        let more = pressed(KeyCode::ArrowRight, KeyCode::KeyD) as u32;
        let (value, least) = match *line {
            0 => (&mut self.settings.volume, 0),
            _ => (&mut self.settings.mouse, 1),
        };
        let new = (*value + more).saturating_sub(less).clamp(least, MOST);
        if new != *value {
            *value = new;
            self.sound.play(Event::Click);
        }
        true
    }

    /// true if it is open, then nothing else is written
    pub(super) fn draw_pause(&self, pixels: &mut [u32]) -> bool {
        let Some(chosen) = self.pause else {
            return false;
        };
        pocket::darken(pixels, self.width, 0..self.width, self.height);
        let mut row = 1;
        let mut line = |name: &str, what: &str, color: u32| {
            write(pixels, self.width, (20, row * LINE), name, color);
            write(pixels, self.width, (COLUMN, row * LINE), what, color);
            row += 1;
        };
        line("SETTINGS", "", TITLE);
        let values = [
            ("VOLUME", self.settings.volume),
            ("MOUSE", self.settings.mouse),
        ];
        for (i, (name, value)) in values.into_iter().enumerate() {
            let color = if i == chosen { TEXT } else { SOFT };
            line(name, &format!("< {value} >"), color);
        }
        line("", "", SOFT);
        line("CONTROLS", "", TITLE);
        for (key, what) in KEYS {
            line(key, what, SOFT);
        }
        write(pixels, self.width, (8, (2 + chosen) * LINE), ">", TEXT);
        true
    }
}
