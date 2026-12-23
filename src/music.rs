use crate::biome::Biome;

// the composer: nothing is recorded, every note comes from the seed, the land and the time.
// it lives in the audio thread, so it only does sums with numbers

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    /// an old piano behind a wall
    Piano,
    /// a guitar without someone to tune it
    Guitar,
    /// water that falls with a note
    Drop,
    /// something hits the pole
    Metal,
    Bass,
    /// the edge of a glass
    Glass,
    /// a drum played with a brush, it has no note
    Brush,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub on: Instrument,
    /// from the root of the land
    pub semitones: f32,
    pub level: f32,
    pub seconds: f32,
    /// 0 is left, 1 is right
    pub pan: f32,
}

/// how a land counts time
pub struct Rhythm {
    /// seconds of the smallest step
    pub step: f32,
    /// steps between two beats of the heart
    pub beat: u32,
    /// steps of a bar
    bar: u32,
}

pub fn rhythm(land: Biome) -> Rhythm {
    let (step, beat, bar) = match land {
        Biome::Woods => (0.46, 6, 12),
        Biome::Fields => (0.30, 6, 12),
        Biome::Marsh => (0.62, 4, 8),
        Biome::Wires => (0.19, 4, 16),
        Biome::Ash => (0.95, 2, 8),
        Biome::Frost => (0.52, 8, 16),
        Biome::Bloom => (0.27, 6, 6),
    };
    Rhythm { step, beat, bar }
}

