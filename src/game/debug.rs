use super::*;
use crate::sights;

// a menu to go anywhere and to make anything happen, without playing until there.
// F1 opens it, the arrows move and enter does it

/// lines that can be seen at once
const LINES: usize = 15;

/// what a line of the menu does
#[derive(Clone, Copy, Debug)]
enum Do {
    /// only a title
    Nothing,
    Place(i32),
    Barrier(usize),
    Sight(sights::Kind),
    /// go to a point of the trip
    Meters(f32),
    /// everything that the road asks for is done
    FreeRoad,
    Remember(Memory),
    Part(Part),
    Forget,
    Fuel,
    NoFuel,
    Can,
    Thief,
    Behind,
    Counter,
    Stand,
    End(Ending),
    /// start again after one of the endings
    Dream(Option<Ending>),
    Ask(Question),
    /// inside the room, with the photograph in your hand
    Room,
    Passenger,
    Night,
}

#[derive(Default)]
pub(super) struct Menu {
    pub open: bool,
    at: usize,
}

const MEMORY_NAMES: [(Memory, &str); MEMORIES] = [
    (Memory::Tape, "THE TAPE"),
    (Memory::Voice, "THE CALL"),
    (Memory::Photo, "THE PHOTOGRAPH"),
    (Memory::Receipt, "THE RECEIPT"),
    (Memory::Name, "YOUR NAME"),
    (Memory::Drawing, "THE DRAWING"),
];

fn lines() -> Vec<(String, Do)> {
    let mut all = Vec::new();
    let mut add = |name: &str, what: Do| all.push((name.to_string(), what));
    add("- - THINGS - -", Do::Nothing);
    add("OPEN THE WHOLE ROAD", Do::FreeRoad);
    add("FILL THE TANK", Do::Fuel);
    add("EMPTY THE TANK", Do::NoFuel);
    add("A FULL CAN IN YOUR HAND", Do::Can);
    add("GET OUT, EVEN IF YOU SHOULDN'T", Do::Stand);
    add("BREAK THE COUNTER, OR FIX IT", Do::Counter);
    add("SOMEONE BEHIND YOU", Do::Behind);
    add("SOMEONE WANTS YOUR CAR", Do::Thief);
    add("- - STORY - -", Do::Nothing);
    add("THE ROOM CLOSES", Do::Room);
    add("SOMEONE ON THE BACK SEAT", Do::Passenger);
    add("THE REAL ROAD", Do::Night);
    for (question, name) in [
        (Question::There, "ARE WE THERE YET?"),
        (Question::People, "WHY DO THEY LOOK AT US?"),
        (Question::Toll, "HE ASKED FOR MY NAME"),
        (Question::Asleep, "YOUR EYES ARE CLOSED"),
    ] {
        add(name, Do::Ask(question));
    }
    add("- - PLACES - -", Do::Nothing);
    for (i, name) in [
        "THE BUS STOP",
        "GAS STATION 1",
        "THE PHONE",
        "THE MOTEL",
        "GAS STATION 2",
        "THE TOLL",
        "THE HOUSE",
        "GAS STATION 3",
        "THE CRASH",
    ]
    .into_iter()
    .enumerate()
    {
        add(name, Do::Place(i as i32));
    }
    add("BEHIND THE START", Do::Place(-1));
    for (i, name) in ["THE TREE", "THE BED", "THE DOOR"].into_iter().enumerate() {
        add(&format!("{name} IN THE ROAD"), Do::Barrier(i));
    }
    add("- - LANDS - -", Do::Nothing);
    for (name, z) in [
        ("WOODS", 180.0),
        ("FIELDS", 1130.0),
        ("MARSH", 1500.0),
        ("FROST", 1900.0),
        ("WIRES", 2760.0),
        ("BLOOM", 3520.0),
        ("ASH", 4000.0),
    ] {
        add(name, Do::Meters(z));
    }
    add("- - ANOMALIES - -", Do::Nothing);
    for kind in sights::Kind::ALL {
        add(&format!("{kind:?}").to_uppercase(), Do::Sight(kind));
    }
    add("- - MEMORIES - -", Do::Nothing);
    for (memory, name) in MEMORY_NAMES {
        add(name, Do::Remember(memory));
    }
    add("- - PIECES - -", Do::Nothing);
    for part in Part::ALL {
        add(part.name(), Do::Part(part));
    }
    add("FORGET EVERYTHING", Do::Forget);
    add("- - ENDINGS - -", Do::Nothing);
    for ending in Ending::ALL {
        add(ending.name(), Do::End(ending));
    }
    add("- - WAKE UP AFTER - -", Do::Nothing);
    add("NOTHING, THE FIRST TIME", Do::Dream(None));
    for ending in Ending::ALL {
        add(ending.name(), Do::Dream(Some(ending)));
    }
    all
}

