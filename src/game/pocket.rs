use super::*;
use crate::parts::Part;
use crate::story::found_lines;
use std::ops::Range;

// what you have found: the pieces that go from one car to another, and the list with everything

/// how far the radar sees, in meters
const RANGE: f32 = 120.0;
/// from here on, there is a dot behind you
const FOLLOWED: f32 = 0.4;
/// and from here on it doesn't stay outside
const INSIDE: f32 = 0.8;
/// how long it needs to reach you, in seconds
const CHASE: f32 = 26.0;

/// memories with their hint
const HINTS: [(Memory, &str, &str); MEMORIES] = [
    (Memory::Tape, "THE TAPE", "A COUNTER"),
    (Memory::Voice, "THE CALL", "IT IS RINGING"),
    (Memory::Photo, "THE PHOTOGRAPH", "A ROOM FOR ONE"),
    (Memory::Receipt, "THE RECEIPT", "THE SAME COUNTER"),
    (Memory::Name, "YOUR NAME", "HE HAS IT"),
    (Memory::Drawing, "THE DRAWING", "HOME"),
];

/// where the thing you look at is, in pixels
const PANEL: usize = 180;
const WIDE: usize = 198;
const HIGH: usize = 100;
const TOP: usize = 18;
/// how much a thing turns with each step of the mouse
const TURN: f32 = 0.006;
/// what you have not found
const UNKNOWN: &str = "? ? ?";
const SHAPE: u32 = 0x003C_3A48;

/// one line of the list
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Part(Part),
    Memory(Memory),
    Said(Question),
}

/// the list while it is open
#[derive(Default)]
pub(super) struct Pocket {
    pub(super) at: usize,
    pub(super) page: usize,
    /// how you have turned what you look at
    heading: f32,
    pitch: f32,
    time: f32,
    /// the dream when you opened it, already dark
    behind: Vec<u32>,
}

impl Game {
    pub(super) fn has(&self, part: Part) -> bool {
        self.parts.iter().any(|found| found.0 == part)
    }

    pub(super) fn take_part(&mut self, part: Part) {
        if part.needs().is_some_and(|tool| !self.has(tool)) {
            self.sound.play(Event::Knock);
            self.story.tell(&[
                "it is screwed in. my nails are not enough.",
                "i need a screwdriver.",
            ]);
            return;
        }
        self.parts.push((part, false));
        self.forget(Use::Part(part));
        self.sound.play(Event::Take);
        self.story.tell(part.taken());
    }

    /// what you carry becomes a part of your car when you sit in it
    pub(super) fn install_parts(&mut self) {
        if !self.player.is_driving() || self.story.is_talking() {
            return;
        }
        let new = |found: &&mut (Part, bool)| !found.1 && found.0 != Part::Screwdriver;
        if let Some(found) = self.parts.iter_mut().find(new) {
            found.1 = true;
            self.sound.play(Event::Click);
            self.story.say(found.0.installed());
        }
    }

    /// put in the car what it has now
    pub(super) fn update_parts(&mut self) {
        let works = |part: Part| self.parts.contains(&(part, true));
        let (lamps, radar) = (works(Part::Lamps), works(Part::Radar));
        self.car.lamps = lamps;
        self.car.radar = radar.then(|| self.dots());
    }

    /// everything around the car, seen from above: 1 is the edge of the screen
    fn dots(&self) -> Vec<(f32, f32)> {
        let (basis, car) = (self.car.basis(), self.car.at());
        let crowds = self.crowds().map(|crowd| crowd.center);
        let sights = self.sights.near.iter().map(|sight| sight.at);
        let places = self.places.iter().map(|place| place.bench());
        let mut dots: Vec<(f32, f32)> = crowds
            .chain(sights)
            .chain(places)
            .map(|at| {
                let seen = basis.undo(at - car);
                (seen.x / RANGE, seen.z / RANGE)
            })
            .filter(|(x, y)| x.hypot(*y) < 0.95)
            .collect();
        // nothing in the road casts this one
        let strange = strangeness(car.z);
        if strange > INSIDE {
            dots.push((0.09, 0.0));
        } else if strange > FOLLOWED {
            let left = 1.0 - (self.time / CHASE).fract();
            dots.push((0.0, -left * 0.9));
        }
        dots
    }

