use crate::ambience::{Ambience, Filter, sine};
use crate::biome::{self, Biome};
use crate::music::{self, Instrument, Note, hash};
use crate::places::MEMORIES;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

// nothing here can wait for another thread or ask for memory while playing,
// a late sound is a loud click. The game and the audio only share numbers

/// events that can be waiting to be played
const QUEUE: usize = 64;

/// what is under the feet
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Surface {
    #[default]
    Road,
    Grass,
    Floor,
    Snow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a post passes by, the number picks the note
    Post(u32),
    Step(Surface),
    CarDoor,
    /// a letter of the text appears
    Letter,
    /// someone is not there anymore
    Gone,
    Take,
    Strike,
    Flare,
    Dud,
    /// shaking a match, true if it will light
    Shake(bool),
    Bump,
    End,
    /// fuel going from one place to another
    Pour,
    /// something heavy moves
    Drag,
    /// a syllable on the phone
    Voice,
    /// a button, or a phone that hangs up
    Click,
    /// the car falls in the water
    Splash,
    /// a crow flies away
    Crow,
    /// a hand on a door
    Knock,
    /// wheels that don't turn
    Skid,
    /// the bell of a counter
    Ring,
    /// another bell that answers, from somewhere else
    Answer,
    /// someone behind you
    Scare,
    /// the pump fills the can
    Fill,
    /// a chair with weight on it
    Creak,
    /// a hand on the door of your car, far away
    Handle,
    /// the key of your car turns
    Ignition,
    /// some keys of an old piano
    Keys,
}

impl Event {
    /// events travel as plain numbers
    fn pack(self) -> u32 {
        match self {
            Event::Post(note) => note & 0xFF,
            Event::Step(surface) => 0x100 + surface as u32,
            Event::CarDoor => 0x200,
            Event::Letter => 0x300,
            Event::Gone => 0x400,
            Event::Take => 0x500,
            Event::Strike => 0x600,
            Event::Flare => 0x700,
            Event::Dud => 0x800,
            Event::Shake(lit) => 0x900 + lit as u32,
            Event::Bump => 0xA00,
            Event::End => 0xB00,
            Event::Pour => 0xC00,
            Event::Drag => 0xD00,
            Event::Voice => 0xE00,
            Event::Click => 0xF00,
            Event::Splash => 0x1000,
            Event::Crow => 0x1100,
            Event::Knock => 0x1200,
            Event::Skid => 0x1300,
            Event::Ring => 0x1400,
            Event::Answer => 0x1500,
            Event::Scare => 0x1600,
            Event::Fill => 0x1700,
            Event::Creak => 0x1800,
            Event::Handle => 0x1900,
            Event::Ignition => 0x1A00,
            Event::Keys => 0x1B00,
        }
    }

    fn unpack(number: u32) -> Event {
        match number >> 8 {
            0 => Event::Post(number & 0xFF),
            1 => Event::Step(match number & 0xFF {
                0 => Surface::Road,
                1 => Surface::Grass,
                2 => Surface::Floor,
                _ => Surface::Snow,
            }),
            2 => Event::CarDoor,
            3 => Event::Letter,
            4 => Event::Gone,
            5 => Event::Take,
            6 => Event::Strike,
            7 => Event::Flare,
            8 => Event::Dud,
            9 => Event::Shake(number & 1 == 1),
            10 => Event::Bump,
            11 => Event::End,
            12 => Event::Pour,
            13 => Event::Drag,
            14 => Event::Voice,
            15 => Event::Click,
            16 => Event::Splash,
            17 => Event::Crow,
            18 => Event::Knock,
            19 => Event::Skid,
            20 => Event::Ring,
            21 => Event::Answer,
            22 => Event::Scare,
            23 => Event::Fill,
            24 => Event::Creak,
            25 => Event::Handle,
            26 => Event::Ignition,
            _ => Event::Keys,
        }
    }
}

/// a number shared by the two threads
#[derive(Default)]
pub struct Dial(AtomicU32);

