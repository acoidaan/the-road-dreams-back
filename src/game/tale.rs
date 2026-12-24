use super::*;

// the story: the chapters, the room of the motel and who sits on the back seat

/// how long the name of a chapter stays, in seconds
const CHAPTER_TIME: f32 = 5.0;
/// a place starts this far before it, in meters
const CHAPTER_AT: f32 = 78.0;
/// how long you can stand still in the snow, in seconds
const COLD: f32 = 45.0;
/// how fast the flowers close your eyes, a complete one takes some seconds
const SLEEPY: f32 = 0.1;
/// how long they wait for an answer, in seconds
const PATIENCE: f32 = 14.0;
/// where the mirror is, from the middle of the car
const MIRROR_AT: Vec3 = vec3(0.0, 1.28, 0.355);

/// the last chapter
pub(super) const LAST: i32 = 9;
/// one for each place
const CHAPTERS: [(&str, &str); 10] = [
    ("I", "THERE HAS NEVER BEEN A BUS"),
    ("II", "LAST GAS"),
    ("III", "IT IS FOR YOU"),
    ("IV", "NO VACANCY"),
    ("V", "LAST GAS"),
    ("VI", "ONE FACE PER CAR"),
    ("VII", "WE LEFT THE LIGHT ON"),
    ("VIII", "SAG TSAL"),
    ("IX", "4:12"),
    // this one is not on the way
    ("X", "WAKE UP"),
];

/// where each thing is asked, in meters
const ASKED_AT: [(Question, f32); 4] = [
    (Question::There, 1790.0),
    (Question::People, 2130.0),
    (Question::Toll, 2790.0),
    (Question::Asleep, 3560.0),
];

/// the room with your number at the motel
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Room {
    Locked,
    /// someone has pushed the key under the other door
    Answered,
    /// you have the key
    Key,
    Open,
    /// it has closed behind you, and for how long
    Shut(f32),
}

impl Game {
    pub(super) fn tell_tale(&mut self, input: &Input, dt: f32) {
        self.turn_page(dt);
        self.stay_in_the_room(dt);
        self.answer(input, dt);
        if !self.player.is_driving() {
            return;
        }
        if self.passenger.is_none() {
            // it needs you to read first
            let room = matches!(self.room, Room::Shut(_));
            if self.story.found.contains(&Memory::Photo) && !self.story.is_talking() && !room {
                self.passenger = Some(0.0);
                self.sound.play(Event::CarDoor);
                self.story.say(&["a door closes. not yours."]);
            }
            return;
        }
        self.look_back(dt);
        if self.story.lies >= ASKED_AT.len() && !self.story.is_talking() {
            self.passenger = None;
            self.sound.play(Event::CarDoor);
            self.finish(Ending::Seat);
            return;
        }
        if self.story.is_talking() || self.story.is_asking() || self.car.speed < 2.0 {
            return;
        }
        let z = self.car.position;
        let next = ASKED_AT.into_iter().find(|&(question, at)| {
            // who has heard the truth doesn't ask again in another dream
            let known = self.asked.contains(&question) || self.story.was_honest(question);
            !known && (at..at + 260.0).contains(&z)
        });
        if let Some((question, _)) = next {
            self.asked.push(question);
            self.story.ask(question);
        }
    }

    /// the flowers want you to stop here. True if the key was for opening your eyes
    pub(super) fn smell_flowers(&mut self, input: &Input, dt: f32) -> bool {
        let here = self.here().z;
        let moving = self.player.is_driving() && self.car.speed > 1.0;
        let flowers = biome(here) == Biome::Bloom && moving && self.blink.is_none();
        if !flowers {
            self.sleepy = (self.sleepy - 0.6 * dt).max(0.0);
            return false;
        }
        let before = self.sleepy;
        // nobody can read and fight at the same time
        if !self.story.is_asking() && !self.story.is_reading() {
            self.sleepy += SLEEPY * dt;
        }
        if !self.smelled && self.sleepy > 0.2 {
            self.smelled = true;
            self.story
                .say(&["it smells sweet. your eyes close on their own."]);
        }
        if self.sleepy >= 1.0 {
            self.slept += 1;
            let closer = match self.slept {
                1 => "the flowers are closer to the road.",
                2 => "all of them have turned around to look at you.",
                3 => "there is one on the seat next to you.",
                _ => {
                    self.finish(Ending::Garden);
                    return false;
                }
            };
            self.blink = Some((0.0, here - 45.0));
            self.story
                .say(&["you close your eyes for a second.", closer]);
        }
        let press = before > 0.25 && input.was_pressed(KeyCode::KeyE);
        if press {
            self.sleepy = (self.sleepy - night::OPEN).max(0.0);
        }
        press
    }

