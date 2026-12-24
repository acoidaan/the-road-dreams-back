use super::*;
use crate::settings::Setting;
use crate::window::Next;

// escape stops the dream, to change the volume, to see the keys or to leave

const KEYS: [(&str, &str); 9] = [
    ("W A S D", "WALK, OR DRIVE"),
    ("MOUSE", "LOOK AROUND"),
    ("SHIFT", "RUN"),
    ("SPACE", "JUMP"),
    ("E", "USE, GET IN, GET OUT"),
    ("TAB", "SEE WHAT YOU HAVE"),
    ("1 2", "ANSWER"),
    ("F11", "FULL SCREEN"),
    ("ESC", "GO BACK"),
];
/// where the second column starts, in pixels
const COLUMN: usize = 20 + LETTER * 19;
/// after the settings: the controls, the speed test and the way out
const CONTROLS: usize = Setting::ALL.len();
const TEST: usize = CONTROLS + 1;
const LEAVE: usize = CONTROLS + 2;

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
        let enter = input.was_pressed(KeyCode::Enter) || input.was_pressed(KeyCode::KeyE);
        if self.keys {
            self.keys = !enter && !input.was_pressed(KeyCode::Escape);
            return true;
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
        *line = (*line + down + LEAVE + 1 - up) % (LEAVE + 1);
        match *line {
            CONTROLS => self.keys = enter,
            TEST => self.test = enter,
            LEAVE => self.leaving = enter,
            line => self.change_setting(Setting::ALL[line], input),
        }
        true
    }

    /// one of the settings, with the keys that go to the sides
    pub(super) fn change_setting(&mut self, setting: Setting, input: &Input) {
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        let less = pressed(KeyCode::ArrowLeft, KeyCode::KeyA);
        let more = pressed(KeyCode::ArrowRight, KeyCode::KeyD);
        if less == more {
            return;
        }
        let before = self.settings;
        self.settings.change(setting, more);
        if self.settings != before {
            spanish::choose(self.settings.spanish);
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
        if self.keys {
            self.write_keys(pixels, 3);
            return true;
        }
        write(pixels, self.width, (20, LINE), "SETTINGS", TITLE);
        let mut line = |own: usize, name: &str, what: &str| {
            let color = if own == chosen { TEXT } else { SOFT };
            // the ones that open something are apart
            let y = (2 + own + (own >= CONTROLS) as usize) * LINE;
            write(pixels, self.width, (20, y), name, color);
            write(pixels, self.width, (COLUMN, y), what, color);
            if own == chosen {
                write(pixels, self.width, (8, y), ">", TEXT);
            }
        };
        for (i, setting) in Setting::ALL.into_iter().enumerate() {
            let value = self.settings.value(setting);
            line(i, setting.name(), &format!("< {value} >"));
        }
        line(CONTROLS, "CONTROLS", "[E]");
        line(TEST, "SPEED TEST", "[E]  LESS THAN A MINUTE");
        line(LEAVE, "LEAVE", "[E]  WHAT YOU REMEMBER IS KEPT");
        true
    }
}