impl Dial {
    pub fn set(&self, value: f32) {
        self.0.store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// everything the game tells the music, and what the music answers
pub struct Shared {
    pub seed: AtomicU32,
    pub strange: Dial,
    /// how much of each land there is around, they add up to 1
    pub lands: [Dial; biome::COUNT],
    /// speed of the car, from 0 to 1
    pub speed: Dial,
    /// 1 while the engine runs
    pub engine: Dial,
    /// what the car plays: 0 is nothing, 1 and 2 are the sides of the tape
    pub cassette: Dial,
    /// how close a television with noise is, from 0 to 1
    pub television: Dial,
    /// 1 inside the car, 0 outside
    pub inside: Dial,
    /// how close the car is, from 0 to 1, for its engine and its radio
    pub car: Dial,
    /// height of the road, from -1 to 1, it opens and closes the sound
    pub height: Dial,
    /// how close the phone is while it rings, from 0 to 1
    pub phone: Dial,
    /// how close the table of the toll is, from 0 to 1
    pub toll: Dial,
    /// how much of the song has been found, from 0 to 1
    pub remembered: Dial,
    /// 0 is silence
    pub volume: Dial,
    /// the same for the music alone, and for everything that is not music
    pub music: Dial,
    pub effects: Dial,
    /// beat of the music, from 0 to 1, the lamps and the moon follow it
    pub pulse: Dial,
    events: [AtomicU32; QUEUE],
    written: AtomicU32,
    read: AtomicU32,
}

impl Shared {
    pub fn new(seed: u32) -> Arc<Shared> {
        let dial = Dial::default;
        let full = || Dial(AtomicU32::new(1f32.to_bits()));
        Arc::new(Shared {
            seed: AtomicU32::new(seed),
            strange: dial(),
            lands: Default::default(),
            speed: dial(),
            engine: dial(),
            cassette: dial(),
            television: dial(),
            inside: dial(),
            car: dial(),
            height: dial(),
            phone: dial(),
            toll: dial(),
            remembered: dial(),
            volume: dial(),
            music: full(),
            effects: full(),
            pulse: dial(),
            events: std::array::from_fn(|_| AtomicU32::new(0)),
            written: AtomicU32::new(0),
            read: AtomicU32::new(0),
        })
    }

    /// ask for a sound, if there are too many waiting it is forgotten
    pub fn play(&self, event: Event) {
        let written = self.written.load(Ordering::Relaxed);
        if written.wrapping_sub(self.read.load(Ordering::Acquire)) >= QUEUE as u32 {
            return;
        }
        self.events[written as usize % QUEUE].store(event.pack(), Ordering::Relaxed);
        self.written
            .store(written.wrapping_add(1), Ordering::Release);
    }

    /// nobody was listening, what is waiting would sound all at once
    pub fn forget(&self) {
        self.read
            .store(self.written.load(Ordering::Acquire), Ordering::Release);
    }

    fn next_event(&self) -> Option<Event> {
        let read = self.read.load(Ordering::Relaxed);
        if read == self.written.load(Ordering::Acquire) {
            return None;
        }
        let number = self.events[read as usize % QUEUE].load(Ordering::Relaxed);
        self.read.store(read.wrapping_add(1), Ordering::Release);
        Some(Event::unpack(number))
    }
}

const LANDS: [Biome; biome::COUNT] = biome::ALL;
/// a note that is hit: one wave moves the phase of another, so it can be a bell, a piano or a pole.
/// its brightness goes away before its volume
#[derive(Clone, Copy, Default)]
struct Bell {
    phase: f32,
    ring: f32,
    hz: f32,
    level: f32,
    bright: f32,
    fall: f32,
    pan: f32,
    /// tone of the wave that moves the other, compared with it
    ratio: f32,
    /// how much the pitch grows each second
    slide: f32,
    /// it doesn't start at once
    attack: f32,
    age: f32,
}

impl Bell {
    fn next(&mut self, bend: f32, rate: f32) -> f32 {
        let second = 1.0 / rate;
        self.age += second;
        self.hz *= 1.0 + self.slide * second;
        let hz = self.hz * bend;
        let ring = sine(&mut self.ring, hz * self.ratio, rate) * self.bright * 1.4;
        self.phase = (self.phase + hz / rate).fract();
        let grown = (self.age / self.attack.max(second)).min(1.0);
        let sound = (self.phase * TAU + ring).sin() * self.level * grown;
        self.level *= self.fall;
        self.bright *= self.fall * self.fall;
        sound
    }
}

/// a string: a bit of noise that goes around a loop and loses its sharp part each time
struct GuitarString {
    line: Vec<f32>,
    size: usize,
    at: usize,
    fall: f32,
    pan: f32,
}

/// the music is played from a tape that somebody has listened to too many times
struct Tape {
    lines: [Vec<f32>; 2],
    at: usize,
    /// seconds since it got stuck the last time
    stuck: f32,
    /// seconds until it gets stuck again
    wait: f32,
}

impl Tape {
    /// how late the tape plays, in seconds, when it changes the pitch changes
    fn delay(&self, time: f32, strange: f32) -> f32 {
        let worn = 0.0002 + 0.0035 * strange * strange;
        let wow = (time * 0.6 * TAU).sin() + 0.35 * (time * 2.3 * TAU).sin() + 1.4;
        // it slows down in one second and takes four to catch up
        let (down, up) = (self.stuck / 1.0, (self.stuck - 1.0) / 4.0);
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        wow * worn + 0.32 * ease(down) * (1.0 - ease(up))
    }

    fn next(&mut self, input: [f32; 2], delay: f32, rate: f32) -> [f32; 2] {
        let size = self.lines[0].len();
        let back = (delay * rate).clamp(1.0, size as f32 - 3.0);
        let (whole, part) = (back as usize, back.fract());
        let (a, b) = (
            (self.at + size - whole) % size,
            (self.at + size - whole - 1) % size,
        );
        let mut out = [0.0; 2];
        for (side, line) in self.lines.iter_mut().enumerate() {
            line[self.at] = input[side];
            out[side] = line[a] + (line[b] - line[a]) * part;
        }
        self.at = (self.at + 1) % size;
        out
    }
}

/// noise through a filter that closes, almost everything that is not a note
#[derive(Clone, Copy, Default)]
struct Hit {
    level: f32,
    fall: f32,
    /// how open the filter is, from 0 to 1
    open: f32,
    low: f32,
    /// a thump under the noise
    phase: f32,
    hz: f32,
    thump: f32,
    /// seconds until it sounds
    wait: f32,
}

/// one step. The ground is made of many little things that break or move under the shoe:
/// first the heel finds them, and a moment later the rest of the foot
#[derive(Clone, Copy, Default)]
struct Foot {
    surface: Surface,
    alive: bool,
    seconds: f32,
    pitch: f32,
    level: f32,
    /// the last little thing that moved, how much and its tone
    grain: f32,
    tone: f32,
    dust: Filter,
    /// the ground itself: boards have their own voice
    boards: [Filter; 2],
    soft: f32,
    phase: f32,
}

impl Foot {
    /// chance and pick are random numbers from 0 to 1
    fn next(&mut self, noise: f32, (chance, pick): (f32, f32), rate: f32) -> f32 {
        self.seconds += 1.0 / rate;
        let t = self.seconds;
        if t > 0.5 {
            self.alive = false;
            return 0.0;
        }

        // the weight arrives, goes over the foot and leaves
        let hump = |start: f32, length: f32| {
            let t = ((t - start) / length).clamp(0.0, 1.0);
            (t.sqrt() * PI).sin().max(0.0)
        };
        // weight on the ground, little things each second, their tones, how dry they are,
        // how loud, and the body
        let (weight, many, (low, high), dry, loud, body) = match self.surface {
            Surface::Road => (
                hump(0.0, 0.05) + hump(0.09, 0.16) * 0.5,
                1300.0,
                (500.0, 2100.0),
                1.1,
                0.34,
                0.16,
            ),
            Surface::Grass => (
                hump(0.0, 0.14) * 0.6 + hump(0.12, 0.22) * 0.7,
                3200.0,
                (900.0, 3900.0),
                1.5,
                0.2,
                0.10,
            ),
            Surface::Floor => (
                hump(0.0, 0.03) + hump(0.11, 0.05) * 0.45,
                700.0,
                (260.0, 900.0),
                1.2,
                0.22,
                0.12,
            ),
            // it is pressed slowly, and it complains until the end
            Surface::Snow => (
                hump(0.0, 0.26) * 0.8 + hump(0.2, 0.2) * 0.6,
                4600.0,
                (380.0, 1500.0),
                0.9,
                0.24,
                0.05,
            ),
        };

        if chance < many * weight.min(1.0) / rate {
            // most of them are small
            self.grain = noise * (0.25 + pick * pick);
            self.tone = low + (high - low) * pick;
        }
        self.grain *= 0.9;
        let dust = self
            .dust
            .next(self.grain, self.tone * self.pitch, dry, rate);
        self.soft += (dust - self.soft) * 0.4;

        // the body falls on the leg, more felt than heard
        let fall = (t / 0.004).min(1.0) * (-t / 0.028).exp();
        let hz = (52.0 + 60.0 * (-t / 0.018).exp()) * self.pitch;
        let mut ground = sine(&mut self.phase, hz, rate) * fall * body;
        if self.surface == Surface::Floor {
            let knock = noise * weight * 0.08;
            ground += self.boards[0].next(knock, 172.0 * self.pitch, 0.22, rate);
            ground += self.boards[1].next(knock, 296.0 * self.pitch, 0.3, rate) * 0.5;
        }
        (self.soft * loud + ground) * self.level
    }
}

/// an engine is a row of small explosions, and a long pipe where they can be heard
#[derive(Default)]
struct Motor {
    /// turns each second
    turns: f32,
    gear: usize,
    /// seconds since the last change of gear
    shifted: f32,
    /// how much it is asked to pull, from 0 to 1
    pull: f32,
    before: f32,
    /// where the two turns of a whole cycle are, from 0 to 1
    cycle: f32,
    burst: f32,
    pipe: [Filter; 3],
    fan: f32,
    tires: [f32; 2],
}

/// the speed where each gear ends
const GEARS: [f32; 4] = [0.2, 0.42, 0.68, 1.1];

impl Motor {
    /// what is heard of the engine and of the wheels
    fn next(&mut self, speed: f32, running: f32, noise: f32, rate: f32) -> [f32; 2] {
        let second = 1.0 / rate;
        self.shifted += second;
        let faster = (speed - self.before) * rate;
        self.before = speed;
        let wanted = (faster * 9.0).clamp(0.0, 1.0);
        self.pull += (wanted - self.pull) * second * 5.0;

        // it goes down later than it goes up, so it doesn't doubt
        if self.shifted > 0.6 {
            if speed > GEARS[self.gear] && self.gear + 1 < GEARS.len() {
                (self.gear, self.shifted) = (self.gear + 1, 0.0);
            } else if self.gear > 0 && speed < GEARS[self.gear - 1] - 0.06 {
                (self.gear, self.shifted) = (self.gear - 1, 0.0);
            }
        }
        // the foot leaves the pedal for a moment
        let clutch = (self.shifted / 0.35).min(1.0);
        let idle = 12.5;
        let wanted = (idle + 30.0 * speed / GEARS[self.gear]).max(idle) * running;
        self.turns += (wanted - self.turns) * second * 5.0;

        // four cylinders, and none of them is like the others
        let old = (self.cycle * 4.0) as usize;
        self.cycle = (self.cycle + self.turns * 0.5 * second).fract();
        let now = (self.cycle * 4.0) as usize;
        let force = 0.35 + 0.65 * self.pull * clutch;
        if now != old {
            self.burst = [1.0, 0.82, 0.94, 0.7][now % 4] * (0.93 + 0.07 * noise) * force;
        }
        let blast = self.burst * (1.0 + noise * 0.35);
        self.burst *= 1.0 - (260.0 * second);

        let deep = self.pipe[0].next(blast, 74.0, 0.5, rate);
        let throat = self.pipe[1].next(blast, 168.0 + 60.0 * speed, 0.45, rate);
        let metal = self.pipe[2].next(blast, 520.0, 0.8, rate);
        // the belt and the fan
        self.fan += (noise - self.fan) * 0.05;
        let engine = deep * 0.9 + throat * 0.55 + metal * 0.16 * force + self.fan * 0.02;

        // the road under the wheels, it is what is heard the most when going fast
        self.tires[0] += (noise - self.tires[0]) * (0.015 + 0.03 * speed);
        self.tires[1] += (self.tires[0] - self.tires[1]) * 0.004;
        let road = (self.tires[0] - self.tires[1]) * speed.powf(1.3);
        [engine * running, road]
    }
}

/// something that is poured. A liquid sounds because of its bubbles: each one is a short
/// note that goes up, and the big ones are lower
#[derive(Default)]
struct Pouring {
    /// seconds since it started, and how long it lasts
    seconds: f32,
    length: f32,
    /// a machine pushes it, it doesn't fall from a can
    pump: bool,
    /// the bubbles: phase, tone and level
    bubbles: [(f32, f32, f32); 6],
    next: usize,
    /// seconds until the can takes air again
    gulp: f32,
    water: Filter,
    motor: f32,
}

impl Pouring {
    fn next(&mut self, noise: f32, (chance, pick): (f32, f32), rate: f32) -> f32 {
        if self.seconds >= self.length {
            return 0.0;
        }
        let second = 1.0 / rate;
        self.seconds += second;
        self.gulp -= second;
        let part = self.seconds / self.length;
        // it starts and ends little by little
        let flow = (self.seconds / 0.25).min(1.0) * ((1.0 - part) * 6.0).min(1.0);

        let gulp = !self.pump && self.gulp <= 0.0;
        if gulp {
            self.gulp = 0.17 + pick * 0.09;
        }
        if gulp || chance < 45.0 / rate {
            // the space for the air is smaller as it fills
            let small = 420.0 + pick * pick * 900.0 + 260.0 * part;
            let hz = if gulp { 130.0 + 70.0 * pick } else { small };
            let level = if gulp { 0.16 } else { 0.02 + 0.03 * pick };
            self.bubbles[self.next] = (0.0, hz, level * flow);
            self.next = (self.next + 1) % self.bubbles.len();
        }
        let mut sound = 0.0;
        for (phase, hz, level) in &mut self.bubbles {
            sound += sine(phase, *hz, rate) * *level;
            // big ones last longer
            *level *= 1.0 - *hz * 0.09 * second;
            *hz *= 1.0 + 3.2 * second;
        }
        let hiss = self.water.next(noise, 700.0 + 900.0 * part, 1.6, rate);
        sound += hiss * flow * if self.pump { 0.03 } else { 0.018 };
        if self.pump {
            // the motor inside, it works harder at the end
            let hum = sine(&mut self.motor, 49.0 + 4.0 * part, rate);
            sound += (hum * 2.5).tanh() * 0.05 * flow;
        }
        sound
    }
}

/// a crow: its throat opens and closes very fast, and most of what is heard is its beak
#[derive(Clone, Copy, Default)]
struct Caw {
    /// seconds since it started, below 0 it still has to open the beak
    seconds: f32,
    length: f32,
    phase: f32,
    hz: f32,
    level: f32,
    beak: [Filter; 2],
}

impl Caw {
    fn next(&mut self, noise: f32, rate: f32) -> f32 {
        self.seconds += 1.0 / rate;
        if self.seconds < 0.0 || self.seconds > self.length {
            return 0.0;
        }
        let t = self.seconds / self.length;
        let open = (t / 0.12).min(1.0) * ((1.0 - t) / 0.35).min(1.0);
        // it goes up at the start and falls at the end, and it never holds the note
        let hz = self.hz * (0.86 + 0.2 * (t * PI).sin() - 0.1 * t) * (1.0 + noise * 0.05);
        self.phase = (self.phase + hz / rate).fract();
        let pulse = (1.0 - self.phase * 2.6).max(0.0) - 0.19;
        let throat = pulse * (0.75 + noise * 0.55);
        let low = self.beak[0].next(throat, 1150.0, 0.45, rate);
        let high = self.beak[1].next(throat, 1750.0, 0.5, rate);
        (low + high * 0.7) * open * self.level
    }
}

/// a line of memory that repeats what enters, quieter each time
struct Echo {
    line: Vec<f32>,
    at: usize,
    low: f32,
}

impl Echo {
    fn new(seconds: f32, rate: f32) -> Echo {
        Echo {
            line: vec![0.0; (seconds * rate) as usize + 1],
            at: 0,
            low: 0.0,
        }
    }

    fn next(&mut self, input: f32, back: f32) -> f32 {
        let out = self.line[self.at];
        // each repetition is darker than the one before
        self.low += (out - self.low) * 0.35;
        self.line[self.at] = input + self.low * back;
        self.at = (self.at + 1) % self.line.len();
        out
    }
}

pub struct Synth {
    shared: Arc<Shared>,
    rate: f32,
    seed: u32,
    noise: u32,
    /// samples played
    clock: u64,
    ambience: Ambience,
    motor: Motor,
    bells: [Bell; 24],
    next_bell: usize,
    /// the notes that come out of the radio of the car
    radio: [Bell; 20],
    next_radio: usize,
    radio_low: [f32; 2],
    /// steps of the song of the tape, and how much is left of this one, in seconds
    tape_step: u32,
    tape_left: f32,
    /// how much the tape is heard, from 0 to 1, and which side it is
    cassette: f32,
    side: music::Side,
    television: f32,
    snow: f32,
    strings: [GuitarString; 9],
    next_string: usize,
    tape: Tape,
    /// steps of the music so far, and how much is left of this one, in seconds
    step: u32,
    step_left: f32,
    hits: [Hit; 24],
    next_hit: usize,
    pouring: Pouring,
    caws: [Caw; 5],
    next_caw: usize,
    feet: [Foot; 3],
    steps: usize,
    echoes: [Echo; 8],
    wind: [f32; 2],
    /// the sound of the car heard from the seat
    cabin: f32,
    phone: [f32; 2],
    thud: f32,
    thud_phase: f32,
    /// seconds until the music box plays its next note
    box_wait: f32,
    box_note: u32,
    low: [f32; 2],
    // the dials move in steps, these follow them without clicks
    strange: f32,
    lands: [f32; biome::COUNT],
    speed: f32,
    inside: f32,
    near_car: f32,
    running: f32,
    height: f32,
    toll: f32,
    volume: f32,
    /// how loud the music and the rest are
    parts: [f32; 2],
}

impl Synth {
    pub fn new(shared: Arc<Shared>, rate: f32) -> Synth {
        let times = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.42, 0.63];
        Synth {
            seed: shared.seed.load(Ordering::Relaxed),
            shared,
            rate,
            noise: 1,
            clock: 0,
            ambience: Ambience::default(),
            motor: Motor::default(),
            bells: [Bell::default(); 24],
            next_bell: 0,
            radio: [Bell::default(); 20],
            next_radio: 0,
            radio_low: [0.0; 2],
            tape_step: 0,
            tape_left: 0.0,
            cassette: 0.0,
            side: music::Side::A,
            television: 0.0,
            snow: 0.0,
            strings: std::array::from_fn(|_| GuitarString {
                // the lowest note it can play
                line: vec![0.0; (rate / 38.0) as usize],
                size: 1,
                at: 0,
                fall: 0.0,
                pan: 0.5,
            }),
            next_string: 0,
            tape: Tape {
                lines: [(); 2].map(|_| vec![0.0; (rate * 0.4) as usize]),
                at: 0,
                stuck: 9.0,
                wait: 20.0,
            },
            step: 0,
            step_left: 1.0,
            hits: [Hit::default(); 24],
            next_hit: 0,
            pouring: Pouring::default(),
            caws: [Caw::default(); 5],
            next_caw: 0,
            feet: [Foot::default(); 3],
            steps: 0,
            echoes: times.map(|seconds| Echo::new(seconds, rate)),
            wind: [0.0; 2],
            cabin: 0.0,
            phone: [0.0; 2],
            thud: 0.0,
            thud_phase: 0.0,
            box_wait: 14.0,
            box_note: 0,
            low: [0.0; 2],
            strange: 0.0,
            lands: LANDS.map(|land| (land == Biome::Woods) as i32 as f32),
            speed: 0.0,
            inside: 0.0,
            near_car: 0.0,
            running: 0.0,
            height: 0.0,
            toll: 0.0,
            volume: 0.0,
            parts: [1.0; 2],
        }
    }

    /// lowest note of the trip, it slides when the land changes
    fn root(&self) -> f32 {
        let shift: f32 = LANDS
            .iter()
            .zip(self.lands)
            .map(|(&land, amount)| music::shift(land) * amount)
            .sum();
        41.2 * 2f32.powf(((hash(self.seed, 1) * 7.0).floor() + shift) / 12.0)
    }

    /// the land that is heard the most
    fn land(&self) -> Biome {
        let mut best = 0;
        for (i, amount) in self.lands.iter().enumerate() {
            if *amount > self.lands[best] {
                best = i;
            }
        }
        LANDS[best]
    }

    /// frequency of a step of the scale, 7 steps are an octave
    fn note(&self, step: i32) -> f32 {
        self.hz(music::pitch(self.land(), step))
    }

    fn hz(&self, semitones: f32) -> f32 {
        self.root() * 2f32.powf(semitones / 12.0)
    }

    fn bell(&mut self, hz: f32, level: f32, seconds: f32, pan: f32) {
        self.bells[self.next_bell] = Bell {
            hz,
            level,
            bright: 1.0,
            fall: (-1.0 / (seconds * self.rate)).exp(),
            pan,
            ratio: 3.01,
            ..Bell::default()
        };
        self.next_bell = (self.next_bell + 1) % self.bells.len();
    }

    /// play a note of the composer, amount is how much its land is heard
    fn play(&mut self, note: Note, amount: f32) {
        let hz = self.hz(note.semitones);
        let level = note.level * amount;
        if note.on == Instrument::Guitar {
            return self.pluck(hz, level, note.seconds, note.pan);
        }
        self.bells[self.next_bell] = self.strike(Note { level, ..note }, hz);
        self.next_bell = (self.next_bell + 1) % self.bells.len();
    }

    /// how each instrument is hit
    fn strike(&self, note: Note, hz: f32) -> Bell {
        // ratio, brightness, slide and attack
        let (ratio, bright, slide, attack) = match note.on {
            Instrument::Piano => (2.002, 0.55, 0.0, 0.004),
            Instrument::Drop => (1.0, 0.15, 1.6, 0.003),
            Instrument::Metal => (1.414, 3.2, 0.0, 0.0005),
            Instrument::Bass => (0.5, 1.9, 0.0, 0.004),
            Instrument::Glass => (2.756, 0.35, 0.0, 0.7),
            // these two don't ring
            Instrument::Guitar | Instrument::Brush => (1.0, 0.0, 0.0, 0.004),
        };
        Bell {
            hz,
            level: note.level,
            bright,
            fall: (-1.0 / (note.seconds * 0.45 * self.rate)).exp(),
            pan: note.pan,
            ratio,
            slide,
            attack,
            ..Bell::default()
        }
    }

    /// one step of the song of the tape
    fn turn_tape(&mut self) {
        self.tape_left += music::tape_step(self.side);
        let root = 98.0 * 2f32.powf((hash(self.seed, 3) * 6.0).floor() / 12.0);
        for note in music::tape(self.seed, self.side, self.tape_step)
            .into_iter()
            .flatten()
        {
            if note.on == Instrument::Brush {
                self.hit(note.level * self.cassette, note.seconds, 0.35, 0.0, 0.0);
                continue;
            }
            let hz = root * 2f32.powf(note.semitones / 12.0);
            self.radio[self.next_radio] = self.strike(note, hz);
            self.next_radio = (self.next_radio + 1) % self.radio.len();
        }
        self.tape_step += 1;
    }

    fn pluck(&mut self, hz: f32, level: f32, seconds: f32, pan: f32) {
        let i = self.next_string;
        self.next_string = (i + 1) % self.strings.len();
        let size = ((self.rate / hz) as usize).clamp(8, self.strings[i].line.len());
        let mut soft = 0.0;
        for k in 0..size {
            // a finger, not a pick
            soft += (self.random_noise() - soft) * 0.45;
            self.strings[i].line[k] = soft * level * 1.6;
        }
        let string = &mut self.strings[i];
        (string.size, string.at, string.pan) = (size, 0, pan);
        string.fall = (-1.0 / (hz * seconds * 0.6)).exp();
    }

    /// one step of the music: each land plays what it has to
    fn advance(&mut self) {
        self.step += 1;
        let mut length = 0.0;
        for (i, land) in LANDS.into_iter().enumerate() {
            let amount = self.lands[i];
            length += music::rhythm(land).step * amount;
            if amount < 0.02 {
                continue;
            }
            for note in music::notes(self.seed, land, self.step, self.strange)
                .into_iter()
                .flatten()
            {
                self.play(note, amount);
            }
        }
        let hurry = 0.88 + 0.2 * self.speed + 0.5 * self.toll;
        self.step_left += length / hurry;
        if self.step.is_multiple_of(music::rhythm(self.land()).beat) {
            self.thud = 1.0;
            // starting in the middle of the wave would click
            self.thud_phase = 0.0;
        }

        // the more you drive, the more often the tape gets stuck
        if self.tape.wait <= 0.0 && self.strange > 0.2 {
            self.tape.stuck = 0.0;
            self.tape.wait = 34.0 - 22.0 * self.strange + self.random_noise() * 8.0;
        }
    }

    /// noise and thump, seconds is how long it lasts
    fn hit(&mut self, level: f32, seconds: f32, open: f32, thump: f32, hz: f32) {
        self.hit_later(0.0, level, seconds, open, (thump, hz));
    }

    /// the same after a moment, so one event can have several parts
    fn hit_later(&mut self, wait: f32, level: f32, seconds: f32, open: f32, thump: (f32, f32)) {
        let (thump, hz) = thump;
        self.hits[self.next_hit] = Hit {
            level,
            fall: (-1.0 / (seconds * self.rate)).exp(),
            open,
            thump,
            hz,
            wait,
            ..Hit::default()
        };
        self.next_hit = (self.next_hit + 1) % self.hits.len();
    }

    fn start(&mut self, event: Event) {
        match event {
            Event::Post(number) => {
                // the air moves, and only some of them have something to say
                self.hit(0.05 + 0.09 * self.speed, 0.07, 0.1, 0.0, 0.0);
                if hash(self.seed, 800 + number / 2) > 0.16 {
                    return;
                }
                let steps = [0, 4, 7, 2, 9, 5, 11, 7];
                let chord = music::chord(self.seed, self.land(), self.step);
                let on = match self.land() {
                    Biome::Woods => Instrument::Piano,
                    Biome::Fields => Instrument::Guitar,
                    Biome::Marsh | Biome::Bloom => Instrument::Drop,
                    Biome::Wires => Instrument::Metal,
                    Biome::Ash | Biome::Frost => Instrument::Glass,
                };
                let note = Note {
                    on,
                    semitones: music::pitch(
                        self.land(),
                        chord + steps[number as usize % steps.len()] + 14,
                    ),
                    level: 0.05 + 0.04 * hash(self.seed, number),
                    seconds: 1.6,
                    pan: if number & 8 == 0 { 0.2 } else { 0.8 },
                };
                self.play(note, 1.0);
            }
            Event::Step(surface) => {
                self.steps += 1;
                let foot = Foot {
                    surface,
                    alive: true,
                    // no two steps are the same, and one leg is a bit heavier
                    pitch: 1.0 + self.random_noise() * 0.16,
                    level: 0.85 + self.random_noise() * 0.2 + (self.steps % 2) as f32 * 0.1,
                    ..Foot::default()
                };
                self.feet[self.steps % self.feet.len()] = foot;
            }
            Event::CarDoor => {
                // the handle, the door with all its weight, and the lock
                self.hit(0.12, 0.012, 0.5, 0.0, 0.0);
                self.hit_later(0.16, 0.5, 0.045, 0.06, (0.55, 58.0));
                self.hit_later(0.16, 0.2, 0.09, 0.03, (0.2, 104.0));
                self.hit_later(0.185, 0.16, 0.01, 0.6, (0.0, 0.0));
            }
            Event::Letter => self.bell(self.note(28), 0.012, 0.03, 0.5),
            Event::Gone => {
                self.bell(self.note(14) * 1.03, 0.10, 2.5, 0.3);
                self.bell(self.note(15), 0.10, 2.5, 0.7);
                self.hit(0.16, 0.5, 0.05, 0.3, 34.0);
            }
            Event::Take => {
                for (i, step) in [14, 18, 21, 25].into_iter().enumerate() {
                    let level = 0.07 - i as f32 * 0.01;
                    self.bell(self.note(step), level, 2.2, 0.35 + i as f32 * 0.1);
                }
            }
            Event::Strike => self.hit(0.28, 0.16, 0.75, 0.0, 0.0),
            Event::Flare => {
                self.hit(0.45, 0.5, 0.4, 0.6, 44.0);
                self.bell(self.note(15), 0.12, 3.0, 0.5);
                self.bell(self.note(21) * 0.98, 0.10, 3.0, 0.5);
            }
            Event::Dud => self.hit(0.12, 0.04, 0.3, 0.12, 90.0),
            Event::Shake(lit) => {
                // the heavy ones are full
                let (hz, open) = if lit { (110.0, 0.12) } else { (420.0, 0.5) };
                self.hit(0.18, 0.05, open, 0.22, hz);
            }
            Event::Bump => self.hit(0.4, 0.09, 0.08, 0.7, 48.0),
            Event::Pour => {
                // the cap of the tank first
                self.hit(0.12, 0.012, 0.5, 0.08, 310.0);
                self.pouring = Pouring {
                    length: 4.2,
                    ..Pouring::default()
                };
            }
            Event::Fill => {
                // the handle leaves its place, and at the end the pump stops by itself
                self.hit(0.2, 0.014, 0.5, 0.16, 240.0);
                self.hit_later(3.6, 0.3, 0.012, 0.6, (0.3, 150.0));
                self.pouring = Pouring {
                    length: 3.6,
                    pump: true,
                    ..Pouring::default()
                };
            }
            Event::Ring | Event::Answer => {
                let far = event == Event::Answer;
                // two partials that are almost the same, they beat against each other
                for (hz, level, seconds) in [
                    (2090.0, 0.075, 1.5),
                    (2097.0, 0.05, 1.7),
                    (5480.0, 0.03, 0.5),
                ] {
                    let (hz, level) = if far {
                        (hz * 0.94, level * 0.3)
                    } else {
                        (hz, level)
                    };
                    self.bell(hz, level, seconds, if far { 0.12 } else { 0.5 });
                    let last = (self.next_bell + self.bells.len() - 1) % self.bells.len();
                    self.bells[last].bright = 0.1;
                }
                if !far {
                    self.hit(0.1, 0.006, 0.7, 0.0, 0.0);
                }
            }
            Event::Scare => {
                // a lot of notes that don't want to be together
                self.hit(1.1, 0.5, 0.12, 1.4, 41.0);
                self.hit(0.5, 0.18, 0.6, 0.0, 0.0);
                for (i, step) in [22.0, 23.0, 28.6, 29.7, 35.2, 41.0].into_iter().enumerate() {
                    let at = self.next_bell;
                    self.bell(self.hz(step), 0.2, 0.9, i as f32 / 5.0);
                    (self.bells[at].bright, self.bells[at].ratio) = (2.6, 1.51);
                    self.bells[at].slide = -0.05 * i as f32;
                }
            }
            Event::Keys => {
                let chord = music::chord(self.seed, self.land(), self.step);
                for (i, step) in [7, 11, 14, 16].into_iter().enumerate() {
                    let note = Note {
                        on: Instrument::Piano,
                        // nobody has tuned it
                        semitones: music::pitch(self.land(), chord + step)
                            + self.random_noise() * 0.35,
                        level: 0.13,
                        seconds: 3.2,
                        pan: 0.35 + i as f32 * 0.1,
                    };
                    self.play(note, 1.0);
                }
            }
            Event::Creak => {
                for i in 0..5 {
                    let wait = i as f32 * 0.055 + self.random_noise().abs() * 0.03;
                    let hz = 205.0 + i as f32 * 16.0;
                    self.hit_later(wait, 0.05, 0.014, 0.35, (0.1, hz));
                }
            }
            Event::Handle => {
                self.hit(0.07, 0.012, 0.3, 0.05, 210.0);
                self.hit_later(0.3, 0.09, 0.05, 0.05, (0.22, 62.0));
            }
            Event::Ignition => {
                // the starter turns the engine until it wakes up
                for i in 0..7 {
                    let level = 0.1 - (i % 2) as f32 * 0.03;
                    self.hit_later(i as f32 * 0.115, level, 0.045, 0.12, (0.2, 78.0));
                }
                self.hit_later(0.86, 0.3, 0.2, 0.06, (0.6, 52.0));
            }
            Event::Drag => {
                self.hit(0.5, 0.35, 0.05, 0.25, 58.0);
                self.hit(0.12, 0.25, 0.3, 0.0, 0.0);
            }
            Event::Voice => {
                // someone who talks through a wire, there are no words
                let hz = 185.0 * (1.0 + self.random_noise() * 0.22);
                self.bells[self.next_bell] = Bell {
                    hz,
                    level: 0.085,
                    bright: 2.4 + self.random_noise(),
                    fall: (-1.0 / (0.045 * self.rate)).exp(),
                    pan: 0.72,
                    ratio: 5.0,
                    slide: self.random_noise() * 1.5,
                    attack: 0.012,
                    ..Bell::default()
                };
                self.next_bell = (self.next_bell + 1) % self.bells.len();
            }
            Event::Crow => {
                // wings against the air, slower each time
                let mut wait = 0.0;
                for i in 0..6 {
                    self.hit_later(wait, 0.12 - i as f32 * 0.017, 0.022, 0.07, (0.0, 0.0));
                    wait += 0.075 + i as f32 * 0.012;
                }
                // most of them complain, one, two or three times
                let (luck, voice) = (self.random_noise(), self.random_noise());
                if luck > -0.2 {
                    let times = 1 + ((luck + 0.2) * 2.4) as i32;
                    for i in 0..times {
                        self.caws[self.next_caw] = Caw {
                            seconds: -0.12 - i as f32 * (0.36 + voice * 0.04),
                            length: 0.24 + voice * 0.05,
                            hz: 430.0 * (1.0 + voice * 0.16),
                            level: 0.34 - i as f32 * 0.06,
                            ..Caw::default()
                        };
                        self.next_caw = (self.next_caw + 1) % self.caws.len();
                    }
                }
            }
            Event::Knock => {
                for (wait, level) in [(0.0, 0.3), (0.21, 0.24), (0.4, 0.34)] {
                    self.hit_later(wait, level, 0.03, 0.12, (level * 1.3, 118.0));
                }
            }
            Event::Skid => {
                self.hit(0.3, 1.6, 0.5, 0.0, 0.0);
                self.hit(0.0, 1.9, 0.1, 0.1, 610.0);
            }
            Event::Splash => {
                self.hit(0.5, 0.45, 0.16, 0.0, 0.0);
                self.hit(0.2, 0.9, 0.35, 0.16, 74.0);
            }
            Event::Click => self.hit(0.22, 0.012, 0.55, 0.16, 140.0),
            Event::End => {
                for step in [0, 7, 11, 14] {
                    self.bell(self.note(step), 0.16, 6.0, 0.5);
                }
            }
        }
    }

    /// a random number between -1 and 1
    fn random_noise(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// things that don't need to happen on every sample
    fn control(&mut self) {
        while let Some(event) = self.shared.next_event() {
            self.start(event);
        }
        self.seed = self.shared.seed.load(Ordering::Relaxed);
        let side = match self.shared.cassette.get() {
            side if side >= 2.0 => music::Side::B,
            _ => music::Side::A,
        };
        if side != self.side {
            (self.side, self.tape_step) = (side, 0);
        }
        self.ambience.tune(self.seed, self.root());
        self.shared.pulse.set(self.thud);

        // the song of the tape, it has as many notes as things you remember
        let known = (self.shared.remembered.get() * MEMORIES as f32).round() as u32;
        if self.box_wait <= 0.0 && known > 0 {
            let steps = [0, 4, 2, 6, 5, 7, 4, 0];
            let step = steps[self.box_note as usize % steps.len()] + 21;
            self.bell(self.note(step), 0.075, 1.8, 0.5);
            self.box_note += 1;
            self.box_wait = 0.62;
            if self.box_note > known {
                self.box_note = 0;
                self.box_wait = 17.0 - known as f32 * 1.5;
            }
        }
    }

    /// the next sample, left and right
    pub fn next(&mut self) -> (f32, f32) {
        if self.clock.is_multiple_of(64) {
            self.control();
        }
        self.clock += 1;
        let rate = self.rate;
        let second = 1.0 / rate;
        self.box_wait -= second;
        self.tape.wait -= second;
        self.tape.stuck += second;
        self.step_left -= second;
        if self.step_left <= 0.0 {
            self.advance();
        }

        let follow = 4.0 * second;
        self.strange += (self.shared.strange.get() - self.strange) * follow;
        for (land, dial) in self.lands.iter_mut().zip(&self.shared.lands) {
            *land += (dial.get() - *land) * follow * 0.25;
        }
        self.speed += (self.shared.speed.get() - self.speed) * follow;
        self.inside += (self.shared.inside.get() - self.inside) * follow;
        self.near_car += (self.shared.car.get() - self.near_car) * follow;
        self.running += (self.shared.engine.get() - self.running) * follow;
        self.height += (self.shared.height.get() - self.height) * follow * 0.3;
        self.toll += (self.shared.toll.get() - self.toll) * follow;
        self.volume += (self.shared.volume.get() - self.volume) * follow * 0.4;
        for (part, dial) in (self.parts.iter_mut()).zip([&self.shared.music, &self.shared.effects])
        {
            *part += (dial.get() - *part) * follow * 0.4;
        }
        let strange = self.strange;
        let time = (self.clock as f64 / rate as f64) as f32;

        let wires = self.lands[3];
        let (noise, random) = (self.random_noise(), self.random_noise() * 0.5 + 0.5);
        let bed = self
            .ambience
            .next(self.lands, strange, time, (noise, random), rate);
        let mut music = bed.music;

        for string in &mut self.strings {
            if string.fall == 0.0 {
                continue;
            }
            let next = (string.at + 1) % string.size;
            let sound = string.line[string.at];
            string.line[string.at] = (sound + string.line[next]) * 0.5 * string.fall;
            string.at = next;
            music[0] += sound * (1.0 - string.pan);
            music[1] += sound * string.pan;
        }

        // it is the same everywhere, only a bit closer inside the car
        let open = 0.5 + 0.08 * self.height;
        for (low, sound) in self.low.iter_mut().zip(&mut music) {
            *low += (*sound - *low) * open;
            *sound = *low * (0.88 + 0.12 * self.inside);
        }

        let mut wet = 0.0;
        for bell in &mut self.bells {
            if bell.level < 1e-5 {
                continue;
            }
            let sound = bell.next(1.0, rate);
            music[0] += sound * (1.0 - bell.pan);
            music[1] += sound * bell.pan;
            wet += sound * 0.7;
        }

        // everything that is music goes through the tape
        let delay = self.tape.delay(time, strange);
        music = self.tape.next(music, delay, rate);
        for sound in &mut music {
            // the tape is burnt too, but not louder
            let burnt = 1.0 + 7.0 * strange * strange;
            *sound = (*sound * burnt).tanh() / burnt.powf(0.8);
        }

        // the tape of the car. The more strange the land, the more it melts
        let wanted = self.shared.cassette.get();
        self.cassette += (wanted.min(1.0) - self.cassette) * follow * 1.5;
        let mut radio = 0.0;
        if self.cassette > 0.001 {
            self.tape_left -= second;
            if self.tape_left <= 0.0 && wanted > 0.0 {
                self.turn_tape();
            }
            let melt = strange * strange;
            let bend = 1.0
                + (time * 0.9 * TAU).sin() * (0.003 + 0.016 * melt)
                + (time * 0.13 * TAU).sin() * 0.05 * melt;
            for bell in &mut self.radio {
                if bell.level > 1e-5 {
                    radio += bell.next(bend, rate);
                }
            }
            // a small loudspeaker: no lows and no highs, and the breath of the tape
            radio = (radio * 2.2).tanh() + self.noise as f32 / u32::MAX as f32 * 0.006;
            self.radio_low[0] += (radio - self.radio_low[0]) * 0.3;
            self.radio_low[1] += (self.radio_low[0] - self.radio_low[1]) * 0.012;
            let heard = self.cassette * self.near_car;
            radio = (self.radio_low[0] - self.radio_low[1]) * heard * 0.6;
            // two songs at the same time are none, the other one waits
            let left = (1.0 - heard * 1.6).max(0.0);
            music = music.map(|sound| sound * left);
            wet *= left;
        }

        // until here everything was music, also the tape
        let [loud, effects] = self.parts;
        music = music.map(|sound| sound * loud);
        wet *= loud;
        radio *= loud;

        // a slow heart, with the strangeness and with the toll it comes closer
        let near = (strange * 0.55).max(self.toll).max(wires * 0.9);
        self.thud *= 1.0 - 5.5 * second;
        let hz = 38.0 + 45.0 * self.thud * self.thud;
        let thud = sine(&mut self.thud_phase, hz, rate) * self.thud * near * 0.3;

        // things that are really there
        let mut world = bed.world;
        for hit in &mut self.hits {
            if hit.wait > 0.0 {
                hit.wait -= second;
                continue;
            }
            if hit.level + hit.thump < 1e-5 {
                continue;
            }
            hit.low += (noise * hit.level - hit.low) * hit.open;
            let hz = hit.hz;
            world += hit.low + sine(&mut hit.phase, hz, rate) * hit.thump * 0.5;
            hit.level *= hit.fall;
            hit.thump *= hit.fall;
        }

        let luck = (self.random_noise().abs(), self.random_noise().abs());
        world += self.pouring.next(noise, luck, rate);
        for caw in &mut self.caws {
            let sound = caw.next(noise, rate);
            world += sound;
            wet += sound * 0.5;
        }
        for i in 0..self.feet.len() {
            if self.feet[i].alive {
                let noise = self.random_noise();
                let luck = (self.random_noise().abs(), self.random_noise().abs());
                world += self.feet[i].next(noise, luck, rate);
            }
        }

        let gusts = 0.6 + 0.4 * (time * 0.21).sin() * (time * 0.083).sin();
        let blow = (0.02 + 0.05 * self.speed) * gusts;
        self.wind[0] += (noise - self.wind[0]) * blow;
        self.wind[1] += (self.wind[0] - self.wind[1]) * 0.08;
        world += self.wind[1] * (0.55 - 0.2 * self.inside);
        self.television += (self.shared.television.get() - self.television) * follow;
        if self.television > 0.001 {
            // only the sharp part of the noise, and it trembles
            self.snow += (noise - self.snow) * 0.45;
            let tremble = 0.8 + 0.2 * (time * 59.0 * TAU).sin();
            world += (noise - self.snow) * self.television * self.television * 0.085 * tremble;
        }
        let [engine, road] = self.motor.next(self.speed, self.running, noise, rate);
        // from inside, the car takes away everything sharp
        let near = (engine * 0.2 + road * 0.16) * self.near_car;
        self.cabin += (near - self.cabin) * 0.045;
        world += near + (self.cabin * 1.5 - near) * self.inside;

        // an old bell, one second yes and two no
        let phone = self.shared.phone.get();
        if phone > 0.0 && time % 3.0 < 1.1 {
            let tremble = if (time * 22.0).fract() < 0.5 {
                1.0
            } else {
                0.2
            };
            let ring =
                sine(&mut self.phone[0], 1040.0, rate) + sine(&mut self.phone[1], 1297.0, rate);
            let ring = ring * tremble * phone * phone * 0.05;
            world += ring;
            wet += ring * effects;
        }

        // the loudspeaker of the car is in the world, but it is music
        world = world * effects + radio;

        // a big room that isn't there
        let send = wet + (music[0] + music[1]) * 0.35 + world * 0.12;
        let mut tail = [0.0; 2];
        for (i, echo) in self.echoes.iter_mut().enumerate() {
            let back = if i < 6 { 0.86 + 0.06 * strange } else { 0.5 };
            tail[i % 2] += echo.next(send * 0.16, back) * if i < 6 { 0.5 } else { 1.1 };
        }

        let master = self.volume * 2.1;
        let finish =
            |music: f32, tail: f32| ((music + tail + thud * effects + world) * master).tanh();
        (finish(music[0], tail[0]), finish(music[1], tail[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVENTS: [Event; 32] = [
        Event::Step(Surface::Road),
        Event::Step(Surface::Grass),
        Event::Step(Surface::Floor),
        Event::Step(Surface::Snow),
        Event::Shake(true),
        Event::Shake(false),
        Event::Post(3),
        Event::CarDoor,
        Event::Letter,
        Event::Gone,
        Event::Take,
        Event::Strike,
        Event::Flare,
        Event::Dud,
        Event::Bump,
        Event::End,
        Event::Pour,
        Event::Drag,
        Event::Voice,
        Event::Click,
        Event::Splash,
        Event::Crow,
        Event::Knock,
        Event::Skid,
        Event::Ring,
        Event::Answer,
        Event::Scare,
        Event::Fill,
        Event::Creak,
        Event::Handle,
        Event::Ignition,
        Event::Keys,
    ];

    #[test]
    fn the_music_and_the_rest_can_be_turned_off() {
        let power = |music: f32, effects: f32| -> f32 {
            let shared = Shared::new(5);
            shared.volume.set(1.0);
            shared.lands[0].set(1.0);
            shared.engine.set(0.5);
            // the loudspeaker of the car plays the tape
            shared.cassette.set(1.0);
            shared.music.set(music);
            shared.effects.set(effects);
            let mut synth = Synth::new(shared.clone(), 44_100.0);
            // what was already sounding takes a moment to leave
            for _ in 0..44_100 * 12 {
                synth.next();
            }
            (0..44_100).map(|_| synth.next().0.powi(2)).sum()
        };
        assert!(power(0.0, 0.0) < 1e-4, "{}", power(0.0, 0.0));
        assert!(power(1.0, 0.0) > 1.0 && power(0.0, 1.0) > 1.0);
    }

    /// each one alone, over a trip where nothing else changes
    #[test]
    fn every_event_can_be_heard() {
        let record = |event: Option<Event>| -> Vec<f32> {
            let shared = Shared::new(5);
            shared.volume.set(1.0);
            shared.lands[0].set(1.0);
            let mut synth = Synth::new(shared.clone(), 44_100.0);
            (0..44_100).for_each(|_| _ = synth.next());
            if let Some(event) = event {
                shared.play(event);
            }
            (0..44_100 * 2)
                .map(|_| synth.next())
                .map(|(l, r)| l + r)
                .collect()
        };
        let quiet = record(None);
        for event in EVENTS {
            let peak = record(Some(event))
                .iter()
                .zip(&quiet)
                .map(|(with, without)| (with - without).abs() / 2.0)
                .fold(0.0, f32::max);
            // tanh keeps the sum under 1, here it only has to exist
            assert!(peak.is_finite() && peak > 0.004, "{event:?} {peak}");
        }
    }

    #[test]
    fn events_survive_the_trip() {
        let shared = Shared::new(1);
        for event in EVENTS {
            shared.play(event);
        }
        for event in EVENTS {
            assert_eq!(shared.next_event(), Some(event));
        }
        // too many are forgotten, never overwritten
        for i in 0..200 {
            shared.play(Event::Post(i));
        }
        assert_eq!(shared.next_event(), Some(Event::Post(0)));
    }

    #[test]
    fn it_sounds_without_breaking() {
        let listen = |(land, strange): (usize, f32)| {
            let shared = Shared::new(land as u32);
            shared.lands[land].set(1.0);
            for dial in [&shared.volume, &shared.inside, &shared.speed, &shared.toll] {
                dial.set(1.0);
            }
            shared.strange.set(strange);
            shared.phone.set(1.0);
            shared.remembered.set(1.0);
            let mut synth = Synth::new(shared.clone(), 48_000.0);
            let (mut peak, mut power) = (0f32, 0f32);
            let samples = 48_000 * 40;
            for i in 0..samples {
                if i % 24_000 == 0 {
                    shared.play(Event::Post(i / 24_000));
                }
                if i % 100_000 == 0 {
                    shared.play(Event::Flare);
                }
                let (left, right) = synth.next();
                assert!(left.is_finite() && right.is_finite());
                peak = peak.max(left.abs()).max(right.abs());
                power += left * left;
            }
            let loudness = (power / samples as f32).sqrt();
            assert!(peak < 0.99, "it distorts: {peak}");
            assert!((0.02..0.4).contains(&loudness), "loudness {loudness}");
        };
        std::thread::scope(|scope| {
            for land in [0.0, 0.2, 0.4, 0.7, 1.0, 0.5, 0.8].into_iter().enumerate() {
                scope.spawn(move || listen(land));
            }
        });
    }

    #[test]
    fn what_nobody_heard_is_forgotten() {
        let shared = Shared::new(4);
        (0..QUEUE * 2).for_each(|_| shared.play(Event::Scare));
        shared.forget();
        assert_eq!(shared.next_event(), None);
        shared.play(Event::Ring);
        assert_eq!(shared.next_event(), Some(Event::Ring));
    }

    #[test]
    fn moving_the_dials_makes_no_clicks() {
        let shared = Shared::new(4);
        for dial in [&shared.volume, &shared.inside] {
            dial.set(1.0);
        }
        let mut synth = Synth::new(shared.clone(), 48_000.0);
        let mut before = 0.0;
        for i in 0..48_000 * 60 {
            // the dials jump all the time, the sound can't
            if i % 5_000 == 0 {
                shared.strange.set((i / 5_000 % 2) as f32);
                shared.speed.set((i / 5_000 % 3) as f32 / 2.0);
                shared.height.set((i / 5_000 % 3) as f32 - 1.0);
                // a guitar starts with a jump, so the fields don't come here
                let now = [0, 2, 3, 4, 5, 6][i / 40_000 % 6];
                for (land, dial) in shared.lands.iter().enumerate() {
                    dial.set((now == land) as i32 as f32);
                }
            }
            let (left, _) = synth.next();
            assert!((left - before).abs() < 0.06, "{before} to {left} at {i}");
            before = left;
        }
    }
}
