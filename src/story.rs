use crate::places::{MEMORIES, Memory};
use crate::spanish::said;
use std::collections::VecDeque;

/// letters that appear per second
const TYPING: f32 = 36.0;
/// how long a finished line stays, in seconds
const STAY: f32 = 1.3;
/// a complete line can't be skipped before this, in seconds
const READ: f32 = 0.35;
/// more for each letter
const STAY_LETTER: f32 = 0.035;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    /// remember everything and touch the driver
    Awake,
    /// find the driver without knowing who it is
    Keeper,
    /// lose the game of the toll
    Chair,
    /// walk away from the road
    Field,
    /// drive the wrong way
    Back,
    /// sleep in the bed of the road
    Bed,
    /// drive the red car
    Crash,
    /// leave your car alone for too long
    Stolen,
    /// stand still in the snow
    Snow,
    /// fall asleep too many times between the flowers
    Garden,
    /// lie to every question from the back seat
    Seat,
    /// lean over the end of the pier too many times
    Water,
}

impl Ending {
    pub const ALL: [Ending; 12] = [
        Ending::Awake,
        Ending::Keeper,
        Ending::Chair,
        Ending::Field,
        Ending::Back,
        Ending::Bed,
        Ending::Crash,
        Ending::Stolen,
        Ending::Snow,
        Ending::Garden,
        Ending::Seat,
        Ending::Water,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ending::Awake => "AWAKE",
            Ending::Keeper => "THE NEXT ONE",
            Ending::Chair => "THE CHAIR",
            Ending::Field => "THE FIELD",
            Ending::Back => "BACKWARDS",
            Ending::Bed => "THE BED",
            Ending::Crash => "THE RED CAR",
            Ending::Stolen => "LEFT BEHIND",
            Ending::Snow => "THE COLD",
            Ending::Garden => "THE GARDEN",
            Ending::Seat => "THE EMPTY SEAT",
            Ending::Water => "THE WATER",
        }
    }

    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Ending::Awake => &[
                "you call home and say where you are.",
                "someone is coming for you. it is not far.",
                "there was coffee in your lap. it is cold.",
                "you close your eyes. the car is not moving.",
                "the radio says that nobody has left the road tonight.",
                "nobody is standing by the road.",
            ],
            Ending::Keeper => &[
                "the driver has a face you should know.",
                "you wait for it to come to you.",
                "you wait next to the road, so you can see who comes.",
                "there are headlights far away.",
                "when they get close you will not be here.",
            ],
            Ending::Chair => &[
                "it is not a bad chair.",
                "someone will come. they always need to pass.",
                "learn to count the matches.",
            ],
            Ending::Field => &[
                "you can't hear the road anymore.",
                "after a while it can't hear you.",
                "the grass is warm, like something asleep.",
                "you lie down to listen to it breathe.",
            ],
            Ending::Back => &[
                "you shake them by the shoulder.",
                "they open your eyes.",
                "'i was having a dream', you say.",
                "'i was driving.'",
            ],
            Ending::Bed => &[
                "it is your side of the bed.",
                "someone turns off the lamp for you.",
                "you can hear cars, going around you, very slowly.",
                "you dream of a road.",
            ],
            Ending::Crash => &[
                "there was someone in the road.",
                "you had seen that face in the mirror.",
                "you turn the wheel. there is only one tree.",
                "it is 4:12.",
            ],
            Ending::Stolen => &[
                "two red lights, and then only the road.",
                "they didn't look back. you wouldn't either.",
                "there are others here. they have been waiting for years.",
                "one of them makes room for you next to the road.",
                "sooner or later someone will stop to look around.",
            ],
            Ending::Snow => &[
                "it doesn't hurt anymore.",
                "someone puts a scarf around your neck. the hands are small.",
                "they give you two buttons to see, and a carrot.",
                "'now you can wait here', they say.",
            ],
            Ending::Garden => &[
                "the engine stops on its own.",
                "it smells like the garden of your house, in summer.",
                "something holds your hands, very slowly.",
                "in the morning there is one more. it looks at the road.",
            ],
            Ending::Seat => &[
                "a seat belt clicks. not yours.",
                "there is only road in the mirror.",
                "now you drive slowly. there is nobody to wake up.",
                "nobody asks if you are there yet.",
            ],
            Ending::Water => &[
                "the hand is warm. it is the water that is cold.",
                "you change places. it only takes a moment.",
                "from below, the lamp of the pier looks like a moon.",
                "someone gets into your car. they know how to drive it.",
            ],
        }
    }

    /// how the next dream starts
    pub fn echo(self) -> &'static [&'static str] {
        match self {
            Ending::Awake => &[
                "...",
                "you have been awake for two days.",
                "you only closed your eyes for a second.",
            ],
            Ending::Keeper => &[
                "...",
                "there is a red car.",
                "you have seen it before. it was not in one piece.",
            ],
            Ending::Chair => &[
                "...",
                "your hands smell like matches.",
                "you are not wearing your coat.",
            ],
            Ending::Field => &[
                "...",
                "there is straw inside your sleeves.",
                "you don't know this place.",
            ],
            Ending::Back => &[
                "...",
                "someone is sleeping next to you.",
                "don't wake them up this time.",
            ],
            Ending::Bed => &[
                "...",
                "you fell asleep. so you are here.",
                "the engine is still warm.",
            ],
            Ending::Crash => &[
                "...",
                "your neck hurts. there is glass in your hair.",
                "the car doesn't have a scratch.",
            ],
            Ending::Stolen => &[
                "...",
                "there is a car. nobody is looking at it.",
                "the engine is still warm. don't look back.",
            ],
            Ending::Snow => &[
                "...",
                "your hands are numb, and there is water on the floor.",
                "someone is standing outside. it is wearing your scarf.",
            ],
            Ending::Garden => &[
                "...",
                "there is earth under your nails.",
                "it still smells sweet. they have followed you.",
            ],
            Ending::Seat => &[
                "...",
                "you have slept with something in your hand.",
                "it is a very small shoe. you know whose it is.",
            ],
            Ending::Water => &[
                "...",
                "you cough, and it is water.",
                "your clothes are dry. the floor is not.",
            ],
        }
    }
}