    /// everything there is to find, the questions only when they have been asked
    fn items(&self) -> Vec<Item> {
        let asked = Question::ALL
            .into_iter()
            .filter(|&one| self.story.has_answered(one));
        let parts = Part::ALL.map(Item::Part).into_iter();
        parts
            .chain(HINTS.map(|(memory, ..)| Item::Memory(memory)))
            .chain(asked.map(Item::Said))
            .collect()
    }

    fn is_known(&self, item: Item) -> bool {
        match item {
            Item::Part(part) => self.has(part),
            Item::Memory(memory) => self.story.found.contains(&memory),
            // only the truth is written down
            Item::Said(question) => self.story.was_honest(question),
        }
    }

    /// what can be read about something, in the language of the player and as wide as the panel
    fn pages(&self, item: Item) -> Vec<Vec<String>> {
        let known = self.is_known(item);
        let lines: Vec<&str> = match item {
            Item::Part(part) if known => {
                let installed = self.parts.contains(&(part, true));
                let after = part.installed().iter().filter(|_| installed);
                // the third line of the screwdriver is about this list
                part.taken().iter().take(2).chain(after).copied().collect()
            }
            Item::Part(part) if self.can_be_taken(part) => vec![part.hint()],
            Item::Part(_) => Vec::new(),
            Item::Memory(memory) if known => found_lines(memory).to_vec(),
            Item::Memory(memory) => vec![hint(memory).2],
            Item::Said(question) => {
                let mut lines = question.lines().to_vec();
                if known {
                    lines.push(question.answers()[1]);
                    lines.extend(question.reply(true));
                }
                lines
            }
        };
        let rows: Vec<String> = lines.iter().flat_map(|line| wrap(said(line))).collect();
        let high = if matches!(item, Item::Said(_)) { 14 } else { 7 };
        rows.chunks(high).map(<[String]>::to_vec).collect()
    }

    /// nothing comes out of a car without its tool
    fn can_be_taken(&self, part: Part) -> bool {
        part.needs().is_none_or(|tool| self.has(tool))
    }

    /// true while it is open, the dream waits
    pub(super) fn use_pocket(&mut self, input: &Input, dt: f32) -> bool {
        let tab = input.was_pressed(KeyCode::Tab);
        let Some(mut pocket) = self.pocket.take() else {
            let awake = self.title <= 0.0 && self.story.ending.is_none() && !self.is_paused();
            if !tab || !awake {
                return false;
            }
            self.pocket = Some(Pocket::default());
            self.pocket_known = true;
            self.sound.play(Event::Click);
            return true;
        };
        if tab || input.was_pressed(KeyCode::Escape) {
            self.sound.play(Event::Click);
            return true;
        }
        let pressed = |one, other| input.was_pressed(one) || input.was_pressed(other);
        let down = pressed(KeyCode::ArrowDown, KeyCode::KeyS) as usize;
        let up = pressed(KeyCode::ArrowUp, KeyCode::KeyW) as usize;
        let items = self.items();
        let at = (pocket.at + down + items.len() - up) % items.len();
        if at != pocket.at {
            // the next one is seen from the front again
            pocket = Pocket {
                at,
                behind: pocket.behind,
                ..Pocket::default()
            };
            self.sound.play(Event::Click);
        }
        let pages = self.pages(items[at]).len();
        if pressed(KeyCode::KeyE, KeyCode::Enter) && pages > 1 {
            pocket.page = (pocket.page + 1) % pages;
            self.sound.play(Event::Click);
        }
        let held = |one, other| (input.is_key_down(one) || input.is_key_down(other)) as i32 as f32;
        let side =
            held(KeyCode::ArrowRight, KeyCode::KeyD) - held(KeyCode::ArrowLeft, KeyCode::KeyA);
        let (across, high) = self.settings.mouse_speed();
        pocket.time += dt;
        pocket.heading -= input.mouse_x * across * TURN + side * 2.5 * dt;
        pocket.pitch = (pocket.pitch - input.mouse_y * high * TURN).clamp(-1.3, 1.3);
        self.pocket = Some(pocket);
        true
    }

