use super::tale::LAST;
use super::*;

// the last chapter: the real road at 4:12, with your eyes closing. it is far behind the start
// of the trip, where nothing is strange, and the dream only comes back when you fall asleep

/// where it starts, in meters, next to a straight part of the road
const START: f32 = -39.0 * APART;
/// how long it is, in meters
const LONG: f32 = 2.0 * APART;
/// closing your eyes takes you back to one of these, in meters
const CHECKPOINT: f32 = 130.0;
/// how much the eyes open each time, from 0 to 1
pub(super) const OPEN: f32 = 0.34;
/// how fast they close, at the start and at the end
const TIRED: (f32, f32) = (0.13, 0.27);
/// how long they stay closed when you lose, in seconds
const ASLEEP: f32 = 2.0;
/// how far from the middle of the road you can go, in meters
const GRAVEL: f32 = 2.3;
const DITCH: f32 = 5.2;
/// someone stands in the road at the end, and this is how close you can see them, in meters
const SEEN: f32 = 48.0;
/// how much you have to turn to see the back seat, in radians
const BEHIND: f32 = 2.0;

pub(super) struct Night {
    /// how closed the eyes are, from 0 to 1
    pub lids: f32,
    /// distance done, in meters
    along: f32,
    /// lines that have been said
    told: usize,
    /// voices that can still wake you up
    helps: usize,
    /// the eyes are closed, and for how long
    asleep: Option<f32>,
    /// the car has stopped, and how long ago
    stopped: Option<f32>,
    /// you have seen who is on the back seat, and how long ago
    seen: Option<f32>,
}

/// how much of the screen the eyelids take, from 0 to 1
pub(super) fn shut(lids: f32) -> f32 {
    if lids > 0.0 { 0.22 + lids * 0.78 } else { 0.0 }
}

impl Night {
    fn progress(&self) -> f32 {
        (self.along / LONG).clamp(0.0, 1.0)
    }

    pub fn is_over(&self) -> bool {
        self.stopped.is_some()
    }

    pub fn dawn(&self) -> f32 {
        let waited = self.stopped.map_or(0.0, |time| smooth(time / 22.0) * 0.6);
        self.progress().powi(2) * 0.4 + waited
    }

    /// with the eyes half closed, the other road comes back
    pub fn dream(&self) -> f32 {
        smooth((self.lids - 0.25) / 0.6) * 0.9
    }

    /// the counter is a clock, and it works
    pub fn clock(&self) -> String {
        let minute = if self.seen.is_some() {
            13
        } else {
            2 + (self.progress() * 10.0) as i32
        };
        format!("4:{minute:02}")
    }

    pub fn prompt(&self) -> &'static str {
        let left = LONG - self.along;
        if self.asleep.is_some() || self.seen.is_some() {
            ""
        } else if self.stopped.is_some() {
            "LOOK BEHIND YOU"
        } else if left < SEEN {
            "S  BRAKE"
        } else if self.lids > 0.3 {
            "[E]  OPEN YOUR EYES"
        } else {
            ""
        }
    }

    /// the ones you see when you are falling asleep, and the one who is always at the end
    pub fn figures(&self) -> Vec<Figure> {
        let mut all = Vec::new();
        let first = (self.along / 13.0) as i32;
        for i in first..first + 9 {
            // each one comes at a different moment
            if self.is_over() || self.lids < 0.35 + salted(i, 910) * 0.4 {
                continue;
            }
            let z = START + (i as f32 + 0.5) * 13.0;
            let side = if salted(i, 911) < 0.5 { -1.0 } else { 1.0 };
            let x = road_center(z) + side * (2.7 + salted(i, 912));
            // the last one belongs to the toll
            let who = (salted(i, 913) * (cast::ALL.len() as f32 - 1.01)) as usize;
            all.push(Figure {
                who: cast::ALL[who],
                at: vec3(x, ground::ground_height(x, z), z),
                height: 1.65 + salted(i, 914) * 0.3,
                looking: None,
            });
        }
        if let Some(at) = self.in_the_road() {
            all.push(Figure {
                who: Who::You,
                at,
                // a bit too tall
                height: 2.2,
                looking: None,
            });
        }
        all
    }

    /// where the one at the end is, if they can be seen already
    pub fn in_the_road(&self) -> Option<Vec3> {
        let close = !self.is_over() && LONG - self.along < SEEN * 1.6;
        let z = START + LONG;
        let x = road_center(z);
        close.then(|| vec3(x, ground::ground_height(x, z), z))
    }
}

impl Game {
    /// you touch your own shoulder
    pub(super) fn begin_night(&mut self) {
        self.sound.play(Event::Skid);
        self.night = Some(Night {
            lids: 0.75,
            along: 0.0,
            told: 0,
            helps: self.story.honest(),
            asleep: None,
            stopped: None,
            seen: None,
        });
        self.chapter = (LAST, 0.0);
        self.passenger = Some(0.0);
        self.behind = None;
        self.player.sit_in_car();
        self.car.put(START);
        self.car.speed = 7.0;
        self.car.empty = false;
        self.car.fuel = 1.0;
        (self.camera.look, self.camera.pitch) = (0.0, -0.04);
        self.story.say(&[
            "you touch your own shoulder.",
            "a horn. gravel. a white line under the wheel.",
            "keep your eyes open.",
        ]);
    }