/// what taking each thing says
pub fn found_lines(memory: Memory) -> &'static [&'static str] {
    match memory {
        Memory::Tape => &[
            "a tape. the label is in your handwriting.",
            "'for the long drive. so you don't fall asleep.'",
        ],
        Memory::Voice => &[
            "'hello? ...it's you.'",
            "'are you still driving?'",
            "'you said ten more minutes. that was at four.'",
            "'i can hear the road behind you.'",
            "'there is someone breathing next to you.'",
            "'please. pull over.'",
        ],
        Memory::Photo => &[
            "two people next to a car.",
            "one of the faces is scratched out.",
            "you are wearing that shirt.",
        ],
        Memory::Receipt => &[
            "one coffee, 4:02.",
            "you remember it getting cold between your knees.",
        ],
        Memory::Name => &[
            "'you can pass', he says, and he says your name.",
            "you had not told him.",
            "you had not noticed it was missing.",
        ],
        Memory::Drawing => &["a road, a car, a yellow window.", "'we left the light on.'"],
    }
}

/// something that someone asks you, with two answers
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Question {
    /// at the end of the call
    Call,
    // from here on, someone who is on the back seat
    There,
    People,
    Toll,
    Asleep,
}

impl Question {
    pub const ALL: [Question; 5] = [
        Question::Call,
        Question::There,
        Question::People,
        Question::Toll,
        Question::Asleep,
    ];