impl Game {
    /// what is left of the keys after the menu has used them
    pub(super) fn use_menu(&mut self, input: &Input) -> Input {
        if input.was_pressed(KeyCode::F1) {
            self.menu.open = !self.menu.open;
            self.menu.at = self.menu.at.max(1);
            self.sound.play(Event::Click);
        }
        if !self.menu.open {
            return input.clone();
        }
        let all = lines();
        let pressed = |one: KeyCode, other: KeyCode| {
            (input.was_pressed(one) || input.was_pressed(other)) as usize
        };
        let count = all.len();
        let mut at = self.menu.at;
        // left and right jump to the next title
        if input.was_pressed(KeyCode::ArrowRight) || input.was_pressed(KeyCode::ArrowLeft) {
            let step = if input.was_pressed(KeyCode::ArrowRight) {
                1
            } else {
                count - 1
            };
            // going back, the first title found is the one of this part
            let mut titles = if step == 1 { 1 } else { 2 };
            while titles > 0 {
                at = (at + step) % count;
                titles -= matches!(all[at].1, Do::Nothing) as usize;
            }
            at += 1;
        }
        let down = pressed(KeyCode::ArrowDown, KeyCode::KeyS);
        let up = pressed(KeyCode::ArrowUp, KeyCode::KeyW);
        at = (at + down + count - up) % count;
        if matches!(all[at].1, Do::Nothing) {
            at = if up == 1 {
                (at + count - 1) % count
            } else {
                at + 1
            };
        }
        self.menu.at = at;
        if pressed(KeyCode::Enter, KeyCode::KeyE) == 1 {
            self.menu.open = false;
            self.sound.play(Event::Click);
            self.make(all[at].1);
        }
        // the head can still move
        Input {
            mouse_x: input.mouse_x,
            mouse_y: input.mouse_y,
            ..Input::default()
        }
    }

    /// sitting in the car, stopped at a point of the trip
    pub(super) fn go(&mut self, z: f32) {
        (self.table, self.lost, self.swerve) = (None, None, None);
        (self.resting, self.blink, self.behind) = (None, None, None);
        self.on_phone = false;
        self.thief = Thief::Away;
        self.night = None;
        (self.sleepy, self.cold.1) = (0.0, 0.0);
        if matches!(self.room, Room::Shut(_)) {
            self.room = Room::Open;
        }
        self.title = 0.0;
        self.story.reset();
        self.fade = 0.0;
        self.car.speed = 0.0;
        self.car.put(z);
        self.player.sit_in_car();
        (self.camera.look, self.camera.pitch) = (0.0, 0.0);
        self.fuel_until = self.fuel_until.max(z + 1.5 * APART);
        self.reached = self.reached.max(z);
        self.places.clear();
    }

    /// any line of the menu, from 0 to 1
    #[cfg(test)]
    pub(super) fn make_any(&mut self, pick: f32) {
        let all = lines();
        self.make(all[(pick * (all.len() - 1) as f32) as usize].1);
    }

