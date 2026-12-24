use super::*;

// the radio tells your accident before it happens, and corrects itself with what you remember

/// where the first ones are heard, in meters. It is a long way until there is something to see
const FIRST: [(f32, &[&str]); 3] = [
    (
        6.0,
        &[
            "the radio turns on. nobody has touched it.",
            "'it is 4:02. a grey car has left the road at 4:12.'",
        ],
    ),
    (
        150.0,
        &[
            "'the driver was alone', says the radio.",
            "'that is what the driver says.'",
        ],
    ),
    (
        330.0,
        &[
            "'if you are in a grey car, don't close your eyes.'",
            "'there are ten minutes left.'",
        ],
    ),
];
/// with all the memories it stops being the news
const CALL: [&str; 2] = [
    "'it is 4:11. we know who is driving.'",
    "'at the last tree. touch their shoulder.'",
];

/// what they say at the start, after each ending
fn about(last: Ending) -> &'static [&'static str] {
    match last {
        Ending::Awake => &[
            "'it is 4:02. nobody has left the road tonight.'",
            "'nobody yet.'",
        ],
        Ending::Keeper => &[
            "'it is 4:02. a red car has left the road at 4:12.'",
            "'somebody was standing in the way.'",
        ],
        Ending::Chair => &[
            "'it is 4:02. a black car has passed the toll.'",
            "'the driver was wearing the coat of another one.'",
        ],
        Ending::Field => &[
            "'it is 4:02. they have found a car with the doors open.'",
            "'there was straw on the pedals.'",
        ],
        Ending::Back => &[
            "'it is 4:02. somebody has woken up on a bench.'",
            "'they are asking who was driving, then.'",
        ],
        Ending::Bed => &[
            "'it is 4:02. there is a bed in the road.'",
            "'drive slowly. it is not empty.'",
        ],
        Ending::Crash => &[
            "'it is 4:02. two cars have hit the same tree.'",
            "'it was the same car both times.'",
        ],
        Ending::Stolen => &[
            "'it is 4:02. a car has been stolen.'",
            "'you know where it is. you are driving it.'",
        ],
        Ending::Snow => &[
            "'it is 4:02. there is snow on the road.'",
            "'somebody has given a scarf to every one of them.'",
        ],
        Ending::Garden => &[
            "'it is 4:02. they have found a car under the flowers.'",
            "'the engine was still warm.'",
        ],
        Ending::Seat => &[
            "'it is 4:02. they are looking for a small shoe.'",
            "'if you find it, tell the truth this time.'",
        ],
        Ending::Water => &[
            "'it is 4:02. a car has stopped at a pier.'",
            "'the driver was dry. the seat was not.'",
        ],
    }
}

/// what each memory changes
fn correction(memory: Memory) -> &'static [&'static str] {
    match memory {
        Memory::Tape => &[
            "'a correction', says the radio. 'the driver was tired.'",
            "'somebody knew it. they had recorded a tape.'",
        ],
        Memory::Voice => &[
            "'a correction. somebody was on the phone with the car.'",
            "'they have heard everything.'",
        ],
        Memory::Photo => &[
            "'a correction. there were two people in the car.'",
            "'we have only found one.'",
        ],
        Memory::Receipt => &[
            "'a correction. the driver had stopped at 4:02.'",
            "'ten minutes. they could have slept there.'",
        ],
        Memory::Name => &[
            "'we have the name of the driver.'",
            "it is yours. the radio says it like someone who knows you.",
        ],
        Memory::Drawing => &[
            "'a correction. they were almost home.'",
            "'from the tree you can see a yellow window.'",
        ],
    }
}