    pub fn lines(self) -> &'static [&'static str] {
        match self {
            // the call has already said it
            Question::Call => &[],
            Question::There => &["'are we there yet?'"],
            Question::People => &["'why do all of them look at us?'"],
            Question::Toll => &["'he asked me for my name too.'"],
            Question::Asleep => &["'your eyes are closed.'"],
        }
    }

    /// the first one is what you always say, the second one is true
    pub fn answers(self) -> [&'static str; 2] {
        match self {
            Question::Call => ["TEN MORE MINUTES", "I CAN'T FIND THE BRAKE"],
            Question::There => ["ALMOST", "I DON'T KNOW WHERE WE ARE"],
            Question::People => ["THERE IS NOBODY", "THEY STOPPED DRIVING"],
            Question::Toll => ["GO BACK TO SLEEP", "DON'T TELL ANYONE"],
            Question::Asleep => ["I AM ONLY RESTING THEM", "WAKE ME UP"],
        }
    }

    pub fn reply(self, honest: bool) -> &'static [&'static str] {
        match (self, honest) {
            (Question::Call, false) => &["'you said that already. it was four.'"],
            (Question::Call, true) => &[
                "'then listen to me. both hands. look at the line.'",
                "'are you two alright?'",
            ],
            (Question::There, false) => &["'you always say that.'"],
            (Question::There, true) => &["'me neither.'", "'i am going to look for our light.'"],
            (Question::People, false) => &["'then why are you driving so fast?'"],
            (Question::People, true) => {
                &["'and now they can't start again?'", "'don't stop, then.'"]
            }
            (Question::Toll, false) => &["'i am sleeping. you are the one who is talking.'"],
            (Question::Toll, true) => &["'only you.'"],
            (Question::Asleep, false) => &["'that is what you said at 4:12.'"],
            (Question::Asleep, true) => {
                &["'i am trying.'", "'i have been trying the whole night.'"]
            }
        }
    }
}

/// what you know and what is being said
#[derive(Default)]
pub struct Story {
    pub found: Vec<Memory>,
    queue: VecDeque<String>,
    /// seconds the first line has been there
    time: f32,
    /// it waits for you to read it, it is not only a thought
    pub held: bool,
    /// what is in your hand while its own lines are read
    pub showing: Option<Memory>,
    pub ending: Option<Ending>,
    /// someone waits for an answer, and since when
    asking: Option<(Question, f32)>,
    /// what you have answered so far, true if it was honest
    pub answers: Vec<(Question, bool)>,
    /// how many lies in this dream, silence is not one of them
    pub lies: usize,
}

impl Story {
    pub fn say(&mut self, lines: &[&str]) {
        // a new thing interrupts the old one
        self.queue = lines.iter().map(|line| said(line).to_string()).collect();
        self.time = 0.0;
        self.held = false;
        self.showing = None;
    }

    /// the same, but nothing else can be done until it ends
    pub fn tell(&mut self, lines: &[&str]) {
        self.say(lines);
        self.held = true;
    }

    /// show the whole line, or go to the next one if it can be read already
    pub fn hurry(&mut self) {
        let Some(line) = self.queue.front() else {
            return;
        };
        let written = line.chars().count() as f32 / TYPING;
        if self.time < written {
            self.time = written;
        } else if self.time > written + READ {
            self.queue.pop_front();
            self.time = 0.0;
        }
    }

    /// the line is complete and waits
    pub fn is_waiting(&self) -> bool {
        (self.held || self.ending.is_some())
            && self
                .queue
                .front()
                .is_some_and(|line| self.time > line.chars().count() as f32 / TYPING + READ)
    }

    /// be quiet, and start again with the same memories
    pub fn reset(&mut self) {
        *self = Story {
            found: std::mem::take(&mut self.found),
            answers: std::mem::take(&mut self.answers),
            lies: self.lies,
            ..Story::default()
        };
    }

    pub fn take(&mut self, memory: Memory) {
        self.found.push(memory);
        self.tell(found_lines(memory));
        self.showing = Some(memory);
        if memory == Memory::Voice {
            self.asking = Some((Question::Call, 0.0));
        }
    }

    pub fn ask(&mut self, question: Question) {
        self.say(question.lines());
        self.asking = Some((question, 0.0));
    }

    /// what can be answered now, first it has to be read
    pub fn question(&self) -> Option<Question> {
        let asked = self.asking.filter(|_| !self.is_talking());
        asked.map(|asked| asked.0)
    }

    pub fn is_asking(&self) -> bool {
        self.asking.is_some()
    }

    /// seconds that they have been waiting for an answer
    pub fn wait(&mut self, dt: f32) -> f32 {
        let Some((_, time)) = &mut self.asking else {
            return 0.0;
        };
        *time += dt;
        *time
    }

