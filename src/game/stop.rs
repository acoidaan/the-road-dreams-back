use super::*;
use crate::car;
use crate::oddities;
use crate::settings::{LANGUAGES, Setting};
use crate::spanish::said;
use std::f32::consts::FRAC_PI_2;

// the menu is the stop where every dream starts. Each thing that can be chosen is a thing of the
// stop, and it changes with how the last dream ended and with what you remember

/// the paper of the options has all of them except the language, that has its own, and the keys
const KEYS_LINE: usize = Setting::ALL.len() - 1;

const INK: u32 = 0x00201C28;
const RED: u32 = 0x00A02018;
const FADED: u32 = 0x00605868;
const PAPER: u32 = 0x00E8E4D8;

/// how long the eye takes to go to a paper, and to the road, in seconds
const LOOK_TIME: f32 = 0.9;
const TURN_TIME: f32 = 1.3;
/// how long it takes to close the eyes and wake up, in seconds
const SLEEP_TIME: f32 = 1.3;
/// where the bus starts, and where it is lost again, in meters from the stop
const BUS_START: f32 = -88.0;
const BUS_END: f32 = 90.0;
/// where it waits when everything goes backwards
const BUS_WAITS: f32 = -6.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Page {
    List,
    /// everything will be lost, so it asks first
    NewGame,
    Options,
    /// the list of the keys, over the options
    Keys,
    Language,
    /// the bus comes
    Leave,
    /// you close your eyes in front of the stop and open them inside. True to forget everything
    Wake(bool),
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Page::NewGame => "NEW GAME",
            Page::Options => "OPTIONS",
            Page::Language => "LANGUAGE",
            Page::Leave => "LEAVE",
            _ => "CONTINUE",
        }
    }
}

/// where the eye is, and the point it looks at
type Eyes = (Vec3, Vec3);

pub(super) struct Stop {
    page: Page,
    /// line of the list, and line of the paper
    chosen: usize,
    line: usize,
    /// where the eye was when the page changed, and seconds since then
    from: Eyes,
    eyes: Eyes,
    since: f32,
    /// seconds since the stop was seen for the first time
    time: f32,
    /// where the bus is, and how fast it goes
    bus: (f32, f32),
    /// where the car was, it is not in the way of the bus
    parked: f32,
    /// what the last dream and your memories have left here
    things: Model,
    lights: Vec<Light>,
    people: Vec<Figure>,
}

impl Game {
    /// the game starts here, but not the dream
    pub fn wait_at_the_stop(&mut self) {
        let parked = self.car.offset;
        let Some(place) = self.places.first() else {
            return;
        };
        self.car.offset = place.point(-3.1, 0.0, 0.0).x;
        let eyes = eyes_of(place, Page::List);
        let mut stop = Stop {
            page: Page::List,
            chosen: 0,
            line: 0,
            from: eyes,
            eyes,
            since: LOOK_TIME,
            time: 0.0,
            bus: (BUS_START, 21.0),
            parked,
            things: Model::default(),
            lights: Vec::new(),
            people: Vec::new(),
        };
        stop.leave_dream(place, self.dreams.last().copied());
        stop.leave_memories(place, &self.story.found);
        if self.goes_backwards() {
            // the list is upside down, and it starts where it should
            stop.chosen = self.choices().len() - 1;
        }
        self.title = 0.0;
        self.story.say(&[]);
        self.stop = Some(stop);
    }

    fn goes_backwards(&self) -> bool {
        self.dreams.last() == Some(&Ending::Back)
    }

    fn choices(&self) -> Vec<Page> {
        let mut all = vec![
            Page::Wake(false),
            Page::NewGame,
            Page::Options,
            Page::Language,
            Page::Leave,
        ];
        if self.dreams.is_empty() && self.kept() == Kept::default() {
            // there is nothing to go on with
            all.remove(0);
        }
        if self.goes_backwards() {
            all.reverse();
        }
        all
    }