    /// whoever is down there wants to change places with you
    pub(super) fn lean(&mut self) {
        self.leaned += 1;
        match self.leaned {
            1 => self
                .story
                .tell(&["you are down there, looking up.", "you wave first."]),
            2 => self.story.tell(&[
                "you are not waving anymore.",
                "you are holding out a hand. it almost reaches the boards.",
                "if i look again, i will take it.",
            ]),
            _ => self.finish(Ending::Water),
        }
    }

    /// standing still in the snow is an ending, and it warns you before
    pub(super) fn freeze(&mut self, dt: f32) {
        let here = self.here();
        let roof = self
            .places
            .iter()
            .any(|place| place.floor_at(here.x, here.z).is_some());
        let busy = self.player.is_driving() || self.resting.is_some() || self.table.is_some();
        let outside = biome(here.z) == Biome::Frost && !roof && !busy && self.blink.is_none();
        let (stood, time) = self.cold;
        if !outside || (here - stood).length() > 0.6 {
            self.cold = (here, 0.0);
            return;
        }
        // the cold waits for you to read
        if self.story.is_reading() {
            return;
        }
        let now = time + dt;
        self.cold = (stood, now);
        for (moment, line) in [
            (12.0, "i can't feel my feet. i should move."),
            (24.0, "if i don't move, it doesn't hurt."),
            (35.0, "just a bit more. it is almost warm."),
        ] {
            if time < moment && now >= moment {
                self.story.say(&[line]);
            }
        }
        if now > COLD {
            self.finish(Ending::Snow);
        }
    }

    /// the keys that answer, silence is an answer too
    pub(super) fn answer(&mut self, input: &Input, dt: f32) {
        if self.story.question().is_none() {
            return;
        }
        let waited = self.story.wait(dt);
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        if pressed(KeyCode::Digit1, KeyCode::Numpad1) {
            self.story.answer(Some(false));
            if self.story.lies == ASKED_AT.len() - 1 {
                self.story
                    .say(&["'you are lying.'", "'next time i won't believe you.'"]);
            }
        } else if pressed(KeyCode::Digit2, KeyCode::Numpad2) {
            self.story.answer(Some(true));
        } else if waited > PATIENCE {
            self.story.answer(None);
        }
    }

    /// who looks at you from the back seat, but only in the mirror
    pub(super) fn child(&self) -> Figure {
        Figure {
            who: Who::Child,
            at: self.car.at() + self.car.basis().apply(vec3(0.03, 0.22, -1.12)),
            height: cast::HEIGHT,
            looking: None,
        }
    }

    /// say something when you see them, and when you turn your head and there is nobody
    fn look_back(&mut self, dt: f32) {
        let view = self.view();
        let mirror = self.car.at() + self.car.basis().apply(MIRROR_AT);
        let sees = (mirror - view.eye).normalized().dot(view.basis.forward) > 0.93;
        let time = self.passenger.unwrap_or(0.0);
        if sees {
            let now = time + dt;
            self.passenger = Some(now);
            if time < 0.9 && now >= 0.9 && !self.story.is_asking() {
                self.sound.play(Event::Gone);
                self.story.say(&[
                    "there is someone on the back seat.",
                    "they talk in their sleep.",
                ]);
            }
        } else if time > 0.9 && self.camera.look.abs() > 2.2 {
            self.think(&[
                "there is nobody. the seat belt is fastened.",
                "a toy car on the seat. it is still warm.",
                "the mirror says something else.",
            ]);
        }
    }

    pub(super) fn turn_page(&mut self, dt: f32) {
        self.chapter.1 += dt;
        let next = self.chapter.0 + 1;
        if next < LAST && self.here().z > next as f32 * APART - CHAPTER_AT {
            // the menu can jump over some of them
            let now = ((self.here().z + CHAPTER_AT) / APART).floor() as i32;
            self.chapter = (now.clamp(next, LAST - 1), 0.0);
        }
    }