    /// nothing means that you have not said anything
    pub fn answer(&mut self, honest: Option<bool>) {
        let Some((question, _)) = self.asking.take() else {
            return;
        };
        self.answers.retain(|known| known.0 != question);
        self.answers.push((question, honest == Some(true)));
        // the call is not the back seat
        if honest == Some(false) && question != Question::Call {
            self.lies += 1;
        }
        match honest {
            Some(honest) => self.say(question.reply(honest)),
            None => self.say(&["you don't say anything."]),
        }
        // on the phone there is nothing else to do
        self.held = question == Question::Call;
    }

    /// how many times you have told the truth
    pub fn honest(&self) -> usize {
        self.answers.iter().filter(|known| known.1).count()
    }

    pub fn has_answered(&self, question: Question) -> bool {
        self.answers.iter().any(|known| known.0 == question)
    }

    pub fn was_honest(&self, question: Question) -> bool {
        self.answers.contains(&(question, true))
    }

    /// what is being said is said by someone, not thought
    pub fn is_quote(&self) -> bool {
        self.queue
            .front()
            .is_some_and(|line| line.starts_with('\''))
    }

    pub fn remembers_everything(&self) -> bool {
        self.found.len() == MEMORIES
    }

    pub fn end(&mut self, ending: Ending) {
        self.ending = Some(ending);
        self.say(ending.lines());
    }

    pub fn is_talking(&self) -> bool {
        !self.queue.is_empty()
    }

    /// nothing else can be done until the text ends
    pub fn is_reading(&self) -> bool {
        self.held && self.is_talking()
    }

    /// move the text forward, true when a new letter appears
    pub fn update(&mut self, dt: f32) -> bool {
        let Some(line) = self.queue.front() else {
            return false;
        };
        let length = line.chars().count();
        let before = (self.time * TYPING) as usize;
        self.time += dt;
        let now = (self.time * TYPING) as usize;
        if self.time > length as f32 / TYPING + STAY + length as f32 * STAY_LETTER {
            self.queue.pop_front();
            self.time = 0.0;
            return false;
        }
        now > before && now <= length && line.chars().nth(now - 1) != Some(' ')
    }

    /// the part of the line that can be read already, and the length it will have
    pub fn line(&self) -> Option<(String, usize)> {
        let line = self.queue.front()?;
        let letters = (self.time * TYPING) as usize;
        Some((line.chars().take(letters).collect(), line.chars().count()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{LETTER, squares};

    #[test]
    fn every_line_fits_and_can_be_written() {
        let endings = Ending::ALL;
        let memories = [
            Memory::Tape,
            Memory::Voice,
            Memory::Photo,
            Memory::Receipt,
            Memory::Name,
            Memory::Drawing,
        ];
        assert_eq!(memories.len(), MEMORIES);
        let lines = endings
            .iter()
            .flat_map(|ending| ending.lines().iter().chain(ending.echo()))
            .chain(memories.iter().flat_map(|&memory| found_lines(memory)))
            .chain(Question::ALL.iter().flat_map(|one| {
                let replies = one.reply(false).iter().chain(one.reply(true));
                one.lines().iter().chain(replies)
            }));
        for line in lines {
            assert!(line.len() * LETTER < crate::WIDTH, "too long: {line}");
            for letter in line.chars().filter(|&letter| letter != ' ') {
                assert_ne!(squares(letter).count(), 0, "no glyph for {letter}");
            }
        }
    }

    #[test]
    fn pressing_a_key_many_times_does_not_skip_lines() {
        let mut story = Story::default();
        story.tell(&["one", "two", "three"]);
        for _ in 0..60 {
            story.hurry();
            story.update(1.0 / 60.0);
        }
        // one second is enough for two of them, never for all
        assert!(story.is_talking());
        assert_eq!(story.queue.back().unwrap(), "three");
    }

    #[test]
    fn lines_come_one_after_another_and_end() {
        let mut story = Story::default();
        story.say(&["one", "two"]);
        let mut seen = Vec::new();
        for _ in 0..2000 {
            story.update(1.0 / 60.0);
            if let Some((line, _)) = story.line()
                && line.len() == 3
                && seen.last() != Some(&line)
            {
                seen.push(line);
            }
        }
        assert_eq!(seen, ["one", "two"]);
        assert!(!story.is_talking());
    }
}