    /// true while the menu is open
    pub(super) fn use_stop(&mut self, input: &Input, dt: f32) -> bool {
        let Some(mut stop) = self.stop.take() else {
            return false;
        };
        self.time += dt;
        stop.time += dt;
        stop.since += dt;
        let page = stop.page;
        let spanish = self.settings.spanish;
        self.use_page(&mut stop, input);
        if self.settings.spanish != spanish {
            // everything that is written has to be built again
            spanish::choose(!spanish);
            self.places.clear();
            self.sights.near.clear();
            let [.., door] = Barrier::all();
            self.barriers[2] = door;
        }
        if stop.page != page {
            stop.from = stop.eyes;
            stop.since = 0.0;
            stop.line = match stop.page {
                Page::Language => self.settings.spanish as usize,
                // back from the keys
                Page::Options if page == Page::Keys => KEYS_LINE,
                _ => 0,
            };
        }
        self.build_world();
        if let Some(place) = self
            .places
            .first()
            .filter(|_| self.settings.spanish != spanish)
        {
            (stop.things, stop.lights, stop.people) = Default::default();
            stop.leave_dream(place, self.dreams.last().copied());
            stop.leave_memories(place, &self.story.found);
        }
        self.update_sound();
        let backwards = self.goes_backwards();
        if stop.page == Page::Leave {
            self.drive_bus(&mut stop, backwards, dt);
        }
        if let Some(place) = self.places.first() {
            stop.look(place, backwards, dt);
        }
        match stop.page {
            Page::Wake(forget) if stop.since > SLEEP_TIME => {
                self.car.offset = stop.parked;
                self.enter_dream(forget);
            }
            _ => self.stop = Some(stop),
        }
        true
    }

    fn use_page(&mut self, stop: &mut Stop, input: &Input) {
        let pressed = |one, other| (input.was_pressed(one) || input.was_pressed(other)) as usize;
        let down = pressed(KeyCode::ArrowDown, KeyCode::KeyS);
        let up = pressed(KeyCode::ArrowUp, KeyCode::KeyW);
        let enter = pressed(KeyCode::Enter, KeyCode::KeyE) == 1;
        let back = input.was_pressed(KeyCode::Escape);
        let before = (stop.page, stop.chosen, stop.line, self.settings);
        let turn = |line: usize, count: usize| (line + down + count - up) % count;
        match stop.page {
            Page::List => {
                let choices = self.choices();
                stop.chosen = turn(stop.chosen, choices.len());
                if back {
                    let leave = choices.iter().position(|&one| one == Page::Leave);
                    stop.chosen = leave.unwrap_or(0);
                } else if enter {
                    stop.page = match choices[stop.chosen] {
                        Page::NewGame if choices.len() < 5 => Page::Wake(true),
                        page => page,
                    };
                }
            }
            Page::NewGame => {
                stop.line = turn(stop.line, 2);
                if back || enter {
                    stop.page = match stop.line {
                        1 if enter => Page::Wake(true),
                        _ => Page::List,
                    };
                }
            }
            Page::Options => {
                stop.line = turn(stop.line, KEYS_LINE + 1);
                if stop.line < KEYS_LINE {
                    self.change_setting(Setting::ALL[stop.line], input);
                } else if enter {
                    stop.page = Page::Keys;
                }
                if back {
                    stop.page = Page::List;
                }
            }
            Page::Keys if back || enter => stop.page = Page::Options,
            Page::Language => {
                stop.line = turn(stop.line, 2);
                self.settings.spanish = stop.line == 1;
                if back || enter {
                    stop.page = Page::List;
                }
            }
            // some people are in a hurry
            Page::Leave if back || enter => self.leaving = true,
            _ => {}
        }
        if before != (stop.page, stop.chosen, stop.line, self.settings) {
            self.sound.play(Event::Click);
        }
    }

    /// wake up on the bench, with what you had or with nothing
    fn enter_dream(&mut self, forget: bool) {
        if forget {
            let seed = (salted(self.time as i32, 136) * u32::MAX as f32) as u32;
            let (settings, time) = (self.settings, self.time);
            let sound = self.sound.clone();
            *self = Game::new(self.width, self.height, seed, sound, Vec::new());
            (self.settings, self.time, self.forgotten) = (settings, time, true);
        }
        self.title = 0.6;
        self.wake_up();
    }

    /// it looks like it is going to stop
    fn drive_bus(&mut self, stop: &mut Stop, backwards: bool, dt: f32) {
        let (z, speed) = &mut stop.bus;
        let before = *z;
        if backwards {
            // it was already here, and it goes back to where it came from
            let time = (stop.since - 1.7).max(0.0);
            *z = BUS_WAITS - 5.2 * time * time;
            *speed = 10.4 * time;
            if stop.since >= 1.6 && stop.since - dt < 1.6 {
                self.sound.play(Event::CarDoor);
            }
            self.leaving |= *z < BUS_START;
        } else {
            let wanted = match *z {
                z if z < -34.0 => 21.0,
                z if z < -1.0 => 6.5,
                _ => 24.0,
            };
            let change = if wanted < *speed { 11.0 } else { 9.0 } * dt;
            *speed += (wanted - *speed).clamp(-change, change);
            *z += *speed * dt;
            if before < -26.0 && *z >= -26.0 {
                self.sound.play(Event::Skid);
            }
            self.leaving |= *z > BUS_END;
        }
        let close = (1.0 - z.abs() / 95.0).max(0.0);
        self.sound.engine.set(1.0);
        self.sound.speed.set((*speed / 17.0).min(1.3));
        self.sound.car.set(close.powf(1.6));
    }