    pub(super) fn write_chapter(&self, pixels: &mut [u32]) {
        let (number, time) = self.chapter;
        let Some((roman, name)) = usize::try_from(number).ok().and_then(|n| CHAPTERS.get(n)) else {
            return;
        };
        if time > CHAPTER_TIME || self.story.ending.is_some() || self.menu.open {
            return;
        }
        // the letters come one by one, and leave in the same way
        let shown = |text: &str| {
            let come = (time * 16.0) as usize;
            let leave = ((CHAPTER_TIME - time) * 24.0) as usize;
            text.chars().take(come.min(leave)).collect::<String>()
        };
        let top = self.height / 5;
        let mut line = |y: usize, text: &str, color: u32| {
            let text = said(text);
            let left = (self.width - text.chars().count() * LETTER) / 2;
            write(pixels, self.width, (left, y), &shown(text), color);
        };
        line(top, roman, TITLE);
        line(top + LINE + 3, name, TEXT);
    }

    pub(super) fn is_locked_in(&self) -> bool {
        matches!(self.room, Room::Shut(_))
    }

    /// the door the way it was, when the motel is built again
    pub(super) fn build_room(&self, place: &mut Place) {
        let known = self.story.found.contains(&Memory::Photo);
        match self.room {
            Room::Shut(_) => {}
            Room::Answered => place.give_key(),
            Room::Open => place.turn_room(true),
            // who already knows what is inside finds it open
            _ if known => place.turn_room(true),
            _ => {}
        }
    }

    fn motel(&mut self) -> Option<&mut Place> {
        self.places
            .iter_mut()
            .find(|place| place.kind == Kind::Motel)
    }

    pub(super) fn use_room(&mut self, action: Use) {
        match (action, self.room) {
            (Use::Knock, Room::Locked) => {
                self.sound.play(Event::Knock);
                self.sound.play(Event::Answer);
                self.room = Room::Answered;
                if let Some(motel) = self.motel() {
                    motel.give_key();
                }
                self.story.tell(&[
                    "there is another number 4.",
                    "someone knocks back, slower.",
                    "something comes out from under the door.",
                ]);
            }
            (Use::Knock, _) => {
                self.sound.play(Event::Knock);
                self.story
                    .tell(&["nobody answers now.", "you gave them your turn."]);
            }
            (Use::Key, _) => {
                self.forget(action);
                self.sound.play(Event::Take);
                self.room = Room::Key;
                self.story.tell(&[
                    "a key with a number 4.",
                    "it is warm. someone was holding it.",
                ]);
            }
            (_, Room::Shut(_)) => {
                self.sound.play(Event::Knock);
                self.story
                    .say(&["it doesn't move. something small is leaning on it."]);
            }
            (_, Room::Key) => {
                self.sound.play(Event::CarDoor);
                self.room = Room::Open;
                if let Some(motel) = self.motel() {
                    motel.turn_room(true);
                }
                self.story.say(&["the bed is made for one."]);
            }
            _ => {
                self.sound.play(Event::Handle);
                self.story.tell(&[
                    "it is locked. this is my room. i know it is my room.",
                    "there is another number 4 further along.",
                ]);
            }
        }
    }

    /// the photograph closes the door
    pub(super) fn lock_in(&mut self) {
        // nobody closes it if you are outside
        let here = self.here();
        let inside = self.places.iter().find(|place| place.kind == Kind::Motel);
        if inside.is_none_or(|place| (here.x - place.center.x).abs() < 14.9) {
            return;
        }
        self.room = Room::Shut(0.0);
        self.sound.play(Event::Bump);
        self.shake = 0.7;
        if let Some(motel) = self.motel() {
            motel.turn_room(false);
        }
    }

    /// someone knocks from outside, and their hand is not high
    fn stay_in_the_room(&mut self, dt: f32) {
        let Room::Shut(time) = self.room else { return };
        // it waits for you to look at the photograph
        if time == 0.0 && self.story.is_talking() {
            return;
        }
        let now = time + dt;
        self.room = Room::Shut(now);
        let at = |moment: f32| time < moment && now >= moment;
        if [3.0, 3.7, 4.4, 9.0, 9.5, 10.0].into_iter().any(at) {
            self.sound.play(Event::Knock);
        }
        for (moment, line) in [
            (0.8, "the door."),
            (5.2, "three knocks. very low, close to the floor."),
            (11.0, "'is it you?'"),
            (14.0, "'i can't sleep in there.'"),
            (17.0, "'can we go home?'"),
        ] {
            if at(moment) {
                self.story.say(&[line]);
            }
        }
        if at(20.0) {
            self.room = Room::Open;
            self.sound.play(Event::Creak);
            if let Some(motel) = self.motel() {
                motel.turn_room(true);
            }
            self.story.say(&["there is nobody outside."]);
        }
    }
}