    /// the last picture of the dream stays behind the list
    pub(super) fn open_pocket(&mut self, pixels: &mut [u32]) {
        if let Some(pocket) = &mut self.pocket {
            darken(pixels, self.width, 0..self.width, self.height);
            pocket.behind = pixels.to_vec();
        }
    }

    /// everything there is to find, and next to it what you have chosen. True if it is drawn
    pub(super) fn draw_pocket(&self, pixels: &mut [u32]) -> bool {
        let open = self.pocket.as_ref();
        let Some(pocket) = open.filter(|pocket| !pocket.behind.is_empty()) else {
            return false;
        };
        pixels.copy_from_slice(&pocket.behind);
        let items = self.items();
        let mut y = 4;
        for (i, &item) in items.iter().enumerate() {
            let title = match item {
                Item::Part(Part::Screwdriver) => Some("WHAT YOU HAVE"),
                Item::Memory(Memory::Tape) => Some("WHAT YOU REMEMBER"),
                Item::Said(_) if !matches!(items[i - 1], Item::Said(_)) => {
                    Some("WHAT YOU HAVE SAID")
                }
                _ => None,
            };
            if let Some(title) = title {
                y += if i > 0 { LINE / 2 } else { 0 };
                write(pixels, self.width, (8, y), title, TITLE);
                y += LINE;
            }
            let color = if i == pocket.at { TEXT } else { SOFT };
            if i == pocket.at {
                write(pixels, self.width, (8, y), ">", TEXT);
            }
            write(pixels, self.width, (20, y), self.name(item), color);
            y += LINE;
        }

        let item = items[pocket.at];
        let known = self.is_known(item);
        let mut center = |y: usize, text: &str, color: u32| {
            let text = said(text);
            let left = PANEL + (WIDE - text.chars().count() * LETTER) / 2;
            write(pixels, self.width, (left, y), text, color);
        };
        let mut row = match item {
            // it is too long to be a title, it is with the rest of the words
            Item::Said(_) => 40,
            _ => {
                center(4, self.name(item), if known { TITLE } else { SOFT });
                TOP + HIGH + 4
            }
        };
        let pages = self.pages(item);
        for line in pages.get(pocket.page).into_iter().flatten() {
            center(row, line, if known { TEXT } else { SOFT });
            row += LINE;
        }
        if matches!(item, Item::Said(_)) && !known {
            center(row, UNKNOWN, SOFT);
        }
        let mut keys = format!("W S  {}   ", said("CHOOSE"));
        if !matches!(item, Item::Said(_)) {
            keys += &format!("{}  {}   ", said("MOUSE"), said("TURN IT"));
        }
        if pages.len() > 1 {
            let (page, all) = (pocket.page + 1, pages.len());
            keys += &format!("E  {} {page}/{all}   ", said("READ ON"));
        }
        keys += &format!("TAB  {}", said("CLOSE"));
        write_centered(pixels, self.width, self.height - LINE + 2, &keys, SOFT);
        self.draw_item(pixels, pocket, item);
        true
    }