    /// what the stop adds to the world: things, lights and people
    pub(super) fn stop_things(&self) -> (Model, Vec<Light>, Vec<Figure>) {
        let Some((stop, place)) = self.stop.as_ref().zip(self.places.first()) else {
            return Default::default();
        };
        let (mut things, mut lights) = (stop.things.clone(), stop.lights.clone());
        let mut people = stop.people.clone();
        let steady = 0.8 + 0.2 * salted((self.time * 14.0) as i32, 5);
        for light in &mut lights {
            light.color = light.color * steady;
        }
        // the eye starts from the road, the bus is there once it has moved
        if stop.page == Page::Leave && stop.since > TURN_TIME * 0.7 {
            let (bus, lamps, riders) = bus_at(stop.bus.0, place.side());
            things.add(&bus, Vec3::default(), &Basis::new(0.0, 0.0));
            lights.extend(lamps);
            people.extend(riders);
        }
        // a paper stays written until the eye has gone
        let near = |page: Page| {
            let (at, _, d) = paper_of(place, page);
            stop.page == page || (stop.eyes.0 - at).length() < d * 3.0
        };
        let focal = self.screens[0].focal;
        let mut write = |page: Page, lines: &[(String, u32)], size: (f32, f32), color: u32| {
            // the options are many, their letters are half as big
            let dot = if page == Page::Options { 1.0 } else { 2.0 };
            let (at, turn, d) = paper_of(place, page);
            things.add(
                &paper(lines, size, dot * (d - 0.008) / focal, color),
                at,
                &turn,
            );
        };
        let pick = |line: usize, text: String, ink: u32| {
            if line == stop.line {
                (format!("> {text} <"), RED)
            } else {
                (text, ink)
            }
        };
        let plain = |text: &str, ink: u32| (said(text).to_string(), ink);
        if near(Page::NewGame) && !matches!(stop.page, Page::Wake(_)) {
            let lines = [
                plain("FORGET", INK),
                plain("EVERYTHING?", INK),
                plain("", INK),
                pick(0, said("NO").to_string(), FADED),
                pick(1, said("YES").to_string(), FADED),
            ];
            write(Page::NewGame, &lines, (0.37, 0.5), 0x00A8A08C);
            let (at, turn, _) = paper_of(place, Page::NewGame);
            lights.push(glow(
                at + turn.forward * 0.5 + UP * 0.3,
                vec3(0.5, 0.46, 0.34),
                1.4,
            ));
        }
        if stop.page == Page::Keys {
            // the keys are written over it
            write(Page::Options, &[], (0.52, 0.7), PAPER);
        } else if near(Page::Options) {
            let mut lines = vec![plain("LINE 23", FADED), plain("", INK)];
            for (i, &one) in Setting::ALL[..KEYS_LINE].iter().enumerate() {
                let line = format!("{}  {}", said(one.name()), self.settings.value(one));
                lines.push(pick(i, line, INK));
            }
            lines.push(pick(KEYS_LINE, said("CONTROLS").to_string(), INK));
            lines.extend([plain("", INK), plain("4:12", FADED)]);
            write(Page::Options, &lines, (0.52, 0.7), PAPER);
        }
        if near(Page::Language) {
            let lines = [
                pick(0, LANGUAGES[0].to_string(), INK),
                pick(1, LANGUAGES[1].to_string(), INK),
            ];
            write(Page::Language, &lines, (0.72, 0.5), PAPER);
        }
        (things, lights, people)
    }