impl Game {
    /// they wait for a silence, everything else is more urgent
    pub(super) fn hear_news(&mut self) {
        let quiet = !self.story.is_talking() && !self.story.is_asking();
        if !self.player.is_driving() || !quiet || self.car.speed < 2.0 {
            return;
        }
        let known = self.story.found.len();
        let news = if self.corrected < known {
            self.corrected = known;
            self.story.found.last().copied().map(correction)
        } else if let Some(last) = self.dreams.last().filter(|_| self.news == 0) {
            self.news = 1;
            Some(about(*last))
        } else if !self.called && known == MEMORIES {
            self.called = true;
            Some(&CALL[..])
        } else {
            let next = FIRST.get(self.news).filter(|_| self.dreams.is_empty());
            next.filter(|news| self.car.position > news.0).map(|news| {
                self.news += 1;
                news.1
            })
        };
        if let Some(lines) = news {
            self.sound.play(Event::Click);
            self.story.say(lines);
        }
    }

    /// a way of ending that has not been dreamed yet and is possible in the next dream
    pub(super) fn whisper(&self) -> &'static str {
        let last = self.dreams.last();
        // the next one is only the next one once, and then there is a red car
        if last == Some(&Ending::Keeper) && !self.dreams.contains(&Ending::Crash) {
            return hint(Ending::Crash);
        }
        // waking up makes you forget, and everything can be done again
        let awake = last == Some(&Ending::Awake);
        let named = !awake && self.story.found.contains(&Memory::Name);
        let honest = |&(question, honest): &(Question, bool)| honest && question != Question::Call;
        // who has heard the truth doesn't ask again
        let trusted = !awake && self.story.answers.iter().any(honest);
        let possible = |ending: &Ending| match ending {
            _ if self.dreams.contains(ending) => false,
            Ending::Crash => false,
            Ending::Keeper => awake || !self.story.remembers_everything(),
            Ending::Chair => !named,
            Ending::Seat => !trusted,
            _ => true,
        };
        // from the ones that are at hand to the one that needs everything
        let order = [
            Ending::Bed,
            Ending::Field,
            Ending::Keeper,
            Ending::Snow,
            Ending::Stolen,
            Ending::Garden,
            Ending::Chair,
            Ending::Seat,
            Ending::Back,
            Ending::Water,
            Ending::Awake,
        ];
        match order.into_iter().find(possible) {
            Some(ending) => hint(ending),
            None => "you have dreamed everything. the road has not.",
        }
    }

    /// how many different ways of ending you have seen
    pub(super) fn dreamed(&self) -> usize {
        let seen = |one: &&Ending| self.dreams.contains(one);
        Ending::ALL.iter().filter(seen).count()
    }
}

/// enough to look for it, not enough to know it
pub(super) fn hint(ending: Ending) -> &'static str {
    match ending {
        Ending::Awake => "six things to remember. then, the driver.",
        Ending::Keeper => "at the last tree there is a driver. go and look.",
        Ending::Chair => "the man of the toll never loses. what if you do?",
        Ending::Field => "the road can't follow you into the grass.",
        Ending::Back => "the road also goes the other way.",
        Ending::Bed => "there is a bed in the road. it is made.",
        Ending::Crash => "the next car is red. don't stop to remember.",
        Ending::Stolen => "a car that is left alone doesn't stay alone.",
        Ending::Snow => "the snow only asks you to stand still.",
        Ending::Garden => "it smells sweet at the end. close your eyes.",
        Ending::Seat => "someone small asks you things. lie to them.",
        Ending::Water => "at the end of a pier, someone waves. wave back.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::squares;

    #[test]
    fn everything_the_radio_says_fits() {
        let memories = [
            Memory::Tape,
            Memory::Voice,
            Memory::Photo,
            Memory::Receipt,
            Memory::Name,
            Memory::Drawing,
        ];
        let first = FIRST.iter().flat_map(|news| news.1);
        let lines = first
            .chain(&CALL)
            .chain(memories.into_iter().flat_map(correction))
            .chain(Ending::ALL.into_iter().flat_map(about))
            .copied()
            .chain(Ending::ALL.into_iter().map(hint));
        for line in lines {
            assert!(line.len() * LETTER < crate::WIDTH, "too long: {line}");
            for letter in line.chars().filter(|&letter| letter != ' ') {
                assert_ne!(squares(letter).count(), 0, "no glyph for {letter}");
            }
        }
    }
}