    fn name(&self, item: Item) -> &'static str {
        match item {
            _ if !self.is_known(item) => UNKNOWN,
            Item::Part(part) => part.name(),
            Item::Memory(memory) => hint(memory).1,
            Item::Said(question) => question.answers()[1],
        }
    }

    /// the thing itself in the middle of the panel, only its shape if you don't have it
    fn draw_item(&self, pixels: &mut [u32], pocket: &Pocket, item: Item) {
        // most of them look at z, and their front has to look at you
        let (model, front) = match item {
            Item::Part(part) if !self.can_be_taken(part) => return,
            Item::Part(Part::Screwdriver) => (furniture::screwdriver(), PI * 0.62),
            Item::Part(Part::Radar) => (car::radar(&[(0.0, 0.0), (0.3, 0.4)]), 0.0),
            Item::Part(Part::Lamps) => (furniture::fog_lamps(0.26), PI),
            Item::Memory(Memory::Voice) => (yourself::handset(), PI * 0.7),
            Item::Memory(Memory::Name) => (name_card(), PI),
            Item::Memory(memory) => (furniture::memory(memory), PI),
            Item::Said(_) => return,
        };
        let corners = || model.triangles.iter().flat_map(|one| one.corners);
        let (mut low, mut top) = (
            Vec3::default() + vec3(9.0, 9.0, 9.0),
            vec3(-9.0, -9.0, -9.0),
        );
        for at in corners() {
            low = vec3(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z));
            top = vec3(top.x.max(at.x), top.y.max(at.y), top.z.max(at.z));
        }
        let middle = low.lerp(top, 0.5);
        let size = corners()
            .map(|at| (at - middle).length())
            .fold(0.0, f32::max);
        // the ball around it fills the panel from any side
        let mut screen = Screen::new(WIDE, HIGH, 300.0);
        let far = size * screen.focal / (HIGH as f32 * 0.5);
        let swing = (pocket.time * 0.8).sin() * 0.3;
        let turn =
            Basis::new(0.0, pocket.pitch).turn(&Basis::new(front + pocket.heading + swing, 0.0));
        let view = View {
            // high enough to have nothing under it
            eye: vec3(0.0, 3.0, 0.0),
            basis: Basis::new(0.0, 0.0),
            bend: 0.0,
        };
        let at = view.eye + vec3(0.0, 0.0, far) - turn.apply(middle);
        screen.model(&view, &model, at, &turn);
        let lamp = Light {
            at: view.eye + vec3(-size * 2.0, size * 2.5, far - size * 4.0),
            color: vec3(1.6, 1.5, 1.35),
            reach: size * 14.0,
            beam: None,
            haze: 0.0,
        };
        let mut mood = Mood::at(0.0);
        mood.ambient = vec3(0.45, 0.45, 0.5);
        let mut lit = vec![0; WIDE * HIGH];
        resolve(
            &screen,
            &view,
            &[lamp],
            &mood,
            &self.palette,
            (0.0, 0.0),
            &mut lit,
        );
        let known = self.is_known(item);
        for (i, color) in lit.into_iter().enumerate() {
            if screen.closeness[i] > 0.0 {
                let at = (TOP + i / WIDE) * self.width + PANEL + i % WIDE;
                pixels[at] = if known { color } else { SHAPE };
            }
        }
    }
}

fn hint(memory: Memory) -> (Memory, &'static str, &'static str) {
    HINTS[HINTS.iter().position(|one| one.0 == memory).unwrap_or(0)]
}

/// a name is not a thing, but he had it written down
fn name_card() -> Model {
    let mut card = Model::default();
    let ink = PAINT | 0x00201C28;
    let mut mark = |at: (f32, f32), size: (f32, f32), color: u32| {
        card.block(vec3(at.0, at.1, 0.002), vec3(size.0, size.1, 0.001), color);
    };
    mark((0.0, 0.015), (0.08, 0.007), PAINT | 0x00902C28);
    mark((0.0, -0.014), (0.07, 0.001), ink);
    // a name that can't be read
    let letters = [0.012, 0.007, 0.014, 0.007, 0.007, 0.011, 0.007];
    for (i, high) in letters.into_iter().enumerate() {
        mark((-0.027 + i as f32 * 0.009, -0.01), (0.006, high), ink);
    }
    card.block(
        vec3(0.0, -0.0275, 0.0),
        vec3(0.09, 0.055, 0.002),
        PAINT | 0x00E8E4D8,
    );
    card
}

/// a text in rows that fit in the panel
fn wrap(text: &str) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in text.split_whitespace() {
        let row = rows.last_mut().unwrap();
        let long = row.chars().count() + 1 + word.chars().count();
        if row.is_empty() {
            *row = word.to_string();
        } else if long * LETTER <= WIDE {
            *row += &format!(" {word}");
        } else {
            rows.push(word.to_string());
        }
    }
    rows
}

/// a dark piece of the top to write on
pub(super) fn darken(pixels: &mut [u32], width: usize, columns: Range<usize>, high: usize) {
    for row in pixels.chunks_mut(width).take(high) {
        for pixel in &mut row[columns.clone()] {
            // a quarter of its light
            *pixel = (*pixel >> 2) & 0x003F_3F3F;
        }
    }
}