    /// true if it is open, then nothing else is written
    pub(super) fn draw_stop(&self, pixels: &mut [u32]) -> bool {
        let Some(stop) = &self.stop else {
            return false;
        };
        if stop.page == Page::Keys {
            pocket::darken(pixels, self.width, 0..self.width, self.height);
            self.write_keys(pixels, 3);
        }
        // the words are there when the eye is
        if stop.page == Page::List && stop.since >= LOOK_TIME * 0.65 {
            let backwards = self.goes_backwards();
            let turn = |text: &str, back: bool| -> String {
                if back {
                    text.chars().rev().collect()
                } else {
                    text.to_string()
                }
            };
            let mut title = ["THE ROAD", "DREAMS BACK"];
            if backwards {
                title.reverse();
            }
            for (i, line) in title.into_iter().enumerate() {
                let at = (18, 18 + i * 26);
                write_big(pixels, self.width, at, 3, &turn(line, backwards), TEXT);
            }
            for (i, page) in self.choices().into_iter().enumerate() {
                let y = 128 + i * 14;
                let on = i == stop.chosen;
                if on {
                    let arrow = if backwards { "<" } else { ">" };
                    write(pixels, self.width, (18, y), arrow, TEXT);
                }
                // what you look at is always right
                let name = turn(said(page.name()), backwards && !on);
                write(
                    pixels,
                    self.width,
                    (30, y),
                    &name,
                    if on { TEXT } else { SOFT },
                );
            }
            let keys = said("W S  CHOOSE   E  TAKE IT");
            let left = self.width - 8 - keys.chars().count() * LETTER;
            write(
                pixels,
                self.width,
                (left, self.height - LINE - 3),
                keys,
                SOFT,
            );
        }
        self.close_eyes(pixels);
        true
    }
}

impl Stop {
    pub(super) fn view(&self) -> View {
        let gap = self.eyes.1 - self.eyes.0;
        View {
            eye: self.eyes.0,
            basis: Basis::new(gap.x.atan2(gap.z), gap.y.atan2(gap.x.hypot(gap.z))),
            bend: 0.0,
        }
    }

    /// 1 is completely open
    pub(super) fn lids(&self) -> f32 {
        let opened = (self.time / 0.7).min(1.0);
        match self.page {
            Page::Wake(_) => opened * (1.0 - self.since / SLEEP_TIME * 1.2).max(0.0),
            _ => opened,
        }
    }

    fn look(&mut self, place: &Place, backwards: bool, dt: f32) {
        let mut goal = eyes_of(place, self.page);
        let time = match self.page {
            Page::Leave => TURN_TIME,
            _ => LOOK_TIME,
        };
        if self.page == Page::Leave {
            if backwards {
                let far = smooth(((self.since - 2.6) / 1.6).clamp(0.0, 1.0));
                goal = (place.point(5.0, 1.5, -1.0), place.point(1.0, 1.55, -5.6));
                goal.1 = goal.1.lerp(place.point(0.8, 1.45, -11.0), far);
            } else if self.since > TURN_TIME {
                // the eyes follow it, a bit late
                let z = place.center.z + self.bus.0 + 1.5;
                let bus = vec3(road_center(z), road_height(z) + 1.5, z);
                self.eyes.1 = self.eyes.1.lerp(bus, 1.0 - (-dt * 7.0).exp());
                return;
            }
        }
        let k = smooth((self.since / time).min(1.0));
        self.eyes = (self.from.0.lerp(goal.0, k), self.from.1.lerp(goal.1, k));
    }

