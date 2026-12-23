use crate::biome;
use crate::music::hash;
use std::f32::consts::{PI, TAU};

// what is always there behind the notes. The lands share nothing: strings in the woods,
// reeds and insects in the fields, a choir in the marsh, electricity, something that never
// stops falling in the ash, wind over the snow, and flowers that breathe

/// a filter that keeps what is around one tone, and what is under it
#[derive(Clone, Copy, Default)]
pub struct Filter {
    pub low: f32,
    pub band: f32,
}

impl Filter {
    /// ring goes from 2, nothing, to almost 0, a bell
    pub fn next(&mut self, input: f32, hz: f32, ring: f32, rate: f32) -> f32 {
        let f = 2.0 * (PI * (hz / rate).min(0.16)).sin();
        self.low += f * self.band;
        self.band += f * (input - self.low - ring * self.band);
        self.band
    }
}

pub fn sine(phase: &mut f32, hz: f32, rate: f32) -> f32 {
    *phase = (*phase + hz / rate).fract();
    (*phase * TAU).sin()
}

/// a bow or a throat: it has every harmonic, with the corner a bit rounded
fn saw(phase: &mut f32, hz: f32, rate: f32) -> f32 {
    let step = hz / rate;
    *phase = (*phase + step).fract();
    let corner = if *phase < step {
        let t = *phase / step;
        t + t - t * t - 1.0
    } else if *phase > 1.0 - step {
        let t = (*phase - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    };
    *phase * 2.0 - 1.0 - corner
}

fn semitones(amount: f32) -> f32 {
    2f32.powf(amount / 12.0)
}

/// something that happens from time to time and lasts a moment
#[derive(Clone, Copy, Default)]
struct Moment {
    wait: f32,
    age: f32,
    /// a number that is different each time, from 0 to 1
    pick: f32,
}

impl Moment {
    /// how long ago it started, in seconds
    fn next(&mut self, second: f32, random: f32, (least, most): (f32, f32)) -> f32 {
        self.wait -= second;
        self.age += second;
        if self.wait <= 0.0 {
            self.pick = random;
            self.wait = least + (most - least) * random;
            self.age = 0.0;
        }
        self.age
    }
}

#[derive(Default)]
pub struct Ambience {
    seed: u32,
    root: f32,
    time: f32,
    /// how much it is about to happen, from 0 to 1. Then nothing happens
    tension: f32,
    cycle: f32,
    turns: u32,
    /// notes of the strings, the reeds and the choir
    chord: [f32; 4],
    /// where the tones of the ash are in their fall
    fall: f32,
    phases: [f32; 30],
    /// the same, for the snow and the flowers
    air: [f32; 6],
    filters: [Filter; 17],
    moments: [Moment; 6],
}

/// what sounds in one moment
#[derive(Default)]
pub struct Bed {
    pub music: [f32; 2],
    /// what doesn't come from the music, it is really there
    pub world: f32,
}

impl Ambience {
    /// the slow part, it is not needed on every sample
    pub fn tune(&mut self, seed: u32, root: f32) {
        (self.seed, self.root) = (seed, root);
        let random = |k: u32| hash(seed, 500_000 + self.turns * 8 + k);
        // the chords are always a bit wrong, two of the notes don't want to be together
        let chords = [
            [0.0, 7.0, 12.0, 13.0],
            [0.0, 3.0, 11.0, 14.0],
            [-4.0, 3.0, 8.0, 14.0],
            [1.0, 7.0, 13.0, 12.0],
            [-2.0, 6.0, 10.0, 15.0],
        ];
        let wanted = chords[(random(0) * 4.99) as usize];
        for (now, wanted) in self.chord.iter_mut().zip(wanted) {
            // from one chord to the next without lifting the bow
            *now += (wanted - *now) * 0.004;
        }
    }

    fn breathe(&mut self, second: f32, strange: f32) {
        let length = 34.0 + 30.0 * hash(self.seed, 510_000 + self.turns);
        self.cycle += second / length;
        if self.cycle >= 1.0 {
            self.cycle = 0.0;
            self.turns += 1;
        }
        // it grows slowly, holds, and leaves at once
        let up = (self.cycle / 0.88).min(1.0).powf(1.6);
        let wanted = if self.cycle > 0.94 { 0.0 } else { up };
        let speed = if wanted < self.tension { 3.0 } else { 1.0 };
        self.tension += (wanted.max(strange * 0.25) - self.tension) * second * speed;
    }

    /// noise and random go from -1 to 1 and from 0 to 1
    pub fn next(
        &mut self,
        lands: [f32; biome::COUNT],
        strange: f32,
        time: f32,
        (noise, random): (f32, f32),
        rate: f32,
    ) -> Bed {
        // counting it here would stop after some minutes, a second is too big for a sample
        self.time = time;
        self.breathe(1.0 / rate, strange);
        let mut bed = Bed::default();
        let beds = [
            Ambience::woods,
            Ambience::fields,
            Ambience::marsh,
            Ambience::wires,
            Ambience::ash,
            Ambience::frost,
            Ambience::bloom,
        ];
        for (play, amount) in beds.into_iter().zip(lands) {
            if amount > 0.002 {
                let one = play(self, noise, random, rate);
                bed.music[0] += one.music[0] * amount;
                bed.music[1] += one.music[1] * amount;
                bed.world += one.world * amount;
            }
        }
        bed
    }

    /// a few old strings that breathe, and wood that complains
    fn woods(&mut self, noise: f32, random: f32, rate: f32) -> Bed {
        let mut music = [0.0; 2];
        for i in 0..4 {
            // each bow goes and comes at its own time
            let bow = (self.time * (0.31 + i as f32 * 0.07) + i as f32 * 1.9).sin();
            let shake = (self.time * (4.7 + i as f32 * 0.3) * TAU).sin() * 0.003;
            let hz = self.root * 2.0 * semitones(self.chord[i]) * (1.0 + shake);
            let string = saw(&mut self.phases[i], hz, rate) + noise * 0.12;
            let level = (0.55 + 0.45 * bow) * (0.35 + 0.65 * self.tension);
            let pan = 0.2 + i as f32 * 0.2;
            music[0] += string * level * (1.0 - pan);
            music[1] += string * level * pan;
        }
        // the closer it is, the sharper the bows
        let open = 170.0 + 900.0 * self.tension * self.tension;
        for (side, sound) in music.iter_mut().enumerate() {
            self.filters[side].next(*sound, open, 0.9, rate);
            *sound = self.filters[side].low * 0.075;
        }
        // violins that tremble, so high that they are almost not there
        let near = self.tension.powi(4);
        let tremble = 0.5 + 0.5 * (self.time * 11.0 * TAU).sin();
        let high = saw(&mut self.phases[4], self.root * 16.0, rate)
            + saw(&mut self.phases[5], self.root * 16.0 * semitones(1.0), rate);
        let high = self.filters[2].next(high, 1500.0, 0.8, rate) * tremble * near * 0.012;

        // a branch that bends: it sticks and slips, faster each time
        let age = self.moments[0].next(1.0 / rate, random, (9.0, 26.0));
        let pick = self.moments[0].pick;
        let mut creak = 0.0;
        if age < 0.9 {
            let slip = 22.0 + 60.0 * age * (0.4 + pick);
            let before = self.phases[6];
            sine(&mut self.phases[6], slip, rate);
            creak = if self.phases[6] < before { 1.0 } else { 0.0 };
            creak *= (age / 0.9 * PI).sin();
        }
        let wood = self.filters[3].next(creak, 420.0 + 380.0 * pick, 0.09, rate);
        Bed {
            music: [music[0] + high, music[1] + high],
            world: wood * 0.35,
        }
    }

    /// an organ of reeds that lacks air. The insects sing until something comes
    fn fields(&mut self, noise: f32, random: f32, rate: f32) -> Bed {
        let bellows = 0.55 + 0.45 * (self.time * 0.13 * TAU).sin();
        let mut reeds = 0.0;
        for i in 0..3 {
            // with little air the note falls
            let tired = 1.0 - 0.012 * (1.0 - bellows) * (1.0 + i as f32);
            let hz = self.root * 2.0 * semitones(self.chord[i]) * tired;
            let tone = sine(&mut self.phases[7 + i], hz, rate);
            reeds += (tone * 5.0 + 1.6).tanh() - 0.75;
        }
        self.filters[4].next(reeds + noise * 0.25, 620.0, 0.7, rate);
        let organ = self.filters[4].low * (0.25 + 0.75 * bellows) * (0.4 + 0.6 * self.tension);

        let mut insects = 0.0;
        // all of them stop at the same time
        let quiet = ((0.72 - self.tension) * 9.0).clamp(0.0, 1.0);
        for (i, (hz, every)) in [(4180.0, 0.83), (3790.0, 1.12), (4630.0, 0.67)]
            .into_iter()
            .enumerate()
        {
            let at = (self.time / every + i as f32 * 0.37).fract() * every;
            let wings = (at * 31.0 * PI).sin().powi(2) * ((0.13 - at) * 60.0).clamp(0.0, 1.0);
            insects += sine(&mut self.phases[10 + i], hz, rate) * wings / (1.0 + i as f32);
        }

        // a windmill far away that nobody puts oil in
        let turn = (self.time / 3.7).fract() * 3.7;
        let squeak = if turn < 0.55 {
            let hz = 760.0 + 330.0 * (turn / 0.55 * PI).sin() + 40.0 * random;
            sine(&mut self.phases[13], hz, rate) * (turn / 0.55 * PI).sin().powi(2)
        } else {
            0.0
        };
        let organ = organ * 0.028;
        Bed {
            music: [organ, organ * 0.85],
            world: insects * quiet * 0.011 + squeak * (0.002 + 0.006 * self.tension),
        }
    }

    /// people under the water who only know one letter
    fn marsh(&mut self, noise: f32, random: f32, rate: f32) -> Bed {
        let mut voices = [0.0; 2];
        for i in 0..4 {
            let shake = (self.time * (5.1 + i as f32 * 0.43) * TAU).sin() * 0.009;
            let slow = (self.time * (0.17 + i as f32 * 0.05) + i as f32 * 2.3).sin();
            let hz = self.root * 4.0 * semitones(self.chord[i]) * (1.0 + shake + slow * 0.004);
            let voice = saw(&mut self.phases[14 + i], hz, rate) + noise * 0.2;
            voices[i % 2] += voice * (0.6 + 0.4 * slow);
        }
        // the mouth opens little by little
        let open = self.tension;
        let mut music = [0.0; 2];
        for (side, sound) in music.iter_mut().enumerate() {
            let lips =
                self.filters[5 + side * 2].next(voices[side], 310.0 + 420.0 * open, 0.16, rate);
            let throat =
                self.filters[6 + side * 2].next(voices[side], 780.0 + 380.0 * open, 0.14, rate);
            *sound = (lips + throat * (0.15 + 0.5 * open)) * (0.25 + 0.75 * open) * 0.011;
        }
        // the water goes up and down, heavy
        let tide = 0.5 + 0.5 * (self.time * 0.09 * TAU).sin();
        let deep = sine(&mut self.phases[18], self.root, rate);
        let deep = (deep * 2.0).tanh() * tide * 0.05;

        // bubbles, each one says a small word
        let age = self.moments[1].next(1.0 / rate, random, (0.12, 2.6));
        let pick = self.moments[1].pick;
        let bubble = if age < 0.12 {
            let hz = 170.0 + 330.0 * pick + age * 2600.0;
            sine(&mut self.phases[19], hz, rate) * (age / 0.12 * PI).sin().powi(2)
        } else {
            0.0
        };
        Bed {
            music: music.map(|sound| sound + deep),
            world: bubble * (0.012 + 0.03 * pick * pick),
        }
    }

    /// the current looks for somewhere to go
    fn wires(&mut self, noise: f32, random: f32, rate: f32) -> Bed {
        let load = 0.5 + 0.5 * (self.time * 0.23 * TAU).sin() * (self.time * 0.071 * TAU).sin();
        let mains = sine(&mut self.phases[20], 50.0, rate);
        let buzz = (mains * (2.0 + 5.0 * load) + 0.5).tanh() - 0.42;
        let edge = self.filters[9].next(buzz, 300.0 + 900.0 * self.tension, 0.35, rate);
        // two machines that go up together and never arrive
        let up = semitones(self.tension * 5.0);
        let one = saw(&mut self.phases[21], self.root * 1.5 * up, rate);
        let two = saw(&mut self.phases[22], self.root * 1.5 * up * 1.012, rate);
        self.filters[10].next(one + two, 130.0 + 700.0 * self.tension, 0.5, rate);
        let machine = self.filters[10].low * (0.2 + 0.8 * self.tension) * 0.05;

        // a spark, more of them each time
        let age = self.moments[2].next(1.0 / rate, random, (0.3, 7.0 - 5.0 * self.tension));
        let alive = 0.05 + 0.22 * self.moments[2].pick;
        let spark = if age < alive {
            let rough = (age * 100.0 * PI).sin().powi(8);
            noise * rough * (age * 300.0).min(1.0) * (1.0 - age / alive)
        } else {
            0.0
        };
        // without the sharpest part it would be a click
        let spark = self.filters[12].next(spark, 2300.0, 1.0, rate);
        Bed {
            music: [machine; 2],
            world: buzz * 0.012 + edge * 0.02 + spark * 0.06,
        }
    }

    /// it falls and falls, and it is always in the same place
    fn ash(&mut self, noise: f32, _random: f32, rate: f32) -> Bed {
        let mut music = [0.0; 2];
        let fall = (self.time / 34.0).fract();
        if fall < self.fall {
            // the tone that was second is now the first
            self.phases[24..].rotate_right(1);
        }
        self.fall = fall;
        for i in 0..6 {
            // each tone enters above and leaves below, where nobody hears it
            let height = (i as f32 + 1.0 - fall) / 6.0;
            let level = (height * PI).sin().max(0.0).powi(2);
            let hz = self.root * 0.75 * 2f32.powf(height * 6.0);
            let phase = &mut self.phases[24 + i];
            let tone = sine(phase, hz, rate);
            music[i % 2] += tone * level;
            music[(i + 1) % 2] += tone * level * 0.45;
        }
        let rumble = self.filters[11].next(noise, 46.0, 0.5, rate);
        let shudder = 0.6 + 0.4 * (self.time * 6.3 * TAU).sin() * self.tension;
        Bed {
            music: music.map(|sound| sound * (0.018 + 0.03 * self.tension) * shudder),
            world: rumble * (0.12 + 0.22 * self.tension),
        }
    }

    /// the wind finds a gap in the door, and under the snow something cracks
    fn frost(&mut self, noise: f32, random: f32, rate: f32) -> Bed {
        let gust = 0.5 + 0.5 * (self.time * 0.37).sin() * (self.time * 0.13 + 1.0).sin();
        let force = gust * (0.4 + 0.6 * self.tension);
        let low = self.filters[13].next(noise, 210.0 + 260.0 * force, 0.35, rate);
        // it almost says a note
        let whistle = self.filters[14].next(noise, 640.0 + 420.0 * force, 0.03, rate);
        let mut glass = 0.0;
        for i in 0..2 {
            let shake = 1.0 + (self.time * (3.1 + i as f32)).sin() * 0.002;
            let hz = self.root * 8.0 * semitones(self.chord[i + 1]) * shake;
            glass += sine(&mut self.air[i], hz, rate);
        }
        let glass = glass * (0.004 + 0.012 * self.tension.powi(2));

        let age = self.moments[3].next(1.0 / rate, random, (6.0, 19.0));
        let pick = self.moments[3].pick;
        let crack = if age < 0.5 {
            // the sound goes away under the ice, the low part arrives later
            let hz = 90.0 + 700.0 * (-age * (14.0 + 12.0 * pick)).exp();
            sine(&mut self.air[2], hz, rate) * (1.0 - age / 0.5).powi(3) * (age * 400.0).min(1.0)
        } else {
            0.0
        };
        Bed {
            music: [glass, glass * 0.8],
            world: low * 0.05 * (0.3 + force) + whistle * 0.012 * force + crack * 0.05,
        }
    }

    /// all of the flowers breathe at the same time
    fn bloom(&mut self, noise: f32, _random: f32, rate: f32) -> Bed {
        let breath = (self.time * (0.19 + 0.06 * self.tension) * TAU).sin();
        // the air goes in sharper than it goes out
        let (tone, force) = if breath > 0.0 {
            (900.0, breath * 0.6)
        } else {
            (420.0, -breath)
        };
        let air = self.filters[15].next(noise, tone, 0.5, rate) * force * force;
        // two notes so close that they beat like a heart
        let mut hum = 0.0;
        for (i, off) in [0.0, 0.18].into_iter().enumerate() {
            let hz = self.root * 2.0 * semitones(self.chord[i * 2] + off);
            hum += sine(&mut self.air[3 + i], hz, rate);
        }
        let hum = (hum * 1.4).tanh() * (0.4 + 0.6 * self.tension) * 0.035;
        // a bee that has been inside one of them for too long
        let wing = 187.0 + 30.0 * (self.time * 0.9).sin() + 14.0 * (self.time * 5.3).sin();
        let near = (0.5 + 0.5 * (self.time * 0.31).sin()).powi(3);
        let bee = saw(&mut self.air[5], wing, rate);
        let bee = self.filters[16].next(bee, 700.0, 0.8, rate) * near;
        Bed {
            music: [hum, hum],
            world: air * 0.05 + bee * 0.012,
        }
    }
}