/// the audio thread can't use random.rs, its seed belongs to the thread of the game
pub fn hash(seed: u32, index: u32) -> f32 {
    let mut x = seed ^ index.wrapping_mul(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}

/// semitones between the root of the trip and the one of the land
pub fn shift(land: Biome) -> f32 {
    match land {
        Biome::Woods => 0.0,
        Biome::Fields => 3.0,
        Biome::Marsh => -2.0,
        Biome::Wires => 1.0,
        Biome::Ash => -4.0,
        Biome::Frost => 2.0,
        Biome::Bloom => -1.0,
    }
}

/// semitones of a step of the scale of a land, 7 steps are an octave
pub fn pitch(land: Biome, step: i32) -> f32 {
    let scale: [f32; 7] = match land {
        Biome::Woods => [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0],
        Biome::Fields => [0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 10.0],
        Biome::Marsh => [0.0, 1.0, 4.0, 5.0, 7.0, 8.0, 10.0],
        Biome::Wires => [0.0, 1.0, 3.0, 5.0, 6.0, 8.0, 10.0],
        Biome::Ash => [0.0, 1.0, 3.0, 6.0, 7.0, 8.0, 11.0],
        Biome::Frost => [0.0, 2.0, 3.0, 7.0, 8.0, 11.0, 12.0],
        Biome::Bloom => [0.0, 2.0, 4.0, 6.0, 7.0, 9.0, 11.0],
    };
    scale[step.rem_euclid(7) as usize] + 12.0 * step.div_euclid(7) as f32
}

/// the chord of a bar, as a step of the scale. Four chords go around, and after a while others come
pub fn chord(seed: u32, land: Biome, step: u32) -> i32 {
    let bar = step / rhythm(land).bar;
    if bar.is_multiple_of(4) {
        return 0;
    }
    let index = 7_000 + land as u32 * 512 + bar % 4 + bar / 16 * 4;
    [3, 5, 4, 1, 6, 5][(hash(seed, index) * 5.99) as usize]
}

/// a note of the melody of a land. It is a walk that always starts the same way,
/// but each time it is played some of its steps change
fn melody(seed: u32, land: Biome, phrase: u32, note: u32) -> i32 {
    let base = 20_000 + land as u32 * 4096;
    (0..=note)
        .map(|i| {
            let changed = hash(seed, base + phrase * 32 + i) < 0.3;
            let key = if changed { phrase * 32 + i } else { i };
            let way = hash(seed, base + 2048 + key);
            [-2, -1, -1, 0, 1, 1, 2, 3][(way * 7.99) as usize]
        })
        .sum::<i32>()
        .rem_euclid(9)
}

/// a number for each bar
fn random_bar(seed: u32, bar: u32) -> f32 {
    hash(seed, 50_000 + bar)
}

/// what sounds at a step of the time, strange goes from 0 to 1 and puts wrong notes
pub fn notes(seed: u32, land: Biome, step: u32, strange: f32) -> [Option<Note>; 3] {
    let bar = rhythm(land).bar;
    let (at, chord) = (step % bar, chord(seed, land, step));
    let phrase = step / bar / 4;
    let random = |k: u32| hash(seed, 60_000 + step * 8 + k + land as u32 * 0x1_0000);
    // a rhythm that is chosen once for each land and trip
    let rule = |k: u32| hash(seed, 900 + land as u32 * 64 + k);
    let wrong = |k: u32| (random(k) < strange * strange * 0.3) as i32 as f32;
    let note = |on, step: i32, level: f32, seconds, pan| Note {
        on,
        semitones: pitch(land, step),
        level,
        seconds,
        pan,
    };
    let mut out = [None; 3];

    match land {
        // a waltz too slow to dance. Most of it has been forgotten
        Biome::Woods => {
            use Instrument::Piano;
            if at == 0 {
                out[0] = Some(note(Piano, chord, 0.11, 4.5, 0.4));
            }
            // three notes that come back, the last one is lower each time
            let bars = step / bar % 4;
            if bars == 2 && matches!(at, 2 | 4 | 7) {
                let i = [2, 4, 7].iter().position(|&one| one == at).unwrap_or(0) as u32;
                let tired = (i == 2) as i32 * (phrase % 3) as i32;
                let step = melody(seed, land, 0, i) + 21 - tired;
                out[1] = Some(note(Piano, step, 0.05, 3.5, 0.62));
            }
            if bars == 3 && at == 9 && random(0) < 0.5 {
                out[2] = Some(note(Piano, chord + 29, 0.02, 1.2, 0.75));
            }
        }
        // someone tries to remember a song, and stops in the middle
        Biome::Fields => {
            use Instrument::Guitar;
            if at == 0 || (at == 7 && rule(1) < 0.6) {
                let low = if at == 0 { 0 } else { 4 };
                out[0] = Some(note(Guitar, chord + low, 0.17, 3.4, 0.45));
            }
            let turns = [7, 9, 11, 9, 14, 11, 8, 7];
            let known = 3 + (random_bar(seed, step / bar) * 5.0) as u32;
            if (step / bar) % 4 >= 2 && at < known {
                let step = chord + turns[(at + phrase) as usize % 8];
                out[1] = Some(note(Guitar, step, 0.09, 1.7, 0.6));
            }
        }
        // it rains from below
        Biome::Marsh => {
            if random(0) < 0.16 + 0.1 * (phrase % 3) as f32 {
                let step = chord + 21 + [0, 2, 4, 7, 9][(random(1) * 4.99) as usize];
                let level = 0.03 + random(3) * 0.035;
                out[0] = Some(note(Instrument::Drop, step, level, 0.35, random(2)));
            }
            if at == 0 {
                out[2] = Some(note(Instrument::Bass, chord, 0.12, 3.5, 0.5));
            }
        }
        // a machine that someone left on
        Biome::Wires => {
            let low = [0, 0, 7, 0, 1, 0, 0, 4][(at / 2) as usize % 8];
            // the machine rests one phrase of each three
            if at.is_multiple_of(2) && rule(at) < 0.72 && phrase % 3 != 2 {
                out[0] = Some(note(Instrument::Bass, chord + low + 7, 0.11, 0.24, 0.5));
            }
            // so many hits as evenly spread as they can be
            let hits = 5 + (rule(20) * 4.0) as u32 + phrase % 3;
            if (step * hits) % 16 < hits {
                let level = 0.022 + 0.02 * random(1);
                let pan = if step.is_multiple_of(2) { 0.2 } else { 0.8 };
                out[1] = Some(note(Instrument::Metal, 28, level, 0.06, pan));
            }
            if at.is_multiple_of(4) && phrase % 2 == 1 && rule(24 + at) < 0.75 {
                let step = melody(seed, land, phrase, step / 4 % 16) + 14;
                out[2] = Some(note(Instrument::Metal, step, 0.05, 0.9, 0.4));
            }
        }
        // almost nothing, and what there is doesn't fit
        Biome::Ash => {
            if random(0) < 0.3 {
                let step = 21 + (random(1) * 9.0) as i32;
                out[0] = Some(note(Instrument::Glass, step, 0.05, 6.0, random(2)));
                if random(3) < 0.6 {
                    let mut near = note(Instrument::Glass, step, 0.04, 6.0, 1.0 - random(2));
                    near.semitones += 1.0;
                    out[1] = Some(near);
                }
            }
            if at == 0 {
                out[2] = Some(note(Instrument::Piano, chord, 0.13, 7.0, 0.5));
            }
        }
        // a music box that is running out of string, each bar has fewer notes
        Biome::Frost => {
            let bars = step / bar % 4;
            let left = 8 - bars * 2;
            if at.is_multiple_of(2) && at / 2 < left && rule(at) < 0.8 {
                let step = melody(seed, land, phrase % 2, at / 2) + 21;
                let pan = 0.35 + 0.3 * random(2);
                out[0] = Some(note(Instrument::Glass, step, 0.045, 2.2, pan));
            }
            if at == 0 && bars.is_multiple_of(2) {
                out[2] = Some(note(Instrument::Piano, chord, 0.1, 6.0, 0.5));
            }
        }
        // the waltz of a fair, too happy for this place
        Biome::Bloom => {
            use Instrument::Piano;
            if at == 0 {
                out[0] = Some(note(Instrument::Bass, chord + 7, 0.1, 0.5, 0.5));
            } else if at.is_multiple_of(2) {
                let step = chord + if at == 2 { 16 } else { 18 };
                out[0] = Some(note(Piano, step, 0.035, 0.6, 0.35));
            }
            // the melody gets lost one phrase of each three
            if at.is_multiple_of(2) && phrase % 3 != 2 && rule(8 + step % 24) < 0.6 {
                let step = melody(seed, land, phrase, step / 2 % 12) + 21;
                out[1] = Some(note(Instrument::Drop, step, 0.045, 0.5, 0.65));
            }
        }
    }
    for (i, note) in out.iter_mut().enumerate() {
        if let Some(note) = note {
            note.semitones += wrong(5 + i as u32);
        }
    }
    out
}

/// the tape has the same song on both sides, the second one is how you remember it
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    A,
    B,
}

