use super::*;
use crate::settings::MOST;
use crate::window::Next;

// escape stops the dream, to change the volume, to see the keys or to leave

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
/// each one in its own words
pub(super) const LANGUAGES: [&str; 2] = ["ENGLISH", "ESPAÑOL"];
/// where the second column starts, in pixels
const COLUMN: usize = 20 + LETTER * 13;
/// the volume, the mouse, the language, the speed test and the way out
const LINES: usize = 5;

impl Game {
    pub(super) fn is_paused(&self) -> bool {
        self.pause.is_some()
    }

    /// what the window has to do after this frame
    pub fn next(&self) -> Next {
        match self.pause {
            _ if self.leaving => Next::Leave,
            // the mouse is free in the menu too
            _ if self.stop.is_some() => Next::Wait,
            Some(_) => Next::Wait,
            None => Next::Play,
        }
    }

    /// true while the dream has to wait
    pub(super) fn use_pause(&mut self, input: &Input) -> bool {
        // nobody freezes in the snow while they answer a message
        if input.away && !self.is_paused() {
            self.pause = Some(0);
        }
        if input.was_pressed(KeyCode::Escape) {
            self.pause = if self.is_paused() { None } else { Some(0) };
            self.sound.play(Event::Click);
        }
        let Some(line) = &mut self.pause else {
            return false;
        };
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        let down = pressed(KeyCode::ArrowDown, KeyCode::KeyS) as usize;
        let up = pressed(KeyCode::ArrowUp, KeyCode::KeyW) as usize;
        *line = (*line + down + LINES - up) % LINES;
        if *line == LINES - 1 {
            self.leaving = pressed(KeyCode::Enter, KeyCode::KeyE);
            return true;
        }
        let line = *line;
        if line == LINES - 2 {
            self.test = pressed(KeyCode::Enter, KeyCode::KeyE);
            return true;
        }
        self.change_setting(line, input);
        true
    }

    /// the volume, the mouse or the language, with the keys that go to the sides
    pub(super) fn change_setting(&mut self, line: usize, input: &Input) {
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        let less = pressed(KeyCode::ArrowLeft, KeyCode::KeyA) as u32;
        let more = pressed(KeyCode::ArrowRight, KeyCode::KeyD) as u32;
        if line == 2 {
            if less + more > 0 {
                self.settings.spanish = !self.settings.spanish;
                spanish::choose(self.settings.spanish);
                self.sound.play(Event::Click);
            }
            return;
        }
        let (value, least) = match line {
            0 => (&mut self.settings.volume, 0),
            _ => (&mut self.settings.mouse, 1),
        };
        let new = (*value + more).saturating_sub(less).clamp(least, MOST);
        if new != *value {
            *value = new;
            self.sound.play(Event::Click);
        }
    }

    /// what each key does, from a row of the screen down
    pub(super) fn write_keys(&self, pixels: &mut [u32], row: usize) {
        write(pixels, self.width, (20, row * LINE), "CONTROLS", TITLE);
        for (i, (key, what)) in KEYS.into_iter().enumerate() {
            let y = (row + 1 + i) * LINE;
            write(pixels, self.width, (20, y), key, SOFT);
            write(pixels, self.width, (COLUMN, y), what, SOFT);
        }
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
            ("VOLUME", self.settings.volume.to_string()),
            ("MOUSE SPEED", self.settings.mouse.to_string()),
            ("LANGUAGE", LANGUAGES[self.settings.spanish as usize].into()),
        ];
        for (i, (name, value)) in values.into_iter().enumerate() {
            let color = if i == chosen { TEXT } else { SOFT };
            line(name, &format!("< {value} >"), color);
        }
        let color = |own: usize| if chosen == own { TEXT } else { SOFT };
        line("SPEED TEST", "[E]  LESS THAN A MINUTE", color(LINES - 2));
        line("LEAVE", "[E]  WHAT YOU REMEMBER IS KEPT", color(LINES - 1));
        self.write_keys(pixels, 8);
        write(pixels, self.width, (8, (2 + chosen) * LINE), ">", TEXT);
        true
    }
}