    pub(super) fn stay_awake(&mut self, input: &Input, dt: f32) {
        self.turn_page(dt);
        self.find_floor(dt);
        let Some(mut night) = self.night.take() else {
            return;
        };
        if let Some(time) = night.stopped {
            self.look_at_the_seat(&mut night, time, dt);
        } else if let Some(time) = night.asleep {
            self.sleep(&mut night, time, dt);
        } else {
            self.drive_home(&mut night, input, dt);
        }
        self.night = Some(night);
    }

    fn drive_home(&mut self, night: &mut Night, input: &Input, dt: f32) {
        let mut wheel = input.clone();
        wheel.pressed.remove(&KeyCode::KeyE);
        // the foot is asleep on the pedal
        if !input.is_key_down(KeyCode::KeyS) {
            wheel.keys.insert(KeyCode::KeyW);
        }
        self.player
            .update(&wheel, &mut self.car, &mut self.camera, dt);
        night.along = self.car.position - START;

        let speed = TIRED.0 + (TIRED.1 - TIRED.0) * night.progress();
        night.lids += speed * dt;
        if input.was_pressed(KeyCode::KeyE) {
            night.lids -= OPEN;
        }
        // who has heard the truth helps you once
        if night.lids > 0.82 && night.helps > 0 {
            night.helps -= 1;
            night.lids = 0.0;
            self.shake = 0.8;
            self.sound.play(Event::Scare);
            self.story.say(&["'wake up!'"]);
        }
        let away = (self.car.offset - road_center(self.car.position)).abs();
        if away > GRAVEL {
            // the stones under the wheels wake anyone up
            self.shake = self.shake.max(0.45);
            night.lids -= 0.6 * dt;
        }
        night.lids = night.lids.clamp(0.0, 1.0);

        let left = LONG - night.along;
        let known = |question| self.story.was_honest(question);
        let pick = |question, honest, other| if known(question) { honest } else { other };
        let lines = [
            (70.0, "the trees are only trees."),
            (
                190.0,
                pick(
                    Question::Call,
                    "'i am still here', says the phone on the seat.",
                    "the phone rings on the seat. you can't let go of the wheel.",
                ),
            ),
            (
                340.0,
                pick(
                    Question::There,
                    "'i can see our light.'",
                    "'are we there yet?'",
                ),
            ),
            (
                500.0,
                pick(
                    Question::People,
                    "'don't look at them. look at the line.'",
                    "there is nobody by the road. only when you blink.",
                ),
            ),
            (
                660.0,
                pick(
                    Question::Toll,
                    "'don't tell him your name this time.'",
                    "'you are talking in your sleep.'",
                ),
            ),
            (
                820.0,
                pick(
                    Question::Asleep,
                    "'wake up. wake up. wake up.'",
                    "'your eyes are closed.'",
                ),
            ),
            (LONG - SEEN, "there is someone in the road."),
        ];
        if let Some(&(at, line)) = lines.get(night.told)
            && night.along > at
        {
            night.told += 1;
            self.story.say(&[line]);
        }

        if left < SEEN && self.car.speed < 0.4 {
            // it is the first time that you stop
            self.car.speed = 0.0;
            night.lids = 0.0;
            night.stopped = Some(0.0);
            self.sound.play(Event::Gone);
            self.story.say(&[
                "there is nobody in the road.",
                "it is very quiet without the engine.",
                "someone is breathing behind you.",
            ]);
        } else if night.lids >= 1.0 || away > DITCH || left < 2.6 {
            night.lids = 1.0;
            night.asleep = Some(0.0);
            self.shake = 1.0;
            self.sound.play(Event::Bump);
        }
    }

    /// 4:12 is a very long minute
    fn sleep(&mut self, night: &mut Night, time: f32, dt: f32) {
        let now = time + dt;
        night.asleep = Some(now);
        if time == 0.0 {
            self.story.say(&["it is 4:12.", "again."]);
        }
        if now > ASLEEP {
            let last = (night.along / CHECKPOINT - 0.35).floor().max(0.0);
            // the end needs some space before it
            let along = (last * CHECKPOINT).min(LONG - SEEN - 40.0);
            self.car.put(START + along);
            self.car.speed = 6.0;
            (self.camera.look, self.camera.pitch) = (0.0, -0.04);
            night.along = along;
            night.asleep = None;
            night.lids = 0.3;
            self.sound.play(Event::Skid);
        }
    }

    fn look_at_the_seat(&mut self, night: &mut Night, time: f32, dt: f32) {
        night.stopped = Some(time + dt);
        let Some(seen) = night.seen else {
            let look = (self.camera.look + PI).rem_euclid(TAU) - PI;
            if look.abs() > BEHIND && time > 2.0 {
                night.seen = Some(0.0);
                let truth = self.story.honest() > 2;
                self.story.say(if truth {
                    &[
                        "they were there the whole night.",
                        "'are we home?'",
                        "you say that you don't know. that you are going to stop here.",
                        "'okay', and they go back to sleep.",
                    ]
                } else {
                    &[
                        "they were there the whole night.",
                        "asleep, with the red car in their hands.",
                        "you don't say ten more minutes. you don't say anything.",
                    ]
                });
            }
            return;
        };
        night.seen = Some(seen + dt);
        if seen > 2.0 && !self.story.is_talking() {
            self.finish(Ending::Awake);
        }
    }
}