/// seconds of a step of the tape
pub fn tape_step(side: Side) -> f32 {
    match side {
        Side::A => 0.215,
        Side::B => 0.4,
    }
}

/// what is recorded on the tape: a slow song for driving at night, it also comes from the seed.
/// here the semitones are from the root of the song
pub fn tape(seed: u32, side: Side, step: u32) -> [Option<Note>; 6] {
    let (at, bar) = (step % 16, step / 16);
    let rule = |k: u32| hash(seed, 300_000 + k);
    let random = |k: u32| hash(seed, 310_000 + step * 8 + k);
    // the root of each chord, and if it is sad
    let songs: [[(f32, bool); 4]; 3] = [
        [(0.0, false), (-3.0, true), (2.0, true), (-5.0, false)],
        [(0.0, false), (4.0, true), (5.0, false), (5.0, true)],
        [(5.0, false), (4.0, true), (2.0, true), (0.0, false)],
    ];
    let song = songs[(rule(0) * 2.99) as usize];
    // on the other side the chords go backwards
    let turn = if side == Side::B {
        3 - bar % 4
    } else {
        bar % 4
    };
    let (root, sad) = song[turn as usize];
    let sad = sad || side == Side::B;
    let third = if sad { 3.0 } else { 4.0 };
    let seventh = if sad { 10.0 } else { 11.0 };
    let on = if side == Side::A {
        Instrument::Piano
    } else {
        Instrument::Glass
    };
    let note = |on, semitones, level, seconds, pan| {
        Some(Note {
            on,
            semitones,
            level,
            seconds,
            pan,
        })
    };

    let mut out = [None; 6];
    // the piano puts the chord a bit before you expect it
    if at == 0 || at == 10 || (at == 7 && rule(1) < 0.5) {
        let level = if at == 0 { 0.05 } else { 0.034 };
        out[0] = note(on, root + 12.0, level, 2.4, 0.4);
        out[1] = note(on, root + 12.0 + third, level, 2.4, 0.5);
        out[2] = note(on, root + 12.0 + seventh, level, 2.4, 0.6);
    }
    if at == 0 || at == 11 || (at == 6 && rule(2) < 0.6) {
        let fifth = if at == 11 { 7.0 } else { 0.0 };
        out[3] = note(Instrument::Bass, root - 12.0 + fifth, 0.07, 0.9, 0.5);
    }
    // two phrases the same, one different, and the first again
    let phrase = [0, 0, 1, 0][(bar / 4 % 4) as usize];
    let key = phrase * 64 + bar % 4 * 16 + at;
    if at.is_multiple_of(2) && rule(16 + key) < 0.42 && bar >= 4 {
        let walk = (hash(seed, 320_000 + key / 2) * 6.99) as usize;
        let step = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0][walk];
        out[4] = note(on, step + 24.0, 0.05, 1.5, 0.55);
    }
    if side == Side::A && at.is_multiple_of(2) && bar >= 2 {
        let level = if at % 8 == 4 {
            0.05
        } else {
            0.012 + random(0) * 0.008
        };
        out[5] = note(Instrument::Brush, 0.0, level, 0.05, 0.5);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::ALL;
    use std::collections::HashSet;

    fn song(seed: u32, land: Biome, from: u32, strange: f32) -> Vec<Option<Note>> {
        (from..from + 192)
            .flat_map(|step| notes(seed, land, step, strange))
            .collect()
    }

    #[test]
    fn each_trip_and_each_land_has_its_own_song() {
        for land in ALL {
            assert_eq!(song(1, land, 0, 0.5), song(1, land, 0, 0.5));
            assert_ne!(song(1, land, 0, 0.5), song(2, land, 0, 0.5));
            // it doesn't come back to the start
            assert_ne!(song(1, land, 0, 0.0), song(1, land, 192, 0.0));
            assert!(
                song(1, land, 0, 0.0).iter().flatten().count() > 20,
                "{land:?}"
            );
        }
        let used = |land| -> HashSet<String> {
            let song = song(1, land, 0, 0.0);
            song.iter()
                .flatten()
                .map(|n| format!("{:?}", n.on))
                .collect()
        };
        assert!(used(Biome::Woods).is_disjoint(&used(Biome::Fields)));
        assert!(used(Biome::Fields).is_disjoint(&used(Biome::Marsh)));
    }

    #[test]
    fn the_tape_is_a_song_that_repeats() {
        for side in [Side::A, Side::B] {
            let song = |seed: u32, bars: std::ops::Range<u32>| -> Vec<_> {
                (bars.start * 16..bars.end * 16)
                    .flat_map(|step| tape(seed, side, step))
                    .flatten()
                    .filter(|note| note.on != Instrument::Brush)
                    .collect()
            };
            assert_eq!(song(3, 4..8), song(3, 20..24));
            assert_ne!(song(3, 4..8), song(3, 8..12));
            assert_ne!(song(3, 4..20), song(4, 4..20));
        }
    }

    #[test]
    fn no_note_is_out_of_reach() {
        for (land, seed) in ALL.iter().flat_map(|&land| (0..20).map(move |s| (land, s))) {
            for note in song(seed, land, 1000, 1.0).iter().flatten() {
                assert!((0.0..=64.0).contains(&note.semitones), "{note:?}");
                assert!((0.0..=1.0).contains(&note.pan) && note.level < 0.2);
            }
        }
    }
}