    /// what the last dream has left. The rest of it is already in the stop
    fn leave_dream(&mut self, place: &Place, last: Option<Ending>) {
        let feet = |x: f32, z: f32| {
            let at = place.point(x, 0.0, z);
            vec3(at.x, ground::ground_height(at.x, at.z), at.z)
        };
        let turned = |x: f32, z: f32| Basis::new((x * place.side()).atan2(z), 0.0);
        match last {
            Some(Ending::Field) => {
                let coats = [0x00503C38, 0x00404858, 0x00586450, 0x00685840];
                let spots = [(9.6, -3.9), (10.4, 3.4), (4.6, 3.2), (13.0, -1.0)];
                for (i, (x, z)) in spots.into_iter().enumerate() {
                    let at = feet(x, z);
                    let gap = self.eyes.0 - at;
                    let turn = Basis::new(gap.x.atan2(gap.z), 0.0);
                    self.things
                        .add(&oddities::scarecrow(coats[i], i == 2), at, &turn);
                }
            }
            Some(Ending::Chair) => {
                let at = place.point(5.3, 0.1, -0.2);
                for z in [-1.0, 1.0] {
                    let chair = furniture::chair();
                    self.things
                        .add(&chair, at + vec3(0.0, 0.0, z), &turned(0.0, -z));
                }
                let table = furniture::table(vec3(0.7, 0.74, 0.8));
                self.things.add(&table, at, &turned(0.0, 1.0));
                for (x, z) in [(-0.15, 0.1), (0.12, -0.12), (0.05, 0.22)] {
                    let foot = at + vec3(x, 0.74, z);
                    self.things.block(foot, vec3(0.04, 0.12, 0.04), TEXT);
                    let flame = foot + UP * 0.13;
                    self.things
                        .block(flame, vec3(0.025, 0.05, 0.025), GLOW | FLAME);
                }
                self.lights.push(Light {
                    haze: 0.8,
                    ..glow(at + UP * 1.1, vec3(1.3, 0.85, 0.4), 6.0)
                });
            }
            Some(Ending::Keeper) => {
                let (at, turn) = (feet(5.2, 4.6), turned(-0.8, -0.75));
                self.things.add(&car::outside(car::paint(last)), at, &turn);
                for x in [-0.6, 0.6] {
                    let lamp = at + turn.apply(vec3(x, 0.7, 2.2));
                    self.lights.push(Light {
                        haze: 1.0,
                        ..glow(lamp, vec3(1.0, 0.9, 0.6), 3.0)
                    });
                }
            }
            Some(Ending::Crash) => {
                let (at, turn) = (feet(4.9, 3.9), turned(-0.9, 0.5));
                let red = car::paint(Some(Ending::Keeper));
                oddities::broken_car(&mut self.things, red, &turn);
                for corner in self
                    .things
                    .triangles
                    .iter_mut()
                    .flat_map(|t| &mut t.corners)
                {
                    *corner += at;
                }
                self.lights
                    .push(glow(at + UP * 1.6, vec3(0.9, 0.3, 0.12), 4.0));
            }
            Some(Ending::Bed) => {
                let at = feet(4.7, 1.2);
                self.things.add(&furniture::bed(), at, &turned(-1.0, -0.25));
                let table = feet(5.2, -0.4);
                self.things
                    .add(&furniture::drawers(0.5, 0.55, 2), table, &turned(-1.0, 0.0));
                self.things.add(
                    &furniture::table_lamp(),
                    table + UP * 0.55,
                    &turned(-1.0, 0.0),
                );
                self.lights
                    .push(glow(table + UP * 1.0, vec3(1.2, 0.85, 0.45), 5.0));
            }
            Some(Ending::Stolen) => {
                // they have been waiting for years
                for (i, (x, z)) in [(4.3, -2.6), (4.9, 1.4), (4.4, 2.9)]
                    .into_iter()
                    .enumerate()
                {
                    self.people.push(Figure {
                        who: cast::ALL[(i * 5 + 2) % cast::NORMAL],
                        at: feet(x, z),
                        height: 1.62 + i as f32 * 0.09,
                        looking: Some(place.point(0.0, 0.0, z)),
                    });
                }
            }
            Some(Ending::Awake) => {
                // someone has come for you, and has left the light on
                let warm = vec3(1.5, 1.15, 0.7);
                self.lights
                    .push(glow(place.point(7.2, 2.0, 0.0), warm, 5.0));
            }
            Some(Ending::Seat) => self.people.push(Figure {
                who: Who::Child,
                at: place.point(5.4, 0.08, 0.2),
                height: cast::HEIGHT,
                looking: None,
            }),
            Some(Ending::Water) => {
                let umbrella = oddities::umbrella(0x00902C28);
                let (at, turn) = (place.point(5.6, 0.1, 1.5), turned(-0.8, 0.5));
                self.things.add(&umbrella, at, &turn);
            }
            _ => {}
        }
    }

    /// what you remember stays on the wall over the bench
    fn leave_memories(&mut self, place: &Place, found: &[Memory]) {
        let side = place.side();
        let wall = Basis::new(-side * FRAC_PI_2, 0.0);
        let bigger = |k: f32| Basis {
            right: wall.right * k,
            up: wall.up * k,
            forward: wall.forward * k,
        };
        for &memory in found {
            let (x, y, z, size) = match memory {
                Memory::Tape => (7.7, 0.62, -1.15, 2.0),
                Memory::Photo => (8.08, 1.42, -0.62, 2.0),
                Memory::Receipt => (8.08, 1.3, -1.35, 1.7),
                Memory::Drawing => (8.08, 1.4, 0.35, 1.9),
                Memory::Voice => {
                    let (call, home) = said("CALL HOME").split_once(' ').unwrap_or_default();
                    let lines = [(call.to_string(), INK), (home.to_string(), RED)];
                    let note = paper(&lines, (0.8, 0.46), 0.0195, 0x00E0D070);
                    self.things
                        .add(&note, place.point(8.08, 1.95, -1.05), &wall);
                    continue;
                }
                Memory::Name => {
                    let lines = [(said("IT IS ME").to_string(), RED)];
                    let note = paper(&lines, (0.86, 0.3), 0.0165, PAPER);
                    self.things.add(&note, place.point(8.08, 1.95, 0.35), &wall);
                    continue;
                }
            };
            let thing = furniture::memory(memory);
            self.things.add(&thing, place.point(x, y, z), &bigger(size));
        }
    }
}

