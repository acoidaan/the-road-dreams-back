use super::*;

// what the car says: the radio and the numbers of the dashboard

/// where the radio is, from the middle of the car
const RADIO_AT: Vec3 = vec3(0.03, 0.62, 0.53);
/// how long the counter stays broken each time, in meters
const COUNTER: f32 = 90.0;

/// how long each side lasts, in seconds. The rest of the night has its own music
const SIDE: f32 = 80.0;
/// someone talks between the songs of the tape every so many meters
const TALKS: f32 = 370.0;
/// what they say on each side
const SPOKEN: [[&str; 5]; 2] = [
    [
        "'are you listening? this is so you don't fall asleep.'",
        "'count the posts. tell me how many are missing.'",
        "'sing with me. you never know the words.'",
        "'the little one is asleep. don't take the curves so fast.'",
        "'we left the light on. we always leave the light on.'",
    ],
    [
        "'this side is empty. why are you listening?'",
        "'if someone is standing by the road, it is not me.'",
        "'i recorded this tomorrow.'",
        "'don't let the little one talk to them.'",
        "'you can open your eyes now.'",
    ],
];

impl Game {
    /// the voice of the tape, it waits for a silence
    pub(super) fn listen_to_tape(&mut self) {
        let part = (self.car.position / TALKS).floor() as i32;
        let quiet = !self.story.is_talking() && !self.story.is_asking();
        if self.cassette == 0 || part == self.tape_part || !quiet || self.car.speed < 2.0 {
            return;
        }
        // putting the tape in is not enough, it has to turn for a while
        if self.tape_part != i32::MIN {
            let side = &SPOKEN[self.cassette as usize - 1];
            self.story
                .say(&[side[part.rem_euclid(side.len() as i32) as usize]]);
        }
        self.tape_part = part;
    }

    /// each side ends on its own, and the next time the other one plays
    pub(super) fn turn_cassette(&mut self, dt: f32) {
        if self.cassette == 0 {
            return;
        }
        self.tape_left -= dt;
        if self.tape_left <= 0.0 {
            self.next_side = 3 - self.cassette;
            self.play_side(0);
            self.sound.play(Event::Click);
        }
    }

    pub(super) fn play_side(&mut self, side: u32) {
        self.cassette = side;
        self.tape_left = SIDE;
        self.car.display = ["FM 4.12", "TAPE  A", "TAPE  B"][side as usize];
    }

    pub(super) fn looks_at_radio(&self) -> bool {
        if !self.player.is_driving() {
            return false;
        }
        let view = self.view();
        let radio = self.car.at() + self.car.basis().apply(RADIO_AT);
        let gap = (radio - view.eye).normalized();
        gap.dot(view.basis.forward) > 0.96
    }

    pub(super) fn radio_prompt(&self) -> &'static str {
        if !self.story.found.contains(&Memory::Tape) {
            return "[E]  CHANGE THE STATION";
        }
        match self.cassette {
            0 => "[E]  PUT THE TAPE IN",
            1 => "[E]  TURN THE TAPE OVER",
            _ => "[E]  TAKE THE TAPE OUT",
        }
    }

    pub(super) fn touch_radio(&mut self) {
        self.sound.play(Event::Click);
        if self.story.found.contains(&Memory::Tape) {
            let side = match self.cassette {
                0 => self.next_side,
                1 => 2,
                _ => 0,
            };
            // taking it out rewinds it
            self.next_side = 1;
            self.play_side(side);
            return;
        }
        self.stations += 1;
        self.story.say(&[[
            "every station is at 4.12.",
            "someone is reading a list of names.",
            "someone is breathing.",
            "it is the weather. it says it is going to be night.",
            "they say the road is closed. they don't say where.",
            "your name is not on the list. not yet.",
        ][(self.stations - 1) % 6]]);
    }

    /// in some parts of the trip the counter counts something else
    pub(super) fn counter_is_broken(&self) -> bool {
        let z = self.car.position;
        let stretch = (z / COUNTER).floor();
        z > 300.0 && salted(stretch as i32, 149) < 0.12 + 0.3 * strangeness(z)
    }

    /// kilometers on the dashboard, they stop making sense at some point
    pub(super) fn odometer(&self) -> String {
        let z = self.car.position;
        if let Some(night) = &self.night {
            return night.clock();
        }
        if self.broken_counter || self.counter_is_broken() {
            return self.broken_numbers();
        }
        let strange = strangeness(z);
        if strange > 0.85 {
            return said("wake").into();
        }
        // it goes backwards after half of the trip
        let half = 2400.0;
        let meters = if z > half { half * 2.0 - z } else { z };
        format!("{:04}", (meters.abs() / 100.0) as i32)
    }

    /// each wheel turns on its own, and sometimes they agree on something
    fn broken_numbers(&self) -> String {
        const LETTERS: &[u8] = b"0123456789ABCDEFHIKLNOPRSTUVXYZ?!-";
        const WORDS: [&str; 8] = [
            "help", "dad?", "4:12", "stop", "turn", "back", "not-", "here",
        ];
        let moment = (self.time / 1.7) as i32;
        let in_word = self.time / 1.7 % 1.0;
        if salted(moment, 150) < 0.4 && in_word < 0.55 {
            return said(WORDS[(salted(moment, 151) * 7.99) as usize]).into();
        }
        (0..4)
            .map(|i| {
                let speed = 7.0 + salted(i, 152) * 16.0;
                let tick = (self.time * speed) as i32;
                let pick = salted(tick, 153 + i) * (LETTERS.len() as f32 - 0.01);
                LETTERS[pick as usize] as char
            })
            .collect()
    }

    /// say something the first time that it breaks
    pub(super) fn watch_counter(&mut self) {
        let broken = self.player.is_driving() && self.counter_is_broken();
        if broken && !self.was_broken {
            self.think(&[
                "that is not a distance.",
                "the numbers are spelling something.",
                "dad said the counter was fine.",
                "i haven't driven that much. nobody has.",
            ]);
        }
        self.was_broken = broken;
    }
}
