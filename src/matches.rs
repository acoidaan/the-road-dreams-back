use crate::input::Input;
use crate::random::salted;
use winit::keyboard::KeyCode;

/// candles each one starts with
pub const CANDLES: usize = 3;
/// what is inside each box: matches that light and matches that don't, then it is random
const BOXES: [(usize, usize); 3] = [(1, 2), (2, 2), (3, 2)];

/// how long each part takes, in seconds
const DEAL_TIME: f32 = 3.4;
const THINK_TIME: f32 = 2.2;
const STRIKE_TIME: f32 = 1.5;
const RESULT_TIME: f32 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    You,
    Him,
}

impl Side {
    fn other(self) -> Side {
        match self {
            Side::You => Side::Him,
            Side::Him => Side::You,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// he counts the matches in front of you
    Deal,
    /// someone has to decide
    Choose,
    /// the match is held in front of a face
    Strike {
        face: Side,
    },
    /// it lights or it doesn't
    Result {
        face: Side,
        lit: bool,
    },
    Over {
        won: bool,
    },
}

/// what the rest of the game has to know, mostly for the sound
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moment {
    Deal,
    Strike,
    Lit,
    Dud,
    Shake(bool),
}

/// a game with matches: the ones that light show a face, and a shown face loses a candle
///
/// striking a match in front of yourself that doesn't light lets you go on
pub struct Matches {
    pub phase: Phase,
    pub turn: Side,
    pub candles: [usize; 2],
    /// the matches left in the box, the last one is the next
    matches: Vec<bool>,
    /// seconds in this phase
    time: f32,
    boxes: usize,
    /// what you heard when shaking the next match, only once per box
    pub heard: Option<bool>,
    can_shake: bool,
    drawn: i32,
}

impl Matches {
    pub fn new() -> Matches {
        let mut game = Matches {
            phase: Phase::Deal,
            turn: Side::You,
            candles: [CANDLES; 2],
            matches: Vec::new(),
            time: 0.0,
            boxes: 0,
            heard: None,
            can_shake: true,
            drawn: 0,
        };
        game.deal();
        game
    }

    fn random(&mut self) -> f32 {
        self.drawn += 1;
        salted(self.drawn, 120)
    }

    fn deal(&mut self) {
        let (lit, duds) = match BOXES.get(self.boxes) {
            Some(&counts) => counts,
            None => {
                let more = |r: f32| 2 + (r * 2.99) as usize;
                (more(self.random()), more(self.random()))
            }
        };
        self.boxes += 1;
        self.matches = (0..lit + duds).map(|i| i < lit).collect();
        for i in (1..self.matches.len()).rev() {
            let j = (self.random() * (i as f32 + 0.999)) as usize;
            self.matches.swap(i, j);
        }
        self.can_shake = true;
        self.heard = None;
        self.go(Phase::Deal);
    }

    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.time = 0.0;
    }

    /// matches left that light, and matches left that don't
    pub fn left(&self) -> (usize, usize) {
        let lit = self.matches.iter().filter(|&&lit| lit).count();
        (lit, self.matches.len() - lit)
    }

    pub fn can_shake(&self) -> bool {
        self.can_shake
    }

    /// he only knows what you know: how many of each are left
    fn his_choice(&mut self) -> Side {
        let (lit, duds) = self.left();
        match lit.cmp(&duds) {
            std::cmp::Ordering::Greater => Side::You,
            std::cmp::Ordering::Less => Side::Him,
            std::cmp::Ordering::Equal if self.random() < 0.6 => Side::You,
            std::cmp::Ordering::Equal => Side::Him,
        }
    }

    pub fn update(&mut self, input: &Input, dt: f32) -> Option<Moment> {
        let start = self.time == 0.0;
        self.time += dt;
        match self.phase {
            Phase::Deal => {
                if self.time > DEAL_TIME {
                    self.go(Phase::Choose);
                }
                start.then_some(Moment::Deal)
            }
            Phase::Choose if self.turn == Side::Him => {
                if self.time > THINK_TIME {
                    let face = self.his_choice();
                    self.go(Phase::Strike { face });
                    return Some(Moment::Strike);
                }
                None
            }
            Phase::Choose => {
                if input.was_pressed(KeyCode::Space) && self.can_shake {
                    self.can_shake = false;
                    self.heard = self.matches.last().copied();
                    return self.heard.map(Moment::Shake);
                }
                let face = if input.was_pressed(KeyCode::KeyW) {
                    Side::Him
                } else if input.was_pressed(KeyCode::KeyS) {
                    Side::You
                } else {
                    return None;
                };
                self.go(Phase::Strike { face });
                Some(Moment::Strike)
            }
            Phase::Strike { face } => {
                if self.time < STRIKE_TIME {
                    return None;
                }
                let lit = self.matches.pop().unwrap_or(false);
                self.heard = None;
                if lit {
                    self.candles[face as usize] -= 1;
                }
                self.go(Phase::Result { face, lit });
                Some(if lit { Moment::Lit } else { Moment::Dud })
            }
            Phase::Result { face, lit } => {
                if self.time < RESULT_TIME {
                    return None;
                }
                if self.candles[face as usize] == 0 {
                    self.go(Phase::Over {
                        won: face == Side::Him,
                    });
                    return None;
                }
                // a dud in front of your own face is worth another turn
                if lit || face != self.turn {
                    self.turn = self.turn.other();
                }
                if self.matches.is_empty() {
                    self.deal();
                } else {
                    self.go(Phase::Choose);
                }
                None
            }
            Phase::Over { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::set_seed;

    fn press(key: KeyCode) -> Input {
        Input {
            pressed: [key].into(),
            ..Input::default()
        }
    }

    /// play until the end choosing with a rule, true if the player wins
    fn play(choose: impl Fn(&Matches) -> KeyCode) -> bool {
        let mut game = Matches::new();
        for _ in 0..100_000 {
            let input = press(choose(&game));
            game.update(&input, 0.1);
            if let Phase::Over { won } = game.phase {
                assert!(game.candles.contains(&0));
                return won;
            }
        }
        panic!("the game never ends");
    }

    #[test]
    fn thinking_wins_more_than_not_thinking() {
        let wins = |choose: fn(&Matches) -> KeyCode| {
            let won = |seed: &u32| {
                set_seed(*seed);
                play(choose)
            };
            (0..400).filter(won).count()
        };
        let careful = wins(|game| {
            let (lit, duds) = game.left();
            match game.heard {
                None if game.can_shake() => KeyCode::Space,
                Some(true) => KeyCode::KeyW,
                Some(false) => KeyCode::KeyS,
                None if lit >= duds => KeyCode::KeyW,
                None => KeyCode::KeyS,
            }
        });
        let careless = wins(|_| KeyCode::KeyS);
        assert!(careful > 220 && careful < 390, "careful {careful}");
        assert!(careless < careful / 2, "careless {careless}");
    }

    #[test]
    fn a_dud_for_yourself_keeps_the_turn() {
        let mut game = Matches::new();
        game.matches = vec![true, false];
        game.go(Phase::Choose);
        game.update(&press(KeyCode::KeyS), 0.1);
        for _ in 0..50 {
            game.update(&Input::default(), 0.1);
        }
        assert_eq!((game.turn, game.phase), (Side::You, Phase::Choose));
        assert_eq!(game.candles, [CANDLES; 2]);
    }
}