fn glow(at: Vec3, color: Vec3, reach: f32) -> Light {
    Light {
        at,
        color,
        reach,
        beam: None,
        haze: 0.0,
    }
}

/// the middle of the paper of a page, how it is turned, and from how far it is read
fn paper_of(place: &Place, page: Page) -> (Vec3, Basis, f32) {
    let turned = |x: f32, z: f32| Basis::new((x * place.side()).atan2(z), 0.0);
    match page {
        Page::NewGame => (place.point(7.45, 1.6, 1.915), turned(0.0, -1.0), 0.42),
        Page::Language => (place.point(5.6, 2.35, -3.32), turned(0.0, -1.0), 0.75),
        _ => (place.point(8.07, 1.69, 1.45), turned(-1.0, 0.0), 0.52),
    }
}

/// from where each page is seen
fn eyes_of(place: &Place, page: Page) -> Eyes {
    match page {
        Page::List => (place.point(-0.5, 1.5, -3.7), place.point(7.0, 1.75, -1.75)),
        Page::Leave => (place.point(5.2, 1.5, 0.0), place.point(1.0, 1.5, -12.0)),
        Page::Wake(_) => (place.point(5.6, 1.4, 0.2), place.point(8.0, 1.0, 0.8)),
        _ => {
            let (at, turn, d) = paper_of(place, page);
            (at + turn.forward * d, at)
        }
    }
}

/// a paper with a line of text on each row, dot is the size of the pixels of its letters
fn paper(lines: &[(String, u32)], size: (f32, f32), dot: f32, color: u32) -> Model {
    let mut m = Model::default();
    m.block(
        vec3(0.0, -size.1 / 2.0, 0.0),
        vec3(size.0, size.1, 0.008),
        color,
    );
    for (i, (text, ink)) in lines.iter().enumerate() {
        // whole squares from the middle, half of one would fall between two pixels
        let left = (text.chars().count() * LETTER / 2) as f32 * dot;
        let row = (lines.len() as f32 - 1.0) / 2.0 - i as f32;
        let y = (row * 12.0 - 4.0) * dot;
        m.letters(
            text,
            vec3(left, y, 0.008),
            vec3(-1.0, 0.0, 0.0),
            UP,
            dot,
            *ink,
        );
    }
    m
}

/// the bus of the line 23, with its people and its lights
fn bus_at(z: f32, side: f32) -> (Model, Vec<Light>, Vec<Figure>) {
    let mut bus = Model::default();
    let at = vec3(road_center(z) + 0.55 * side, road_height(z), z);
    let turn = Basis::new(side * FRAC_PI_2 + crate::road::road_heading(z), 0.0);
    bus.add(&oddities::bus(), at, &turn);
    let ahead = turn.right;
    let on = |x: f32, y: f32, z: f32| at + turn.apply(vec3(x, y, z));
    let beam = (ahead - UP * 0.05).normalized();
    let mut lights = vec![
        Light {
            beam: Some((beam, 0.78)),
            ..glow(at + ahead * 4.5 + UP * 0.9, vec3(2.4, 2.1, 1.4), 60.0)
        },
        // the corridor, and what it leaves behind
        glow(on(0.0, 2.3, 1.7), vec3(0.6, 0.48, 0.27), 9.0),
        Light {
            haze: 0.6,
            ..glow(on(-4.6, 0.8, 0.0), vec3(0.9, 0.12, 0.1), 8.0)
        },
    ];
    for lamp in [-0.85, 0.85] {
        lights.push(Light {
            haze: 1.6,
            ..glow(on(4.4, 0.8, lamp), vec3(1.0, 0.85, 0.5), 3.0)
        });
    }
    let rider = |i: usize| Figure {
        who: cast::ALL[(i * 3 + 1) % cast::NORMAL],
        at: on(-3.1 + i as f32 * 1.16, 0.42, 0.1),
        height: 1.72,
        looking: None,
    };
    (bus, lights, (0..5).map(rider).collect())
}