    fn make(&mut self, what: Do) {
        match what {
            Do::Nothing => {}
            Do::Place(index) => self.go(index as f32 * APART - 16.0),
            Do::Barrier(number) => {
                if let Some(closed) = Barrier::all().into_iter().nth(number) {
                    self.barriers[number] = closed;
                }
                self.go(self.barriers[number].z - 22.0);
            }
            Do::Meters(z) => self.go(z),
            Do::Sight(kind) => {
                // some of them are only in one land, look for it
                let z = sights::home(kind).unwrap_or(self.here().z);
                let at = self.sights.ask(kind, z);
                self.go(at - 26.0);
            }
            Do::FreeRoad => {
                for (memory, _) in MEMORY_NAMES {
                    self.remember(memory);
                }
                self.fuel_until = f32::INFINITY;
                for barrier in &mut self.barriers {
                    barrier.done_part = 1.0;
                }
            }
            Do::Remember(memory) => self.remember(memory),
            Do::Part(part) => {
                if !self.has(part) {
                    self.parts.push((part, false));
                }
            }
            Do::Forget => {
                self.parts.clear();
                self.story.found.clear();
                self.story.answers.clear();
                (self.story.lies, self.leaned) = (0, 0);
                self.passenger = None;
                self.places.clear();
            }
            Do::Fuel => self.fuel_until = f32::INFINITY,
            Do::NoFuel => self.fuel_until = self.car.position - 1.0,
            Do::Can => self.can = Some(((self.car.position / APART) as i32, true)),
            Do::Stand => {
                if self.player.is_driving() {
                    self.player.leave_car(&mut self.car, &mut self.camera);
                }
            }
            Do::Counter => self.broken_counter = !self.broken_counter,
            Do::Ask(question) => {
                self.passenger = Some(self.passenger.unwrap_or(0.0));
                self.story.ask(question);
            }
            Do::Night => self.begin_night(),
            Do::Passenger => self.passenger = Some(0.0),
            Do::Room => {
                self.go(3.0 * APART - 16.0);
                self.make(Do::Stand);
                self.room = Room::Open;
                self.build_world();
                let inside = self.places.first().map(|place| place.inside_room());
                if let Some(at) = inside {
                    self.player.put(at.x, at.z);
                }
                self.lock_in();
            }
            Do::Behind => self.appear_behind(Who::Long, 2.4, 2.6),
            Do::Thief => {
                self.make(Do::Stand);
                self.thief = Thief::Trying(0.0);
                self.sound.play(Event::Handle);
            }
            Do::End(ending) => {
                self.go(self.car.position);
                self.finish(ending);
            }
            Do::Dream(last) => {
                self.dreams = last.into_iter().collect();
                self.story.found.clear();
                self.again();
            }
        }
    }

    fn remember(&mut self, memory: Memory) {
        if !self.story.found.contains(&memory) {
            self.story.found.push(memory);
        }
        // the places are built again without it
        self.places.clear();
    }

    pub(super) fn draw_menu(&self, pixels: &mut [u32]) {
        if !self.menu.open {
            return;
        }
        let all = lines();
        pocket::darken(pixels, self.width, 0..LETTER * 34, LINE * (LINES + 2));
        let first = self
            .menu
            .at
            .saturating_sub(LINES / 2)
            .min(all.len() - LINES);
        for (i, (name, what)) in all.iter().enumerate().skip(first).take(LINES) {
            let y = 4 + (i - first) * LINE;
            let color = match what {
                Do::Nothing => TITLE,
                _ if i == self.menu.at => TEXT,
                _ => SOFT,
            };
            if i == self.menu.at {
                write(pixels, self.width, (4, y), ">", TEXT);
            }
            write(pixels, self.width, (4 + LETTER * 2, y), name, color);
        }
        let y = 6 + LINES * LINE;
        write(
            pixels,
            self.width,
            (4, y),
            "ARROWS  MOVE   ENTER  DO IT",
            SOFT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HEIGHT, WIDTH};

    /// choose everything there is, and play a bit after each one
    #[test]
    fn everything_in_the_menu_can_be_chosen() {
        let mut pixels = vec![0; WIDTH * HEIGHT];
        for (name, what) in lines() {
            for letter in name.chars().filter(|letter| *letter != ' ') {
                assert_ne!(
                    crate::text::squares(letter).count(),
                    0,
                    "{letter} in {name}"
                );
            }
            let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
            game.title = 0.0;
            game.make(what);
            for _ in 0..20 {
                game.update(&Input::default(), 0.05);
            }
            game.draw(&mut pixels);
            let sight = game.sights.asked.map(|asked| asked.1);
            if let Do::Sight(kind) = what {
                assert_eq!(sight, Some(kind));
                assert!(
                    game.sights
                        .near
                        .iter()
                        .any(|s| Some(s.at.z) == game.sights.asked_at())
                );
            }
        }
    }

    #[test]
    fn the_menu_moves_and_closes() {
        let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
        let press = |key: KeyCode| Input {
            pressed: [key].into(),
            ..Input::default()
        };
        game.update(&press(KeyCode::F1), 0.02);
        for key in [
            KeyCode::ArrowDown,
            KeyCode::ArrowUp,
            KeyCode::ArrowRight,
            KeyCode::ArrowLeft,
        ] {
            for _ in 0..300 {
                game.update(&press(key), 0.02);
                assert!(!matches!(lines()[game.menu.at].1, Do::Nothing));
            }
        }
        game.menu.at = 1;
        game.update(&press(KeyCode::Enter), 0.02);
        assert!(!game.menu.open && game.story.remembers_everything());
    }
}
