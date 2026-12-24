use super::*;
use crate::parts::Part;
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

    /// everything there is to find, and a hint for what is missing
    pub(super) fn draw_pocket(&self, pixels: &mut [u32]) {
        if !self.pocket {
            return;
        }
        let mut lines = vec![("WHAT YOU HAVE".to_string(), TITLE)];
        for part in Part::ALL {
            let branch = if part.needs().is_some() { "  - " } else { "" };
            let line = if self.has(part) {
                (format!("{branch}{}", said(part.name())), TEXT)
            } else if part.needs().is_none_or(|tool| self.has(tool)) {
                (format!("{branch}{}", said(part.hint())), SOFT)
            } else {
                (format!("{branch}? ? ?"), SOFT)
            };
            lines.push(line);
        }
        lines.push((String::new(), SOFT));
        lines.push(("WHAT YOU REMEMBER".to_string(), TITLE));
        for (memory, name, hint) in HINTS {
            lines.push(if self.story.found.contains(&memory) {
                (name.to_string(), TEXT)
            } else {
                (hint.to_string(), SOFT)
            });
        }
        self.write_list(pixels, 0, &lines);
        if self.story.answers.is_empty() {
            return;
        }
        // only the truth is written down
        let asked = Question::ALL
            .into_iter()
            .filter(|&one| self.story.has_answered(one));
        let said = asked.map(|one| match self.story.was_honest(one) {
            true => (one.answers()[1].to_string(), TEXT),
            false => ("? ? ?".to_string(), SOFT),
        });
        let title = ("WHAT YOU HAVE SAID".to_string(), TITLE);
        let said: Vec<_> = std::iter::once(title).chain(said).collect();
        self.write_list(pixels, 204, &said);
    }

    /// only what is behind the words gets dark
    fn write_list(&self, pixels: &mut [u32], left: usize, lines: &[(String, u32)]) {
        let long = |line: &(String, u32)| said(&line.0).chars().count();
        let longest = lines.iter().map(long).max().unwrap_or(0);
        let wide = left..left + 16 + longest * LETTER;
        darken(pixels, self.width, wide, LINE * (lines.len() + 1));
        for (i, (line, color)) in lines.iter().enumerate() {
            write(pixels, self.width, (left + 8, 6 + i * LINE), line, *color);
        }
    }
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
