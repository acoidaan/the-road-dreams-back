mod alone;
mod debug;
mod news;
mod night;
mod pause;
mod pocket;
mod radio;
mod scenes;
pub mod speed;
mod stop;
mod tale;
mod yourself;

use crate::barriers::{self, Barrier};
use crate::biome::{Biome, biome, blend};
use crate::camera::{Camera, View};
use crate::car::{self, Car};
use crate::cast::{self, Figure, Who};
use crate::crew;
use crate::crows::Crows;
use crate::dreams::Kept;
use crate::furniture;
use crate::grass::Grass;
use crate::ground::{self, Ground};
use crate::input::Input;
use crate::light::{Light, resolve};
use crate::matches::{Matches, Moment, Phase, Side};
use crate::mood::{Mood, strangeness};
use crate::oncoming;
use crate::palette::Palette;
use crate::parts::Part;
use crate::people::{Crowd, People};
use crate::places::{APART, Kind, MEMORIES, Memory, NEAR, Place, Thing, Use};
use crate::player::{self, Player};
use crate::poles::{self, Poles};
use crate::posts::{self, Posts};
use crate::random::{salted, set_seed, smooth};
use crate::road::{ROAD_HALF_WIDTH, road_center, road_height};
use crate::scarecrows::Scarecrows;
use crate::settings::Settings;
use crate::shapes::Model;
use crate::sights::Sights;
use crate::spanish::{self, said};
use crate::story::{Ending, Question, Story};
use crate::synth::{Event, Shared, Surface};
use crate::television::{Channel, Television};
use crate::text::{LETTER, LINE, write, write_big, write_centered};
use crate::trees::{self, Forest};
use crate::triangles::{GLOW, MIRROR, PAINT, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use crate::walls;
use crate::weather;
use alone::{NO_ROAD, Rest, Thief};
use debug::Menu;
use night::Night;
use pocket::Pocket;
use scenes::*;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use stop::Stop;
use tale::Room;
use winit::keyboard::KeyCode;

/// how much can be seen at once, higher is less, 1 is a very wide view
const ZOOM: f32 = 1.6;
/// size of the picture inside the mirror, in pixels
const MIRROR_SIZE: (usize, usize) = (112, 44);
/// more threads than these don't find anything to draw
const MOST_SCREENS: usize = 4;
/// how far things can be used, in meters
const REACH: f32 = 2.3;
/// the same for something big, that you touch with the hands
const PUSH_REACH: f32 = 1.7;
const PHONE_REACH: f32 = 1.35;
/// from this close a shop has all its colors, in meters
const SHOP_COLORS: f32 = 70.0;
/// how long the title stays, in seconds
const TITLE_TIME: f32 = 4.5;
/// how long the world takes to disappear at the end, in seconds
const FADE_TIME: f32 = 3.5;
/// walking further than this from the road there is no way back, in meters
const LOST: f32 = 120.0;
/// how far the car gets after a gas station without stopping, in meters
const AFTER_STATION: f32 = 40.0;
/// length of a blink that lasts too much, in seconds
const BLINK_TIME: f32 = 1.3;
/// seconds between two thoughts
const THOUGHTS_APART: f32 = 9.0;
/// the voice of the road warns before that
const WARNING: f32 = 55.0;

/// how much the land bends when everything is strange, 100 meters away it is 10 meters
const BEND: f32 = 0.001;

/// until you do it once
const REMEMBER: &str = "[TAB]  WHAT YOU REMEMBER";
/// how long it stays after each memory, in seconds
const REMIND: f32 = 30.0;

const TEXT: u32 = 0x00E8E4D8;
const TITLE: u32 = 0x00C88A3A;
const SOFT: u32 = 0x009A96A0;
const FLAME: u32 = 0x00F6DC96;

/// something that can be used
struct Target {
    at: Vec3,
    action: Use,
    prompt: &'static str,
}

/// where the fuel of each gas station ends, in meters of the trip
fn reach(visit: i32) -> f32 {
    if visit == 1 {
        4.0 * APART + AFTER_STATION
    } else {
        f32::INFINITY
    }
}

/// one trip, from waking up to one of the endings, and then another one
pub struct Game {
    width: usize,
    height: usize,
    /// one for each thread that draws, the first one ends with everything
    screens: Vec<Screen>,
    mirrors: Vec<Screen>,
    mirror_pixels: Vec<u32>,
    palette: Palette,
    sound: Arc<Shared>,

    seed: u32,
    /// how many times you have woken up
    trip: u32,
    /// how every trip has ended so far, also the ones of other days
    dreams: Vec<Ending>,
    /// seconds since the last candle went out
    lost: Option<f32>,
    /// seconds since the red car stopped listening to you
    swerve: Option<f32>,
    /// how long something heavy has been pushed, it makes a noise each time
    effort: f32,
    /// seconds since the game started
    time: f32,
    title: f32,
    fade: f32,

    camera: Camera,
    player: Player,
    car: Car,
    story: Story,
    table: Option<Matches>,
    warned: bool,
    barriers: [Barrier; barriers::COUNT],
    /// the bed, when it is already out of the way
    bed: Thing,
    /// the fuel only reaches this point of the trip
    fuel_until: f32,
    /// gas station of the can you are carrying, and if it is full
    can: Option<(i32, bool)>,
    /// the needle has been noticed
    low_fuel: bool,
    /// seconds with the eyes closed, and where they will open
    blink: Option<(f32, f32)>,
    /// how many times each place has made you come back
    returns: [u32; 9],
    thoughts: usize,
    /// time of the last thought, they don't come one after another
    thought_at: f32,
    /// the car has the wheels in a pond
    in_water: bool,
    /// talking on the phone, you can't leave until it ends
    on_phone: bool,
    /// 0 is the radio, 1 and 2 are the sides of the tape
    cassette: u32,
    /// how much is left of this side, in seconds, and the one that comes after
    tape_left: f32,
    next_side: u32,
    /// the speed test has been chosen
    test: bool,
    /// what each television shows, the ones that aren't here have noise
    channels: Vec<(i32, Channel)>,
    /// someone who is behind you until you look, and how long you have looked
    behind: Option<(Figure, f32)>,
    /// pieces of other cars, true if they are already in yours
    parts: Vec<(Part, bool)>,
    /// the list of what you have is open
    pocket: Option<Pocket>,
    /// you have opened it once, nobody has to say how
    pocket_known: bool,
    /// how many memories you have, and for how long
    reminded: (usize, f32),
    /// news that the radio has given in this dream
    news: usize,
    /// memories that the radio already knows
    corrected: usize,
    /// it has told you where to go with all of them
    called: bool,
    /// how long you have looked at who sleeps on the bench, nobody after you look away
    sleeper: Option<f32>,
    /// number of the last chapter, and how long its name has been there
    chapter: (i32, f32),
    /// what has been asked in this dream
    asked: Vec<Question>,
    /// someone sits on the back seat, and how long you have looked at the mirror
    passenger: Option<f32>,
    room: Room,
    /// how closed the eyes are because of the flowers, from 0 to 1
    sleepy: f32,
    /// you have already noticed the smell
    smelled: bool,
    /// how many times you have fallen asleep there
    slept: usize,
    /// how many times you have leaned over the end of the pier
    leaned: usize,
    /// where you are standing in the snow, and for how long
    cold: (Vec3, f32),
    /// the last part of the trip where the tape has said something
    tape_part: i32,
    /// the real road, once you have woken yourself up
    night: Option<Night>,
    /// when the last step of someone behind you sounded
    stalked_at: f32,
    /// the chair where you are
    resting: Option<Rest>,
    /// someone has already sat down behind you
    sat: bool,
    /// times that the phone, the bell and the radio have been used for nothing
    calls: usize,
    rings: usize,
    stations: usize,
    thief: Thief,
    /// the counter of the car was already broken, or someone asked for it
    was_broken: bool,
    broken_counter: bool,
    menu: Menu,
    /// what the player has chosen
    pub settings: Settings,
    /// the line of the settings where you are, nothing if they are closed
    pause: Option<usize>,
    /// the controls are open in the settings
    keys: bool,
    /// the player wants to close the game
    leaving: bool,
    /// the menu, only before the first dream
    stop: Option<Stop>,
    /// a new game has started, what is saved has to go
    forgotten: bool,
    /// how much the view trembles after a hit, from 0 to 1
    shake: f32,
    /// furthest point of the trip so far
    reached: f32,

    posts: Posts,
    forest: Forest,
    people: People,
    grass: Grass,
    ground: Ground,
    poles: Poles,
    sights: Sights,
    scarecrows: Scarecrows,
    crows: Crows,
    places: Vec<Place>,
}

impl Game {
    /// dreams are the endings of all the trips before this one
    pub fn new(
        width: usize,
        height: usize,
        seed: u32,
        sound: Arc<Shared>,
        dreams: Vec<Ending>,
    ) -> Game {
        // everything that is built after this depends on it
        set_seed(seed);
        let last = dreams.last().copied();
        let mut barriers = Barrier::all();
        if last == Some(Ending::Bed) {
            barriers[1].put_sleeper();
        }
        let focal = height as f32 / 2.0 * ZOOM;
        let screens = |width, height| -> Vec<Screen> {
            let count = crew::hands().min(MOST_SCREENS);
            (0..count)
                .map(|_| Screen::new(width, height, focal))
                .collect()
        };
        let start = Place::new(0, &[], last);
        let bench = start.bench();
        let mut game = Game {
            width,
            height,
            screens: screens(width, height),
            mirrors: screens(MIRROR_SIZE.0, MIRROR_SIZE.1),
            mirror_pixels: vec![0; MIRROR_SIZE.0 * MIRROR_SIZE.1],
            palette: Palette::new(&Mood::at(0.0)),
            sound,
            seed,
            trip: 0,
            time: 0.0,
            title: TITLE_TIME,
            fade: 0.0,
            camera: Camera::new(),
            player: Player::new(bench.x, bench.z),
            car: Car::new(last),
            dreams,
            lost: None,
            swerve: None,
            effort: 0.0,
            story: Story::default(),
            table: None,
            warned: false,
            barriers,
            bed: Thing {
                at: barriers::pillow().0,
                action: Use::Lie,
                prompt: "lie down",
                model: Model::default(),
            },
            fuel_until: APART + AFTER_STATION,
            can: None,
            low_fuel: false,
            blink: None,
            returns: [0; 9],
            thoughts: 0,
            thought_at: -60.0,
            in_water: false,
            on_phone: false,
            cassette: 0,
            tape_left: 0.0,
            next_side: 1,
            test: false,
            channels: Vec::new(),
            behind: None,
            parts: Vec::new(),
            pocket: None,
            pocket_known: false,
            reminded: (0, 0.0),
            news: 0,
            corrected: 0,
            called: false,
            sleeper: Some(0.0),
            chapter: (-1, 0.0),
            asked: Vec::new(),
            passenger: None,
            room: Room::Locked,
            sleepy: 0.0,
            smelled: false,
            slept: 0,
            leaned: 0,
            cold: (Vec3::default(), 0.0),
            tape_part: i32::MIN,
            night: None,
            stalked_at: -60.0,
            resting: None,
            sat: false,
            calls: 0,
            rings: 0,
            stations: 0,
            thief: Thief::default(),
            was_broken: false,
            broken_counter: false,
            menu: Menu::default(),
            settings: Settings::default(),
            pause: None,
            keys: false,
            leaving: false,
            stop: None,
            forgotten: false,
            shake: 0.0,
            reached: 0.0,
            posts: Posts::new(),
            forest: Forest::new(),
            people: People::default(),
            grass: Grass::new(),
            ground: Ground::new(),
            poles: Poles::new(),
            sights: Sights::default(),
            scarecrows: Scarecrows::new(last == Some(Ending::Field)),
            crows: Crows::new(),
            places: vec![start],
        };
        game.wake_up();
        game
    }

    /// open the eyes looking at the road
    fn wake_up(&mut self) {
        let bench = self.player.offset - road_center(0.0);
        self.camera.look = -bench.signum() * std::f32::consts::FRAC_PI_2;
        self.sound.seed.store(self.seed, Ordering::Relaxed);
        if let Some(last) = self.dreams.last() {
            self.story.say(last.echo());
        } else {
            self.story.say(&[
                "...",
                "you don't know this place.",
                "you had told someone ten more minutes.",
                "there is a car. the engine is still warm.",
            ]);
        }
    }

    /// wake up in another trip, only waking up for real makes you forget
    fn again(&mut self) {
        // the next trip is born from this one
        let seed = (salted(self.trip as i32, 130) * u32::MAX as f32) as u32;
        let (trip, time) = (self.trip + 1, self.time);
        let kept = self.kept();
        let dreams = std::mem::take(&mut self.dreams);
        let (settings, pocket_known) = (self.settings, self.pocket_known);
        *self = Game::new(self.width, self.height, seed, self.sound.clone(), dreams);
        (self.trip, self.time, self.title) = (trip, time, 1.5);
        (self.settings, self.pocket_known) = (settings, pocket_known);
        self.bring_back(kept);
        self.wake_up();
    }

    /// what the next dream starts with, only waking up for real makes you forget
    pub fn kept(&self) -> Kept {
        let ending = self.story.ending;
        if ending == Some(Ending::Awake) {
            return Kept::default();
        }
        let mut parts: Vec<Part> = self.parts.iter().map(|part| part.0).collect();
        if ending == Some(Ending::Stolen) {
            // the rest was in the car
            parts.retain(|&part| part == Part::Screwdriver);
        }
        Kept {
            found: self.story.found.clone(),
            answers: self.story.answers.clone(),
            parts,
        }
    }

    pub fn bring_back(&mut self, kept: Kept) {
        // the radio already knows
        self.corrected = kept.found.len();
        (self.story.found, self.story.answers) = (kept.found, kept.answers);
        // each dream has another car, so everything goes back to your pocket
        self.parts = kept.parts.into_iter().map(|part| (part, false)).collect();
    }

    /// true once, after a new game starts
    pub fn has_forgotten(&mut self) -> bool {
        std::mem::take(&mut self.forgotten)
    }

    /// move everything one frame and draw it, dt is the duration of the frame in seconds
    pub fn frame(&mut self, pixels: &mut [u32], input: &Input, dt: f32) {
        // nothing moves in the settings until a key is pressed, the last picture is still good
        let still = self.is_paused() && input.pressed.is_empty();
        self.update(input, dt);
        if !still {
            self.draw(pixels);
        }
    }

    fn update(&mut self, input: &Input, dt: f32) {
        spanish::choose(self.settings.spanish);
        if self.use_stop(input, dt) {
            return;
        }
        if self.use_pocket(input, dt) || self.use_pause(input) {
            // the sound goes on, or you couldn't choose how loud it is
            self.update_sound();
            return;
        }
        let mut input = self.use_menu(input);
        let (across, high) = self.settings.mouse_speed();
        input.mouse_x *= across;
        input.mouse_y *= high;
        let input = &input;
        let found = self.story.found.len();
        if self.reminded.0 != found {
            self.reminded = (found, 0.0);
        } else if !self.story.is_reading() {
            self.reminded.1 += dt;
        }
        self.time += dt;
        self.shake *= (1.0 - 5.0 * dt).max(0.0);
        let letter = self.title <= 0.0 && self.story.update(dt);
        if letter {
            // the radio, the tape or someone behind you
            let spoken = self.player.is_driving() || self.is_locked_in();
            self.sound
                .play(if self.on_phone || spoken && self.story.is_quote() {
                    Event::Voice
                } else {
                    Event::Letter
                });
        }

        if self.title > 0.0 {
            self.title -= dt;
        } else if self.story.ending.is_some() {
            self.fade = (self.fade + dt / FADE_TIME).min(1.0);
            let finished = self.fade >= 1.0 && !self.story.is_talking();
            if input.was_pressed(KeyCode::KeyE) {
                if finished {
                    self.again();
                } else {
                    self.story.hurry();
                }
            }
        } else {
            // the key reads first and does things later
            let reading = self.story.is_reading();
            let mut input = input.clone();
            if reading && input.pressed.remove(&KeyCode::KeyE) {
                self.story.hurry();
            }
            let input = &input;
            self.camera.update(input);
            if self.night.is_some() {
                self.stay_awake(input, dt);
            } else if self.lost.is_some() {
                self.lose(dt);
            } else if self.swerve.is_some() {
                self.crash(dt);
            } else if self.table.is_some() {
                self.play_matches(input, dt);
            } else {
                let mut input = input.clone();
                if self.smell_flowers(&input, dt) {
                    input.pressed.remove(&KeyCode::KeyE);
                }
                self.move_around(&input, dt);
            }
        }

        self.build_world();
        self.update_parts();
        self.update_sound();
    }

    fn move_around(&mut self, input: &Input, dt: f32) {
        let (was_driving, steps) = (self.player.is_driving(), self.player.steps());
        let before = self.here().z;
        let stood = (self.player.offset, self.player.position);
        let post = posts::post_at(before);

        if self.on_phone {
            // nobody hangs up on that voice, but it is possible to look around
            if self.story.is_talking() || self.story.is_asking() {
                self.answer(input, dt);
                return;
            }
            self.on_phone = false;
            self.sound.play(Event::Click);
            self.story
                .say(&["the line goes dead.", "it was never connected."]);
        }
        self.watch_behind(dt);
        self.watch_thief(dt);
        self.tell_tale(input, dt);
        self.hear_news();
        self.watch_counter();
        self.freeze(dt);
        self.turn_cassette(dt);
        self.listen_to_tape();
        for barrier in &mut self.barriers {
            barrier.update(dt);
        }
        if self.push(input, dt) {
            self.collide();
            return;
        }
        self.meet_yourself();

        // the car is close to a lot of things, look at them first
        let target = if was_driving { None } else { self.target() };
        let press = input.was_pressed(KeyCode::KeyE);
        let use_it = target.is_some() && press;
        let pour = matches!(self.can, Some((_, true)))
            && !was_driving
            && self.player.is_near(&self.car)
            && press;
        if self.resting.is_some() {
            self.rest(input, dt);
        } else if press && self.looks_at_radio() {
            self.touch_radio();
        } else if self.stay_away(input) {
            // it was only a thought
        } else if pour {
            self.pour();
        } else if use_it && !self.player.is_retreating() {
            if let Some(target) = target {
                self.use_thing(target.action, target.at);
            }
        } else {
            let mut input = input.clone();
            if matches!(self.thief, Thief::Leaving(_)) {
                // the doors are locked
                input.pressed.remove(&KeyCode::KeyE);
            }
            self.player
                .update(&input, &mut self.car, &mut self.camera, dt);
        }
        if self.resting.is_none() {
            self.collide();
            self.stay_dry(stood);
        }
        self.find_floor(dt);
        self.watch_sleeper(dt);
        self.stalkers(dt);
        self.sights.let_go(&self.view());

        if self.player.is_driving() != was_driving {
            self.sound.play(Event::CarDoor);
        }
        if self.player.steps() != steps {
            self.sound.play(Event::Step(self.surface()));
        }

        // each post is a note and each missing post is a silence
        let here = self.here();
        let now = posts::post_at(here.z);
        if now != post && !posts::is_missing(now) {
            self.sound.play(Event::Post(now as u32 & 0xFF));
        }

        self.install_parts();
        self.watch_fuel();
        self.miss_the_car();
        self.stay_with_the_car();
        self.come_back(before, dt);

        let view = self.view();
        self.scarecrows.update(&view);
        if self.crows.update(&view, &self.scarecrows, dt) {
            self.sound.play(Event::Crow);
        }
        if self.people.update(&view) {
            self.sound.play(Event::Gone);
        }
        self.reached = self.reached.max(here.z);

        if !self.player.is_driving() {
            let away = (here.x - road_center(here.z)).abs();
            if away > LOST {
                self.finish(Ending::Field);
            } else if away > WARNING && !self.warned {
                self.warned = true;
                self.story.say(&["the road is getting quiet."]);
            }
        }
    }

    fn channel(&self, id: i32) -> Channel {
        let known = self.channels.iter().find(|known| known.0 == id);
        known.map_or(Channel::Noise, |known| known.1)
    }

    fn televisions(&self) -> impl Iterator<Item = (&Television, Channel)> {
        let places = self.places.iter().filter_map(|p| p.television.as_ref());
        let sights = self
            .sights
            .near
            .iter()
            .filter_map(|s| s.television.as_ref());
        places.chain(sights).map(|one| (one, self.channel(one.id)))
    }

    fn touch_television(&mut self, id: i32) {
        let channel = self.channel(id).next();
        self.channels.retain(|known| known.0 != id);
        self.channels.push((id, channel));
        self.sound.play(Event::Click);
        self.story.tell(channel.lines());
        if channel == Channel::You {
            // what the television shows is true
            self.appear_behind(Who::Long, 2.4, 2.6);
        }
    }

    fn pour(&mut self) {
        let Some((visit, _)) = self.can.take() else {
            return;
        };
        self.sound.play(Event::Pour);
        // the can stays there
        let here = self.here();
        if let Some(place) = self.places.first_mut() {
            place.things.push(Thing {
                at: vec3(here.x, ground::ground_height(here.x, here.z) + 0.4, here.z),
                action: Use::Look(&["it is empty. it was always almost empty."]),
                prompt: "look at the can",
                model: furniture::can(),
            });
        }
        self.low_fuel = false;
        self.fuel_until = reach(visit);
        if visit == 1 {
            self.story.say(&["it is enough. for now."]);
        } else {
            self.story.say(&[
                "the needle goes up and stays there.",
                "it is not measuring fuel anymore.",
            ]);
        }
    }

    fn watch_fuel(&mut self) {
        let left = self.fuel_until - self.car.position;
        self.car.fuel = (left / (3.0 * APART)).clamp(0.0, 1.0);
        let was_empty = self.car.empty;
        self.car.empty = left < 0.0;
        if self.car.empty && !was_empty {
            self.sound.play(Event::Bump);
            self.story.say(&[
                "the engine coughs and goes silent.",
                "there was a gas station. back there, in the dark.",
            ]);
        } else if left < 230.0 && !self.low_fuel {
            self.low_fuel = true;
            self.story.say(&["the tank is almost empty."]);
        }
    }

    /// the road doesn't let you skip what it wants to show you
    fn come_back(&mut self, before: f32, dt: f32) {
        if let Some((time, z)) = self.blink {
            // the eyes are completely closed in the middle
            let half = BLINK_TIME / 2.0;
            if time < half && time + dt >= half {
                if self.player.is_driving() {
                    self.car.put(z);
                } else {
                    self.player.stand_by(&self.car);
                }
            }
            self.blink = (time + dt < BLINK_TIME).then_some((time + dt, z));
            return;
        }
        if !self.player.is_driving() {
            return;
        }

        // the car can't leave through the sides either
        let now = self.car.position;
        let away = (self.car.offset - road_center(now)).abs();
        if away > NO_ROAD {
            self.blink = Some((0.0, now));
            self.story.say(&[
                "you close your eyes for a second.",
                "the road is under the wheels again.",
            ]);
            return;
        } else if away > NO_ROAD / 2.0 {
            self.think(&[
                "there is no road here.",
                "the grass looks the same in every direction.",
                "i should go back before i lose the lights.",
            ]);
        }

        let crossed = |z: f32| before < z && now >= z;
        for barrier in &mut self.barriers {
            if !barrier.is_open() && crossed(barrier.z + 22.0) {
                barrier.returns += 1;
                if barrier.returns > 2 {
                    barrier.done_part = 1.0;
                    self.story.say(&["the road gives up. this time."]);
                    return;
                }
                self.blink = Some((0.0, barrier.z - 50.0));
                self.story
                    .say(&["you close your eyes for a second.", barrier.again]);
                return;
            }
        }
        let wanted = [
            (1, Memory::Tape),
            (2, Memory::Voice),
            (3, Memory::Photo),
            (4, Memory::Receipt),
            (5, Memory::Name),
            (6, Memory::Drawing),
        ];
        for (index, memory) in wanted {
            let z = index as f32 * APART;
            if !crossed(z + 72.0) || self.story.found.contains(&memory) {
                continue;
            }
            self.returns[index] += 1;
            let times = self.returns[index];
            // some of them get tired of insisting
            let insists = matches!(memory, Memory::Voice | Memory::Name);
            if times > 3 && !insists {
                self.story
                    .say(&["the road gives up. you will not know what it was."]);
                return;
            }
            self.blink = Some((0.0, z - 100.0));
            self.story.say(match (memory, times) {
                (Memory::Voice, _) => &[
                    "you close your eyes for a second.",
                    "the phone is still ringing. it is for you.",
                ],
                (Memory::Name, _) => &[
                    "you close your eyes for a second.",
                    "nobody passes without sitting down with him.",
                ],
                (_, 1) => &[
                    "you close your eyes for a second.",
                    "have you not passed this place already?",
                ],
                (_, 2) => &["again.", "there is something here for you."],
                _ => &["again.", "why don't you want to stop?"],
            });
            return;
        }
    }

    /// nothing goes through walls, trees or anything next to the road
    fn collide(&mut self) {
        if !self.player.is_driving() {
            let (x, z) = (&mut self.player.offset, &mut self.player.position);
            self.posts.stay_out(x, z, player::RADIUS);
            push_out(
                (&self.places, &self.sights, &self.barriers),
                &self.scarecrows,
                (x, z),
                player::RADIUS,
            );
            return;
        }

        let (mut touched, mut hit) = (false, false);
        for circle in self.car.circles() {
            let (mut x, mut z) = circle;
            touched |= push_out(
                (&self.places, &self.sights, &self.barriers),
                &self.scarecrows,
                (&mut x, &mut z),
                car::RADIUS,
            );
            self.car.offset += x - circle.0;
            self.car.position += z - circle.1;

            // the posts are thin, they fall instead of stopping the car
            if self.car.speed.abs() > 0.5 && self.posts.knock(circle, car::RADIUS, self.car.heading)
            {
                self.sound.play(Event::Bump);
                self.shake = 0.6;
                self.car.speed *= 0.85;
                hit = true;
            }
        }
        if touched {
            if self.car.speed.abs() > 1.5 {
                self.sound.play(Event::Bump);
                self.shake = 1.0;
                hit = true;
            }
            self.car.speed *= 0.3;
        }
        if hit {
            self.think(&[
                "fuck. i should watch the road.",
                "dad is going to kill me if i break his car.",
                "sorry. sorry. who am i talking to?",
                "that one was already broken.",
                "ok. both hands on the wheel.",
                "i didn't even see it.",
                "there goes the paint.",
                "wake up. wake up. wake up.",
            ]);
        }

        let wet = self.car.in_water();
        if wet && !self.in_water {
            self.sound.play(Event::Splash);
            self.think(&[
                "i shouldn't put the car in the water.",
                "no no no. not the water. he just washed it.",
                "the water is warm. how do i know that?",
                "something under the car is holding the wheels.",
            ]);
        }
        self.in_water = wet;
    }

    fn crowds(&self) -> impl Iterator<Item = &Crowd> {
        let places = self.places.iter().filter_map(|place| place.crowd.as_ref());
        let sights = self
            .sights
            .near
            .iter()
            .filter_map(|sight| sight.crowd.as_ref());
        places.chain(sights)
    }

    /// say one of these to yourself, a different one each time
    fn think(&mut self, thoughts: &[&str]) {
        if self.story.is_talking() || self.time - self.thought_at < THOUGHTS_APART {
            return;
        }
        self.thought_at = self.time;
        self.thoughts += 1;
        self.story.say(&[thoughts[self.thoughts % thoughts.len()]]);
    }

    /// every ending so far, to remember them another day
    pub fn dreams(&self) -> &[Ending] {
        &self.dreams
    }

    fn finish(&mut self, ending: Ending) {
        self.dreams.push(ending);
        self.story.end(ending);
        self.sound.play(Event::End);
    }

    /// what the shoes are stepping on
    fn surface(&self) -> Surface {
        let here = self.here();
        let side = (here.x - road_center(here.z)).abs();
        let paved = |place: &Place| {
            let along = (place.center.z - here.z).abs();
            place.kind != Kind::Crash && side < 21.0 && along < 12.5
        };
        if side < ROAD_HALF_WIDTH + 0.2 {
            Surface::Road
        } else if self.places.iter().any(paved) {
            Surface::Floor
        } else if biome(here.z) == Biome::Frost {
            Surface::Snow
        } else {
            Surface::Grass
        }
    }

    /// where you are on the ground
    fn here(&self) -> Vec3 {
        if self.player.is_driving() {
            self.car.at()
        } else {
            vec3(self.player.offset, 0.0, self.player.position)
        }
    }

    fn view(&self) -> View {
        if let Some(stop) = &self.stop {
            return stop.view();
        }
        let chair = self.places.iter().find_map(|place| place.chair);
        if let Some(rest) = &self.resting {
            let ahead = Basis::new(rest.heading, 0.0).forward * 0.1;
            return View {
                eye: rest.at + vec3(0.0, 0.76, 0.0) + ahead,
                basis: Basis::new(self.camera.look, self.camera.pitch),
                bend: 0.0,
            };
        }
        if let Some(time) = self.lost.filter(|&time| time > LOST_SWAP) {
            let toll = self.places.iter().find(|place| place.kind == Kind::Toll);
            let (eye, heading) = toll.map(Place::other_chair).unwrap_or_default();
            // the head falls little by little
            let tired = (time - LOST_SWAP - LOST_IN).max(0.0) * 0.01;
            return View {
                eye: eye - vec3(0.0, tired, 0.0),
                basis: Basis::new(heading + self.camera.look, self.camera.pitch),
                bend: 0.0,
            };
        }
        if self.story.ending == Some(Ending::Bed) {
            // lie down looking at the sky
            let (head, heading) = barriers::pillow();
            let up = smooth(self.fade * 3.0);
            let from = self.player.view(&self.car, &self.camera);
            let turn = (heading - self.camera.look + PI).rem_euclid(TAU) - PI;
            return View {
                eye: from.eye.lerp(head, up),
                basis: Basis::new(
                    self.camera.look + turn * up,
                    self.camera.pitch + (0.95 - self.camera.pitch) * up,
                ),
                bend: 0.0,
            };
        }
        match (&self.table, chair) {
            (Some(_), Some((eye, heading))) => View {
                eye,
                basis: Basis::new(heading + self.camera.look, self.camera.pitch),
                bend: 0.0,
            },
            _ => self.player.view(&self.car, &self.camera),
        }
    }

    /// everything that can be used right now
    fn things(&self) -> impl Iterator<Item = &Thing> {
        let places = self.places.iter().flat_map(|place| &place.things);
        let barriers = self.barriers.iter().filter(|barrier| !barrier.is_open());
        let bed = self.barriers[1].is_open() && self.barriers[1].is_still();
        let sights = self.sights.near.iter().flat_map(|sight| &sight.things);
        places
            .chain(sights)
            .chain(barriers.map(|barrier| &barrier.thing))
            .chain(bed.then_some(&self.bed))
    }

    /// what is in front of the eyes, if there is something close enough
    fn target(&self) -> Option<Target> {
        let view = self.view();
        let mut best = (0.0, None);
        for thing in self.things() {
            let mut gap = thing.at - view.eye;
            let mut narrow = 0.86;
            // the wire of the phone is short
            let phone = thing.action == Use::Take(Memory::Voice);
            let mut reach = if phone { PHONE_REACH } else { REACH };
            if let Use::Move(number) = thing.action
                && self.barriers[number].heavy
            {
                // any part is good to push, and nobody aims with the eyes to do it
                narrow = 0.6;
                reach = PUSH_REACH;
                gap = self.barriers[number].ahead(view.eye, view.basis.forward, reach);
            }
            let aim = gap.normalized().dot(view.basis.forward);
            let flat = gap.x.hypot(gap.z);
            if flat < reach && aim > narrow && aim > best.0 {
                let again = phone && self.story.found.contains(&Memory::Voice);
                let target = Target {
                    at: thing.at,
                    action: thing.action,
                    prompt: if again { "try again" } else { thing.prompt },
                };
                best = (aim, Some(target));
            }
        }
        best.1
    }

    fn use_thing(&mut self, action: Use, at: Vec3) {
        match action {
            Use::Take(Memory::Voice) if self.story.found.contains(&Memory::Voice) => {
                self.sound.play(Event::Click);
                self.calls += 1;
                self.story.tell(match self.calls {
                    1 => &["no tone. only a road, far away."],
                    2 => &["you dial your own number.", "it is busy."],
                    3 => &[
                        "you say hello.",
                        "you hear yourself say hello, a bit later.",
                    ],
                    _ => &["it doesn't let you. it has already told you everything."],
                });
            }
            Use::Take(memory) => {
                self.on_phone = memory == Memory::Voice;
                // the phone stays where it is
                if !self.on_phone {
                    self.forget(action);
                }
                self.sound.play(Event::Take);
                self.story.take(memory);
                if memory == Memory::Photo {
                    self.lock_in();
                }
            }
            Use::Look(lines) => self.story.tell(lines),
            Use::Hold(lines) => {
                self.sights.hold(at, self.time);
                self.story.tell(lines);
            }
            Use::Lean => self.lean(),
            Use::Television(id) => self.touch_television(id),
            Use::Move(number) => {
                let barrier = &mut self.barriers[number];
                // the heavy ones are moved by push
                if barrier.heavy || !barrier.is_still() {
                    return;
                }
                self.sound.play(Event::Knock);
                if barrier.push(0.34) {
                    self.sound.play(Event::CarDoor);
                    self.story.tell(barrier.done);
                } else {
                    self.story.say(&[barrier.pushing]);
                }
            }
            Use::Lie => {
                self.sound.play(Event::Drag);
                self.finish(Ending::Bed);
            }
            Use::Can(visit) => {
                self.forget(action);
                self.can = Some((visit, false));
                self.sound.play(Event::Take);
                self.story.say(&["an old can. it weighs nothing."]);
            }
            Use::Pump(visit) => match self.can {
                Some((_, true)) => self.story.tell(&["the can is full. the car is not."]),
                _ if self.fuel_until >= reach(visit) => {
                    self.story.tell(&["the pump is dry. it was only for you."]);
                }
                None => self.story.tell(&[
                    "i need something to put it in.",
                    "there was a can on the ground, next to the pumps.",
                ]),
                Some(_) => {
                    self.can = Some((visit, true));
                    self.sound.play(Event::Fill);
                    self.story
                        .tell(&["the numbers go up. they are not liters."]);
                }
            },
            Use::Rest(heading, lines) => {
                self.sound.play(Event::Creak);
                (self.camera.look, self.camera.pitch) = (heading, -0.05);
                self.player.put(at.x, at.z);
                self.resting = Some(Rest {
                    at,
                    heading,
                    lines,
                    time: 0.0,
                });
            }
            Use::Keys => {
                self.rings += 1;
                self.sound.play(Event::Keys);
                self.story.say(match self.rings {
                    1 => &["it is out of tune."],
                    2 => &["your fingers know this song."],
                    3 => &["you never learned to play."],
                    _ => &["the last note keeps sounding."],
                });
            }
            Use::Part(part) => self.take_part(part),
            Use::Knock | Use::Key | Use::Room => self.use_room(action),
            Use::Bell => {
                self.rings += 1;
                self.sound.play(Event::Ring);
                self.story.say(match self.rings {
                    1 => &["nobody comes."],
                    2 => &["hello?"],
                    3 => {
                        self.sound.play(Event::Answer);
                        &["another bell answers. it is behind that wall."]
                    }
                    4 => &["there is nothing behind that wall."],
                    _ => &["better not to insist."],
                });
            }
            Use::Sit => {
                self.table = Some(Matches::new());
                (self.camera.look, self.camera.pitch) = (0.0, -0.12);
                let rules = [
                    "'a match that lights shows a face.'",
                    "'a face that is shown loses a candle.'",
                    "'if yours doesn't light, strike again.'",
                ];
                if self.dreams.last() == Some(&Ending::Chair) {
                    // you have been on both sides
                    self.story.tell(&[
                        "he has your face. he has had it for a while.",
                        "'you took your time', you say. his mouth moves too.",
                        rules[0],
                        rules[1],
                        rules[2],
                    ]);
                } else if self.passenger.is_some() {
                    self.story.tell(&[
                        "'two faces', he says, looking at your car. 'the sign says one.'",
                        "you look back. there is nobody in the car.",
                        rules[0],
                        rules[1],
                        rules[2],
                    ]);
                } else {
                    self.story.tell(&rules);
                }
            }
            Use::Driver if self.story.remembers_everything() => self.begin_night(),
            Use::Driver => self.finish(Ending::Keeper),
            Use::Sleeper => self.finish(Ending::Back),
        }
    }

    /// something is not there anymore
    fn forget(&mut self, action: Use) {
        for place in &mut self.places {
            place.things.retain(|thing| thing.action != action);
        }
        for sight in &mut self.sights.near {
            sight.things.retain(|thing| thing.action != action);
        }
    }

    fn play_matches(&mut self, input: &Input, dt: f32) {
        let Some(table) = &mut self.table else { return };
        // he waits until the rules have been said
        if self.story.is_talking() {
            return;
        }
        if let Some(moment) = table.update(input, dt) {
            self.sound.play(match moment {
                Moment::Deal => Event::CarDoor,
                Moment::Strike => Event::Strike,
                Moment::Lit => Event::Flare,
                Moment::Dud => Event::Dud,
                Moment::Shake(lit) => Event::Shake(lit),
            });
        }
        if let Phase::Over { won } = table.phase {
            if won {
                self.table = None;
                for place in &mut self.places {
                    place.open_gate();
                    place.things.retain(|thing| thing.action != Use::Sit);
                }
                self.sound.play(Event::Take);
                self.story.take(Memory::Name);
            } else {
                self.sound.play(Event::Gone);
                self.lost = Some(0.0);
            }
        }
    }

    /// build what is ahead and forget what is behind
    fn build_world(&mut self) {
        if self.night.is_some() {
            // it is only a road
            self.places.clear();
            self.sights.near.clear();
            return;
        }
        let z = self.here().z;
        self.sights.update(z);
        // what you already have is not there
        let parts = &self.parts;
        let taken = |thing: &Thing| match thing.action {
            Use::Part(part) => parts.iter().any(|found| found.0 == part),
            _ => false,
        };
        for sight in &mut self.sights.near {
            sight.things.retain(|thing| !taken(thing));
        }
        self.places
            .retain(|place| (place.index as f32 * APART - z).abs() < NEAR);
        let closest = (z / APART).round() as i32;
        let known = self.places.iter().any(|place| place.index == closest);
        if !known && (closest as f32 * APART - z).abs() < NEAR {
            let last = self.dreams.last().copied();
            let mut place = Place::new(closest, &self.story.found, last);
            // the can is only there while it is needed
            place.things.retain(|thing| match thing.action {
                Use::Can(visit) => self.can.is_none() && self.fuel_until < reach(visit),
                _ => !taken(thing),
            });
            if place.kind == Kind::Motel {
                self.build_room(&mut place);
            }
            if self.sleeper.is_none() && place.kind == Kind::Shelter {
                place.asleep = None;
            }
            self.places.push(place);
        }
    }

    fn update_sound(&self) {
        let here = self.here();
        let near = |wanted: Kind, reach: f32| {
            self.places
                .iter()
                .filter(|place| place.kind == wanted)
                .map(|place| (1.0 - (place.center - here).length() / reach).max(0.0))
                .fold(0.0, f32::max)
        };
        let answered = self.story.found.contains(&Memory::Voice);
        let phone = if answered {
            0.0
        } else {
            near(Kind::Phone, 95.0)
        };
        let rings = |sight: &&crate::sights::Sight| sight.rings;
        let phone = self
            .sights
            .near
            .iter()
            .filter(rings)
            .map(|sight| 0.8 * (1.0 - (sight.at - here).length() / 40.0))
            .fold(phone, f32::max);
        let driving = self.player.is_driving();

        let sound = &self.sound;
        let dream = self.night.as_ref().map(|night| night.lids);
        sound.strange.set(dream.unwrap_or(strangeness(here.z)));
        for (dial, amount) in sound.lands.iter().zip(blend(here.z).amounts()) {
            dial.set(amount);
        }
        let gap = self.car.at() - here;
        let near_car = (1.0 - gap.x.hypot(gap.z) / 32.0).max(0.0);
        sound.car.set(if driving {
            1.0
        } else {
            near_car.powf(1.4) * 0.8
        });
        let moving = driving || matches!(self.thief, Thief::Leaving(_));
        let stopped = self.night.as_ref().is_some_and(Night::is_over);
        let running = moving && !self.car.empty && !stopped;
        sound.engine.set(running as i32 as f32);
        sound.speed.set(if moving {
            self.car.speed.abs() / 9.0
        } else {
            0.0
        });
        sound.inside.set(driving as i32 as f32);
        sound
            .height
            .set((road_height(here.z) / 5.5).clamp(-1.0, 1.0));
        sound.phone.set(phone);
        let noise = self
            .televisions()
            .filter(|(_, channel)| *channel != Channel::Off)
            .map(|(television, _)| 1.0 - (television.at - here).length() / 13.0)
            .fold(0.0, f32::max);
        sound.television.set(noise);
        sound.cassette.set(self.cassette as f32);
        let toll = near(Kind::Toll, 120.0).powi(2);
        sound.toll.set(if self.table.is_some() {
            1.0
        } else {
            toll * 0.8
        });
        let known = self.story.found.len() as f32 / MEMORIES as f32;
        sound.remembered.set(known);
        let volume = if self.title > 0.0 {
            0.35
        } else {
            1.0 - self.fade * 0.6
        };
        let [all, music, effects] = self.settings.loudness();
        sound.volume.set(volume * all);
        sound.music.set(music);
        sound.effects.set(effects);
    }

    /// everything that can be seen, close is what comes from outside. Whoever is free takes the
    /// next part, each one draws on its own screen and then they are joined
    fn draw_world(&self, screens: &mut [Screen], view: &View, close: impl Fn(&mut Screen) + Sync) {
        let clear = &self.sights.clear();
        let parts: [&(dyn Fn(&mut Screen) + Sync); 6] = [
            &|screen| self.draw_things(screen, view),
            &|screen| self.grass.draw(screen, view, self.time, clear),
            &close,
            &|screen| self.forest.draw(screen, view, clear, 0),
            &|screen| self.forest.draw(screen, view, clear, 1),
            &|screen| self.ground.draw(screen, view),
        ];
        let next = AtomicUsize::new(0);
        let hands: Vec<Mutex<&mut Screen>> = screens.iter_mut().map(Mutex::new).collect();
        crew::share(hands.len(), &|hand| {
            // each thread has its own trip, and its own language
            set_seed(self.seed);
            spanish::choose(self.settings.spanish);
            let screen = &mut hands[hand].lock().unwrap();
            screen.clear();
            while let Some(draw) = parts.get(next.fetch_add(1, Ordering::Relaxed)) {
                draw(screen);
            }
        });
        if let Some((first, others)) = screens.split_first_mut() {
            others.iter().for_each(|other| first.join(other));
        }
    }

    /// the world without its trees, its plants and its ground
    fn draw_things(&self, screen: &mut Screen, view: &View) {
        let still = Basis::new(0.0, 0.0);
        for place in &self.places {
            screen.model(view, &place.model, Vec3::default(), &still);
            for picture in &place.model.pictures {
                picture.draw(screen, view);
            }
            place.draw_people(screen, view);
            for thing in &place.things {
                screen.model(view, &thing.model, thing.at, &still);
            }
            if let Some((_, bar)) = &place.gate {
                screen.model(view, bar, Vec3::default(), &still);
            }
        }
        self.sights.draw(screen, view, self.time);
        if let Some(night) = &self.night {
            for figure in night.figures() {
                figure.draw(screen, view);
            }
            if night.is_over() {
                // and now they are really there
                self.child().draw(screen, view);
            }
        }
        self.scarecrows.draw(screen, view);
        self.crows.draw(screen, view, self.time);
        for barrier in &self.barriers {
            barrier.draw(screen, view);
        }
        for (television, channel) in self.televisions() {
            television.draw(screen, view, channel);
        }
        if let Some((figure, _)) = &self.behind {
            figure.draw(screen, view);
        }
        if let Some(figure) = self.thief_figure() {
            figure.draw(screen, view);
        }
        self.posts.draw(screen, view);
        self.poles.draw(screen, view);
        weather::draw(screen, view, self.time, |x, z| {
            let mut floors = self.places.iter().filter_map(|place| place.floor_at(x, z));
            floors.next().is_some()
        });
        self.people.draw(screen, view);
        for crowd in self.crowds() {
            crowd.draw(screen, view);
        }
        let mut bulbs = Model::default();
        for light in oncoming::lights(self.here().z).into_iter().flatten() {
            bulbs.block(light.at, vec3(0.3, 0.2, 0.3), GLOW | FLAME);
        }
        screen.model(view, &bulbs, Vec3::default(), &still);
    }

    fn lights(&self, pulse: f32) -> Vec<Light> {
        let mut lights = vec![self.car.headlights(), self.car.tail_light()];
        for place in &self.places {
            lights.extend(place.lights.iter().copied());
        }
        lights.extend(self.sights.near.iter().filter_map(|sight| sight.light));
        let z = self.here().z;
        lights.extend(
            self.televisions()
                .filter_map(|(television, channel)| television.light(channel, self.time)),
        );
        lights.extend(self.barriers.iter().filter_map(|barrier| barrier.light(z)));
        lights.extend(oncoming::lights(self.here().z).into_iter().flatten());

        // without candles there is only the headlights, until he lights a match
        if let Some(time) = self.lost {
            let dark = if time < LOST_DARK {
                (1.0 - time * 1.4).max(0.03)
            } else {
                0.45
            };
            for light in lights.iter_mut().skip(2) {
                light.color = light.color * dark;
            }
        }

        if self.table.is_some() {
            for light in lights.iter_mut().skip(2) {
                light.color = light.color * 0.05;
            }
        }
        if self.is_locked_in() {
            for light in lights.iter_mut().skip(2) {
                light.color = light.color * 0.07;
            }
        }

        lights.extend(self.car.roof_light());

        // every lamp is a bit broken, and they fail with the music
        let strange = strangeness(self.here().z);
        let moment = (self.time / 1.4) as i32;
        if salted(moment, 134) < (strange - 0.35) * 0.09 {
            lights[0].color = lights[0].color * 0.04;
        }
        for (i, light) in lights.iter_mut().enumerate().skip(2) {
            let tick = (self.time * 14.0) as i32;
            let fails = salted(tick / 5, 131 + i as i32) < 0.05 + strange * 0.06;
            let cut = if fails && salted(tick, 132) < 0.6 {
                0.35
            } else {
                1.0
            };
            light.color = light.color * (cut * (1.0 - 0.3 * pulse * strange));
        }
        lights
    }

    fn draw(&mut self, pixels: &mut [u32]) {
        self.paint(pixels);
        self.settings.brighten(pixels);
    }

    fn paint(&mut self, pixels: &mut [u32]) {
        if self.draw_pocket(pixels) {
            return;
        }
        let black = self.title > 0.0 || self.fade >= 1.0;
        if black {
            pixels.fill(0);
            if !self.draw_pause(pixels) {
                self.write_black(pixels);
            }
            return;
        }

        let mut view = self.view();
        let pulse = self.sound.pulse.get();
        let mut mood = match &self.night {
            Some(night) => Mood::real(night.dawn(), night.dream()),
            None => Mood::at(view.eye.z),
        };
        if self.table.is_some() {
            // only the candles and the match can be trusted
            mood.ambient = mood.ambient * 0.4;
        }
        // after a while the land breathes, very slowly
        let breath = (self.time * 0.13).sin() + 0.5 * (self.time * 0.047).sin();
        // a hit moves the head
        let hit = self.shake * self.shake;
        let tremble = Basis::new(
            (self.time * 47.0).sin() * hit * 0.025,
            (self.time * 61.0).sin() * hit * 0.04,
        );
        view.basis = view.basis.turn(&tremble);
        view.bend = breath * BEND * smooth((mood.strange - 0.3) * 1.6);
        let shop = self.places.iter().any(|place| {
            matches!(place.kind, Kind::GasStation(_))
                && (place.center - view.eye).length() < SHOP_COLORS
        });
        self.palette.update(&mood, shop);
        let clock = (self.time, pulse);
        let mut lights = self.lights(pulse);
        let end = self.night.as_ref().and_then(Night::in_the_road);
        if let Some(at) = end {
            // the car finds them before you do
            lights.push(Light {
                at: at + vec3(0.6, 1.2, -2.6),
                color: vec3(3.0, 2.7, 2.1),
                reach: 6.0,
                beam: None,
                haze: 0.0,
            });
        }
        if self.is_showing() {
            // enough to see what is in your hand
            lights.push(Light {
                at: view.eye + view.basis.apply(vec3(-0.1, 0.12, 0.0)),
                color: vec3(0.75, 0.7, 0.6),
                reach: 1.3,
                beam: None,
                haze: 0.0,
            });
        }

        let (things, lamps, people) = self.stop_things();
        lights.extend(lamps);

        // the screens are taken out so the rest of the game can be read while drawing
        let mut screens = std::mem::take(&mut self.screens);
        let eye = view.eye;
        self.grass.follow(eye);
        self.forest.follow(eye);
        self.ground.follow(eye);
        self.draw_world(&mut screens, &view, |screen| {
            if self.player.is_driving() {
                self.car.draw_inside(screen, &view, &self.odometer());
            } else {
                self.car.draw(screen, &view);
                self.draw_yourself(screen, &view);
            }
            let still = Basis::new(0.0, 0.0);
            screen.model(&view, &things, Vec3::default(), &still);
            for figure in &people {
                figure.draw(screen, &view);
            }
        });
        let screen = &mut screens[0];
        if let Some(table) = &self.table {
            self.draw_table(screen, &view, table, &mut lights);
        }
        resolve(screen, &view, &lights, &mood, &self.palette, clock, pixels);
        if self.player.is_driving() && screen.color.contains(&MIRROR) {
            self.draw_mirror(screen, &view, &lights, &mood, clock, pixels);
        }
        self.screens = screens;

        if self.draw_stop(pixels) {
            return;
        }
        self.close_eyes(pixels);
        self.open_pocket(pixels);
        if self.draw_pocket(pixels) || self.draw_pause(pixels) {
            return;
        }
        self.write_chapter(pixels);
        self.write_text(pixels);
        self.draw_menu(pixels);
    }

    /// what is behind the car, seen in the little mirror
    fn draw_mirror(
        &mut self,
        screen: &Screen,
        view: &View,
        lights: &[Light],
        mood: &Mood,
        clock: (f32, f32),
        pixels: &mut [u32],
    ) {
        let car = self.car.basis();
        let back = Basis {
            right: -car.right,
            up: car.up,
            forward: -car.forward,
        };
        let behind = View {
            eye: self.car.at() + car.apply(vec3(0.0, 1.25, 0.2)),
            basis: back,
            bend: view.bend,
        };
        let mut mirrors = std::mem::take(&mut self.mirrors);
        let mut lights = lights.to_vec();
        self.draw_world(&mut mirrors, &behind, |_| {});
        let mirror = &mut mirrors[0];

        // turning around there is nobody on that seat
        if self.passenger.is_some() {
            self.child().draw(mirror, &behind);
            // the light of the dashboard
            lights.push(Light {
                at: self.car.at() + car.apply(vec3(0.05, 1.1, -0.45)),
                color: vec3(0.5, 0.46, 0.4),
                reach: 1.3,
                beam: None,
                haze: 0.0,
            });
        }
        let strange = strangeness(self.car.position);
        let stretch = (self.car.position / 90.0).floor() as i32;
        if self.passenger.is_none() && strange > 0.4 && salted(stretch, 133) < strange * 0.5 {
            let who = (salted(stretch, 135) * (cast::ALL.len() as f32 - 0.01)) as usize;
            Figure {
                who: cast::ALL[who],
                at: self.car.at() + car.apply(vec3(0.28, -0.5, -1.0)),
                height: 1.75,
                looking: None,
            }
            .draw(mirror, &behind);
        }
        resolve(
            mirror,
            &behind,
            &lights,
            mood,
            &self.palette,
            clock,
            &mut self.mirror_pixels,
        );

        // the mirror is tilted so the driver sees the back of the car
        let glass = vec3(0.36, 0.11, 0.515).normalized();
        let normal = car.apply((vec3(0.0, -0.03, -1.0) - glass).normalized());
        let (column, row, first) = screen.rays(view);
        for y in 0..screen.height {
            for x in 0..screen.width {
                let i = y * screen.width + x;
                if screen.color[i] != MIRROR {
                    continue;
                }
                let ray = first + column * x as f32 + row * y as f32;
                let bounced = back.undo(ray - normal * (2.0 * ray.dot(normal)));
                let u = mirror.width as f32 / 2.0 + bounced.x / bounced.z * mirror.focal;
                let v = mirror.height as f32 / 2.0 - bounced.y / bounced.z * mirror.focal;
                let u = (u.max(0.0) as usize).min(mirror.width - 1);
                let v = (v.max(0.0) as usize).min(mirror.height - 1);
                pixels[i] = self.mirror_pixels[v * mirror.width + u];
            }
        }
        self.mirrors = mirrors;
    }

    /// candles, box and the match that is being held
    fn draw_table(
        &self,
        screen: &mut Screen,
        view: &View,
        table: &Matches,
        lights: &mut Vec<Light>,
    ) {
        let Some((chair, _)) = self.places.iter().find_map(|place| place.chair) else {
            return;
        };
        // middle of the table, on its surface
        let center = vec3(chair.x, chair.y - 0.48, chair.z + 1.12);
        let mut model = Model::default();
        let flicker = 0.85 + 0.15 * (self.time * 9.0).sin() * (self.time * 5.3).sin();
        // everyone holds their breath, and a good match is brighter than all the candles
        let (candle, match_light) = match table.phase {
            Phase::Strike { .. } => (0.45, 0.0),
            Phase::Result { lit: true, .. } => (0.8, 3.4),
            Phase::Result { .. } => (0.3, 0.0),
            _ => (1.0, 0.0),
        };
        let mut flame = |model: &mut Model, at: Vec3, size: f32, power: f32, reach: f32| {
            model.wedge(at, vec3(0.022, 0.06, 0.022) * size, 0.1, GLOW | FLAME);
            lights.push(Light {
                at: at + vec3(0.0, 0.05, 0.0),
                color: vec3(0.42, 0.28, 0.13) * (flicker * power),
                reach,
                beam: None,
                haze: 0.12 * size,
            });
        };

        for (side, z) in [(Side::You, -0.26), (Side::Him, 0.26)] {
            for i in 0..crate::matches::CANDLES {
                let at = center + vec3(0.36 + i as f32 * 0.1, 0.0, z);
                model.block(at, vec3(0.04, 0.1, 0.04), TEXT);
                if i < table.candles[side as usize] {
                    flame(&mut model, at + vec3(0.0, 0.1, 0.0), 1.0, candle, 2.3);
                }
            }
        }
        // the box, half open
        let (red, wood) = (0x00902C28, 0x00D09848);
        let place = center + vec3(-0.3, 0.0, 0.0);
        model.block(place, vec3(0.2, 0.055, 0.12), red);
        model.block(place + vec3(0.0, 0.055, 0.0), vec3(0.14, 0.002, 0.07), TEXT);
        model.block(
            place + vec3(-0.13, 0.006, 0.0),
            vec3(0.09, 0.04, 0.108),
            wood,
        );
        match table.phase {
            Phase::Deal => {
                // standing in a row, the ones that light have a red head
                let (lit, duds) = table.left();
                let count = lit + duds;
                for i in 0..count {
                    let x = (i as f32 - (count as f32 - 1.0) / 2.0) * 0.058;
                    let foot = center + vec3(x + 0.03, 0.0, -0.16);
                    let top = foot + vec3(0.0, 0.13, 0.0);
                    let head = if i < lit {
                        GLOW | 0x00D83030
                    } else {
                        0x00403C4C
                    };
                    model.stick(foot, top, (0.009, 0.009), 4, TEXT);
                    model.ball(top, vec3(0.018, 0.024, 0.018), 6, head);
                }
            }
            // the next one waits between you two, and it doesn't say anything
            Phase::Choose => {
                let from = center + vec3(-0.12, 0.012, -0.2);
                let to = from + vec3(0.25, 0.0, 0.05);
                model.stick(from, to, (0.011, 0.011), 4, TEXT);
                model.ball(to, vec3(0.028, 0.02, 0.02), 6, 0x00803038);
            }
            _ => {}
        }
        if let Phase::Strike { face } | Phase::Result { face, .. } = table.phase {
            let hand = match face {
                Side::You => chair + vec3(0.09, -0.1, 0.38),
                Side::Him => chair + vec3(0.14, 0.02, 1.75),
            };
            let end = hand + vec3(0.02, -0.15, 0.0);
            model.stick(hand, end, (0.01, 0.01), 5, TEXT);
            model.ball(hand, vec3(0.018, 0.024, 0.018), 6, 0x00B02C2C);
            if matches!(table.phase, Phase::Result { lit: true, .. }) {
                flame(&mut model, hand, 1.9, match_light, 5.0);
            }
        }
        let still = Basis::new(0.0, 0.0);
        screen.model(view, &model, Vec3::default(), &still);
    }

    /// eyelids at the beginning and darkness at the end
    fn close_eyes(&self, pixels: &mut [u32]) {
        let blink = self
            .blink
            .map_or(0.0, |(time, _)| (time / BLINK_TIME * PI).sin());
        // the eyes also close when the chairs change
        let swap = self
            .lost
            .map_or(0.0, |time| 1.3 - (time - LOST_SWAP).abs() * 1.8);
        let bed = if self.story.ending == Some(Ending::Bed) {
            self.fade * 1.5 - 0.4
        } else {
            0.0
        };
        let night = self.night.as_ref().map_or(self.sleepy, |night| night.lids);
        let night = night::shut(night);
        let shut = (blink.max(swap).max(bed) * 1.6).max(night);
        let awake = self.stop.as_ref();
        let awake = awake.map_or_else(|| self.player.eyes_open(), Stop::lids);
        let open = awake * (1.0 - shut.max(0.0)).max(0.0);
        let middle = self.height as f32 / 2.0;
        for y in 0..self.height {
            let away = ((y as f32 + 0.5 - middle) / middle).abs();
            for x in 0..self.width {
                // the lids are round
                let bend = ((x as f32 / self.width as f32 - 0.5) * 1.6).powi(2) * 0.5;
                let lid = away + bend > open * 1.7;
                // the same trick as the colors, the pixels go off one by one
                let turn = ((x * 5 + y * 11 + (x * y) % 7) % 16) as f32 / 16.0;
                if lid || turn < self.fade * 1.05 && self.fade > 0.0 {
                    pixels[y * self.width + x] = 0;
                }
            }
        }
    }

    fn write_line(&self, pixels: &mut [u32], y: usize) {
        if let Some((line, length)) = self.story.line() {
            let left = (self.width / 2).saturating_sub(length * LETTER / 2);
            write(pixels, self.width, (left, y), &line, TEXT);
            if self.story.is_waiting() {
                let left = self.width - LETTER * 5;
                write(pixels, self.width, (left, y + LINE), "[E]", SOFT);
            }
        }
    }

    fn write_text(&self, pixels: &mut [u32]) {
        let bottom = self.height - LINE * 2;
        // a thought doesn't stop you, so it leaves room for what can be done
        let reading = self.story.is_reading();
        if reading || self.story.ending.is_some() {
            self.write_line(pixels, bottom);
            return;
        }
        self.write_line(pixels, bottom - LINE);

        let mut center = |y: usize, text: &str, color: u32| {
            write_centered(pixels, self.width, y, text, color);
        };
        // nothing can be done in these moments
        if self.lost.is_some() || self.swerve.is_some() {
            return;
        }
        if self.sleepy > 0.3 && self.night.is_none() {
            center(bottom, "[E]  OPEN YOUR EYES", TEXT);
            return;
        }
        if let Some(night) = &self.night {
            center(bottom, night.prompt(), TEXT);
            return;
        }
        if let Some(question) = self.story.question() {
            let [always, honest] = question.answers();
            // it can still be read while you think
            if let Some(line) = question.lines().last() {
                center(bottom - LINE * 2, line, SOFT);
            }
            center(bottom - LINE, &format!("[1]  {}", said(always)), TEXT);
            center(bottom, &format!("[2]  {}", said(honest)), TEXT);
            return;
        }
        if let Some(table) = &self.table {
            let (lit, duds) = table.left();
            let (light, not) = (said("WILL LIGHT"), said("WON'T"));
            let counts = format!("{lit} {light}. {duds} {not}.");
            match table.phase {
                Phase::Deal => center(bottom, &counts, TEXT),
                Phase::Choose if table.turn == Side::You => {
                    match table.heard {
                        Some(true) => center(bottom - LINE, "IT SOUNDS FULL", SOFT),
                        Some(false) => center(bottom - LINE, "IT SOUNDS HOLLOW", SOFT),
                        None => {}
                    }
                    let (his, yours) = (said("HIS FACE"), said("YOUR FACE"));
                    let mut keys = format!("W  {his}   S  {yours}");
                    if table.can_shake() {
                        keys += &format!("   {}  {}", said("SPACE"), said("SHAKE IT"));
                    }
                    center(bottom, &keys, TEXT);
                }
                Phase::Choose => center(bottom, "HE IS THINKING", SOFT),
                Phase::Strike { .. } => center(bottom, "...", SOFT),
                Phase::Result { lit: true, .. } => center(bottom, "IT LIGHTS", TITLE),
                Phase::Result { .. } => center(bottom, "NOTHING", TEXT),
                _ => {}
            }
            return;
        }

        let near_car = self.player.is_near(&self.car);
        let full = matches!(self.can, Some((_, true)));
        let tab = !self.pocket_known && self.reminded.0 > 0 && self.reminded.1 < REMIND;
        if self.resting.is_some() {
            center(bottom, "[E]  GET UP", SOFT);
        } else if matches!(self.thief, Thief::Leaving(_)) {
            // there is nothing to do
        } else if self.looks_at_radio() {
            center(bottom, self.radio_prompt(), SOFT);
        } else if full && near_car && !self.player.is_driving() {
            center(bottom, "[E]  POUR THE FUEL", TEXT);
        } else if let Some(target) = self.target().filter(|_| !self.player.is_driving()) {
            let hold = match target.action {
                Use::Move(number) if self.barriers[number].heavy => "HOLD ",
                _ => "",
            };
            center(
                bottom,
                &format!("[{}E]  {}", said(hold), said(target.prompt)),
                TEXT,
            );
        } else if self.player.is_driving() {
            let new = self.trip == 0 && self.car.position < 12.0;
            if new && self.car.speed < 1.0 {
                center(bottom, "W  GO   S  BRAKE   A D  STEER", SOFT);
            } else if self.car.speed.abs() < 0.3 {
                center(bottom, "[E]  GET OUT", SOFT);
            } else if tab {
                center(bottom, REMEMBER, TITLE);
            }
        } else if near_car {
            center(bottom, "[E]  GET IN", TEXT);
        } else if tab {
            center(bottom, REMEMBER, TITLE);
        } else if self.trip == 0 && self.reached < 5.0 {
            center(bottom, "W A S D  WALK   SHIFT  RUN   ESC  SETTINGS", SOFT);
        }
    }

    /// title and endings, over nothing
    fn write_black(&self, pixels: &mut [u32]) {
        let middle = self.height / 2;
        let mut center = |y: usize, text: &str, color: u32| {
            write_centered(pixels, self.width, y, text, color);
        };
        if self.title > 0.0 {
            if self.trip == 0 && self.title < TITLE_TIME - 0.8 && self.title > 0.7 {
                center(middle - 4, "THE ROAD DREAMS BACK", TEXT);
            }
            return;
        }
        if self.story.is_talking() {
            self.write_line(pixels, middle - 4);
            return;
        }
        if let Some(ending) = self.story.ending {
            center(middle - LINE * 5, ending.name(), TEXT);
            let of = said("OF");
            let known = format!(
                "{} {of} {MEMORIES} {}     {} {of} {} {}",
                self.story.found.len(),
                said("REMEMBERED"),
                self.dreamed(),
                Ending::ALL.len(),
                said("DREAMED")
            );
            center(middle - LINE * 3, &known, SOFT);
            // the ones that have not been dreamed yet have no name
            let seen = |one: &Ending| self.dreams.contains(one);
            for (i, one) in Ending::ALL.iter().enumerate() {
                let name = if seen(one) { said(one.name()) } else { "- - -" };
                let half = Ending::ALL.len().div_ceil(2);
                // two columns, to the sides of the middle
                let column = self.width / 2 - 66 + i / half * 132;
                let left = column - name.chars().count() * LETTER / 2;
                let y = middle - LINE + LINE * (i % half);
                write(pixels, self.width, (left, y), name, SOFT);
            }
            let mut center = |y: usize, text: &str, color: u32| {
                write_centered(pixels, self.width, y, text, color);
            };
            center(self.height - LINE * 4 + 2, self.whisper(), TITLE);
            center(self.height - LINE * 2, "[E]  CLOSE YOUR EYES", SOFT);
        }
    }
}

/// push a circle out of everything solid, true if it touched something
fn push_out(
    (places, sights, barriers): (&[Place], &Sights, &[Barrier]),
    scarecrows: &Scarecrows,
    (x, z): (&mut f32, &mut f32),
    radius: f32,
) -> bool {
    let mut touched =
        trees::stay_out(x, z, radius, &sights.clear()) | poles::stay_out(x, z, radius);
    for sight in &sights.near {
        touched |= walls::stay_out(&sight.walls, x, z, radius);
    }
    for place in places {
        touched |= place.stay_out(x, z, radius);
    }
    for barrier in barriers {
        touched |= walls::stay_out(barrier.walls(), x, z, radius);
    }
    for wall in scarecrows.walls() {
        touched |= wall.stay_out(x, z, radius);
    }
    touched
}

#[cfg(test)]
mod tests;
