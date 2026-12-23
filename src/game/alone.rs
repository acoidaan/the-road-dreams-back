use super::*;
use crate::places::Place;
use crate::sights::Far;

// what the road does so you don't go where you shouldn't: you don't get close to some
// things, you don't leave the car behind, and you don't leave it alone for too long

/// with a group of people closer than this you don't get out of the car, in meters
const STAY_INSIDE: f32 = 40.0;
/// and on foot you don't get closer than this
pub(super) const TOO_CLOSE: f32 = 20.0;
/// the same two with a giant
const GIANT_INSIDE: f32 = 50.0;
const GIANT_CLOSE: f32 = 40.0;
/// here the water is already too deep, on foot and with the car
const DEEP: f32 = 12.5;
const DEEP_CAR: f32 = 11.0;
/// how long the legs walk away on their own, in seconds
const RETREAT_TIME: f32 = 3.5;

/// from here on you miss the car, in meters
const MISS_CAR: f32 = 28.0;
/// and from here on the road takes you back to it
pub(super) const TOO_FAR: f32 = 75.0;
/// the places are big, and the car can be far when it runs out of fuel
const PLACE_SIZE: f32 = 45.0;
/// how far from the road the car can go, in meters
pub(super) const NO_ROAD: f32 = 90.0;

/// how long the car can be alone before somebody notices it, in seconds
const NOTICED: f32 = 12.0;
/// how long they need to open it
const BREAK_IN: f32 = 11.0;
/// and how long you see it leave
const LEAVING: f32 = 9.5;

/// something you don't want to be close to
struct Fear {
    center: Vec3,
    /// how close you get on foot, and from where you get out of the car
    close: f32,
    inside: f32,
    /// what you think inside the car and outside
    door: &'static [&'static str],
    legs: &'static [&'static str],
}

/// the one who wants your car
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Thief {
    /// nobody, and how long the car has been alone
    #[default]
    Away,
    Alone(f32),
    /// next to the door, for this long
    Trying(f32),
    /// driving it
    Leaving(f32),
    /// you saw them, they won't try again
    Seen,
}

/// a chair where you are sitting
#[derive(Clone, Copy)]
pub(super) struct Rest {
    pub at: Vec3,
    pub heading: f32,
    pub lines: &'static [&'static str],
    pub time: f32,
}

/// seconds between the steps of the ones behind you
const STALK_STEP: f32 = 0.62;

impl Game {
    /// the closest group of people, and how far it is
    #[cfg(test)]
    pub(super) fn crowd(&self) -> Option<(Vec3, f32)> {
        let here = self.here();
        self.crowds()
            .map(|crowd| (crowd.center, crowd.distance(here)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// what scares you the most right now, and how far it is
    fn fear(&self) -> Option<(Fear, f32)> {
        let crowds = self.crowds().map(|crowd| Fear {
            center: crowd.center,
            close: TOO_CLOSE,
            inside: STAY_INSIDE,
            door: &[
                "i shouldn't get out here...",
                "no. not with all of them there.",
                "the door stays closed.",
                "they are not looking at me. they are looking at the car.",
            ],
            legs: &[
                "i shouldn't go near them...",
                "my legs know better than me.",
                "they have not moved. i have.",
            ],
        });
        let sights = self.sights.near.iter().filter_map(|sight| {
            let (close, inside, door, legs): (_, _, &'static [_], &'static [_]) = match sight.far? {
                Far::People => (
                    TOO_CLOSE - 7.0,
                    STAY_INSIDE,
                    &[
                        "i shouldn't get out here...",
                        "they are standing in the water. all of them.",
                        "one of them has heard the engine.",
                    ],
                    &[
                        "i shouldn't go near them...",
                        "the water is up to their waist.",
                    ],
                ),
                Far::Giant => (
                    GIANT_CLOSE,
                    GIANT_INSIDE,
                    &[
                        "i am not getting out with that there.",
                        "no. no. no. keep driving.",
                        "if i don't open the door it hasn't seen me.",
                        "my hand doesn't want to open the door.",
                    ],
                    &[
                        "that is close enough.",
                        "it has turned its head. it has turned its head.",
                        "back. slowly. back to the car.",
                    ],
                ),
                Far::Deep => (
                    DEEP,
                    0.0,
                    &[""],
                    &[
                        "it gets too deep. something touches my leg.",
                        "whoever lives there doesn't want visits.",
                        "the light goes further when i get close.",
                    ],
                ),
            };
            Some(Fear {
                center: sight.at,
                close,
                inside,
                door,
                legs,
            })
        });
        let here = self.here();
        crowds
            .chain(sights)
            .map(|fear| {
                let gap = fear.center - here;
                let far = gap.x.hypot(gap.z);
                (fear, far)
            })
            .min_by(|a, b| (a.1 - a.0.close).total_cmp(&(b.1 - b.0.close)))
    }

    /// near some things you don't do what you want, true if it happened
    pub(super) fn stay_away(&mut self, input: &Input) -> bool {
        let Some((fear, distance)) = self.fear() else {
            return false;
        };
        if self.player.is_driving() {
            let leaving = input.was_pressed(KeyCode::KeyE) && self.car.speed.abs() < 1.0;
            // without fuel there is no other way
            if leaving && distance < fear.inside && !self.car.empty {
                self.think(fear.door);
                return true;
            }
            // the door would open under the water
            if leaving && !self.car.empty && self.car.in_water() {
                self.think(&[
                    "the water reaches the door. not here.",
                    "if i open it, everything gets wet. he would know.",
                ]);
                return true;
            }
            // the car floats back
            if distance < DEEP_CAR && fear.inside == 0.0 {
                let gap = self.here() - fear.center;
                let out = vec3(gap.x, 0.0, gap.z).normalized() * (DEEP_CAR - distance);
                self.car.offset += out.x;
                self.car.position += out.z;
                self.car.speed = 0.0;
                self.think(&["the wheels don't touch the ground anymore."]);
            }
        } else if distance < fear.close && !self.player.is_retreating() {
            self.player.retreat_from(fear.center, RETREAT_TIME);
            self.think(fear.legs);
        }
        false
    }

    /// nobody walks to the end of this road
    pub(super) fn miss_the_car(&mut self) {
        let here = self.here();
        if self.player.is_driving() || self.car.empty || self.blink.is_some() {
            return;
        }
        let gap = here - self.car.at();
        let far = gap.x.hypot(gap.z);
        let busy = self
            .places
            .iter()
            .any(|place| place.kind != Kind::Before && near_place(place, here));
        // leaving through the grass is another way of ending this
        let on_road = (here.x - road_center(here.z)).abs() < 30.0;
        if far < MISS_CAR || busy {
            return;
        }
        if far > TOO_FAR && on_road {
            self.blink = Some((0.0, here.z));
            self.story.say(&[
                "you close your eyes for a second.",
                "you are next to the car. you never left it.",
            ]);
        } else if self.time - self.thought_at > 13.0 {
            self.think(&[
                "i should take the car.",
                "it is too far to walk. it is always too far.",
                "i left the car alone. i should go back.",
                "nobody walks on this road. nobody.",
                "dad always said: never leave the car.",
                "did i leave the engine running?",
                "the road gets longer when i walk.",
                "my feet hurt. how long have i been walking?",
            ]);
        }
    }

    /// what closes the road closes it for you too, you have to pass with the car
    pub(super) fn stay_with_the_car(&mut self) {
        if self.player.is_driving() || self.player.is_retreating() {
            return;
        }
        let gates = self
            .places
            .iter()
            .filter(|p| p.kind == Kind::Toll && p.gate.is_some());
        let gates = gates.map(|place| place.center.z + 3.2);
        let barriers = self.barriers.iter().filter(|barrier| !barrier.is_open());
        let mut closed = gates.chain(barriers.map(|barrier| barrier.z));
        let (here, car) = (self.here(), self.car.position);
        if closed.any(|z| car < z && here.z > z + 5.0 && here.z < z + 40.0) {
            self.player
                .retreat_from(here + vec3(0.0, 0.0, 10.0), RETREAT_TIME);
            self.think(&[
                "not without the car.",
                "i have to open it. i need the car on this side.",
                "if i leave the car here somebody will take it.",
            ]);
        }
    }

    /// how high the floor is over the ground at a point
    fn floor_over(&self, x: f32, z: f32) -> f32 {
        let places = self.places.iter().filter_map(|place| place.floor_at(x, z));
        let boards = self.sights.near.iter().filter_map(|sight| sight.boards);
        let boards = boards
            .filter(|(wall, _)| wall.has(x, z))
            .map(|board| board.1);
        let ground = ground::ground_height(x, z);
        places
            .chain(boards)
            .map(|top| top - ground)
            .fold(0.0, f32::max)
    }

    /// the feet and the wheels go over what has been built
    pub(super) fn find_floor(&mut self, dt: f32) {
        let here = self.here();
        self.player.step_on(self.floor_over(here.x, here.z), dt);
        let [front, back] = self.car.axles().map(|(x, z)| self.floor_over(x, z));
        self.car.step_on(front, back);
    }

    /// nobody walks on the water, before is where you were
    pub(super) fn stay_dry(&mut self, before: (f32, f32)) {
        let deep = |x: f32, z: f32| ground::is_deep(x, z) && self.floor_over(x, z) == 0.0;
        let (x, z) = (self.player.offset, self.player.position);
        // if the car has left you in the middle of it, you can get out
        if self.player.is_driving() || !deep(x, z) || deep(before.0, before.1) {
            return;
        }
        // follow the shore instead of stopping
        let along = [(x, before.1), (before.0, z)];
        let dry = along.into_iter().find(|&(x, z)| !deep(x, z));
        let (x, z) = dry.unwrap_or(before);
        self.player.stop_at(x, z);
        self.think(&[
            "i can't see the bottom.",
            "the water is black. i am not going in there.",
            "something moves the water from below.",
            "it is not that deep. that is what it wants me to think.",
        ]);
    }

    /// the ones from the shop window walk while you look at something else
    pub(super) fn stalkers(&mut self, dt: f32) {
        if self.player.is_driving() || self.title > 0.0 {
            return;
        }
        let view = self.view();
        let wheels = self.car.axles();
        let free = |x: f32, z: f32| {
            !ground::is_deep(x, z)
                && wheels
                    .iter()
                    .all(|axle| (axle.0 - x).hypot(axle.1 - z) > 1.6)
        };
        let Some(at) = self.sights.stalk(&view, dt, free) else {
            return;
        };
        if self.time - self.stalked_at < STALK_STEP {
            return;
        }
        // the first time you only hear it
        let first = self.stalked_at < 0.0;
        self.stalked_at = self.time;
        self.sound.play(Event::Step(Surface::Grass));
        if first {
            self.think(&["those are not my steps."]);
        } else if (at - view.eye).length() < 3.2 {
            self.think(&[
                "it was further away.",
                "don't blink. don't blink.",
                "they only move when i look at something else.",
            ]);
        }
    }

    /// who sleeps on the bench is only there until you look away
    pub(super) fn watch_sleeper(&mut self, dt: f32) {
        let Some(time) = self.sleeper else { return };
        let view = self.view();
        let mut shelters = self.places.iter_mut();
        let Some(place) = shelters.find(|p| p.kind == Kind::Shelter && p.asleep.is_some()) else {
            return;
        };
        let gap = place.bench() + vec3(0.0, 0.6, 0.0) - view.eye;
        let aim = gap.normalized().dot(view.basis.forward);
        if aim > 0.75 && gap.length() < 9.0 {
            self.sleeper = Some(time + dt);
        } else if aim < 0.25 && time > 0.7 {
            self.sleeper = None;
            place.asleep = None;
            place.things.retain(|thing| thing.prompt != "look");
            self.sound.play(Event::Gone);
        }
    }

    /// true if there is nothing between your eyes and the car, and you look at it
    fn sees_the_car(&self) -> bool {
        let view = self.view();
        let gap = self.car.at() + vec3(0.0, 0.8, 0.0) - view.eye;
        let far = gap.length();
        if far < 5.0 {
            return true;
        }
        if gap.normalized().dot(view.basis.forward) < 0.8 {
            return false;
        }
        let steps = (far / 0.25) as i32;
        (0..steps).all(|i| {
            let at = view.eye + gap * (i as f32 / steps as f32);
            let blocked = |place: &Place| place.stay_out(&mut { at.x }, &mut { at.z }, 0.05);
            !self.places.iter().any(blocked)
        })
    }

    /// they only try once in each trip, and only in one of the places
    pub(super) fn thief_place(&self) -> i32 {
        // at the motel you are locked in, it would not be fair
        [4, 6][(salted(5, 148) * 1.99) as usize]
    }

    /// there are people who have been here for too long, and they need a car
    pub(super) fn watch_thief(&mut self, dt: f32) {
        let gap = self.here() - self.car.at();
        let far = gap.x.hypot(gap.z);
        self.thief = match self.thief {
            Thief::Away | Thief::Alone(_) => {
                let place = (self.here().z / APART).round() as i32;
                let safe = self.player.is_driving() || self.car.empty || self.table.is_some();
                if safe || place != self.thief_place() {
                    return;
                }
                let alone = match self.thief {
                    Thief::Alone(time) => time,
                    _ => 0.0,
                };
                if far < 9.0 || self.sees_the_car() {
                    return;
                }
                if alone > NOTICED && !self.story.is_talking() {
                    self.sound.play(Event::Handle);
                    self.story.say(&["was that the door of the car?"]);
                    Thief::Trying(0.0)
                } else {
                    Thief::Alone(alone + dt)
                }
            }
            Thief::Trying(time) => {
                if self.player.is_driving() || self.sees_the_car() {
                    self.sound.play(Event::Gone);
                    self.story.say(&[
                        "there was someone at the door of my car.",
                        "they want to leave as much as i do.",
                    ]);
                    Thief::Seen
                } else if time > BREAK_IN {
                    self.sound.play(Event::Ignition);
                    self.story.say(&["that is the engine of my car."]);
                    Thief::Leaving(0.0)
                } else {
                    Thief::Trying(time + dt)
                }
            }
            Thief::Leaving(time) => {
                // they drive better than you
                let ahead = self.car.position + 7.0;
                let wanted = (road_center(ahead) - self.car.offset).atan2(7.0);
                let wrong = wanted - self.car.heading;
                let mut keys = Input::default();
                if time > 1.2 {
                    keys.keys.insert(KeyCode::KeyW);
                    self.car.speed += dt * 1.6;
                }
                if wrong.abs() > 0.03 {
                    let side = if wrong > 0.0 {
                        KeyCode::KeyD
                    } else {
                        KeyCode::KeyA
                    };
                    keys.keys.insert(side);
                }
                self.car.update(&keys, dt);
                if time < 4.0 && time + dt >= 4.0 {
                    self.story.say(&["hey. hey! wait!"]);
                }
                if time > LEAVING {
                    self.finish(Ending::Stolen);
                }
                Thief::Leaving(time + dt)
            }
            Thief::Seen => Thief::Seen,
        };
    }

    /// who is next to the door of the car
    pub(super) fn thief_figure(&self) -> Option<Figure> {
        let Thief::Trying(_) = self.thief else {
            return None;
        };
        let at = self.car.at() + self.car.basis().apply(vec3(-1.15, 0.0, 0.1));
        Some(Figure {
            who: cast::ALL[(salted(6, 148) * (cast::NORMAL as f32 - 0.01)) as usize],
            at: vec3(at.x, ground::ground_height(at.x, at.z), at.z),
            height: 1.78,
            looking: Some(self.car.at()),
        })
    }

    /// sit on a chair, look around and get up again
    pub(super) fn rest(&mut self, input: &Input, dt: f32) {
        let Some(rest) = &mut self.resting else {
            return;
        };
        let before = rest.time;
        rest.time += dt;
        let rest = *rest;
        let now = |at: f32| before < at && rest.time >= at;
        if now(1.2) {
            self.story.say(rest.lines);
        }
        // the first chair brings company
        if now(11.0) && !self.sat {
            self.sat = true;
            self.sound.play(Event::Creak);
            self.story.say(&["someone sits down behind you."]);
            self.appear_behind(Who::Smile, 2.2, 2.0);
        }
        if input.was_pressed(KeyCode::KeyE) && rest.time > 0.4 {
            self.sound.play(Event::Creak);
            let ahead = Basis::new(rest.heading, 0.0).forward * 0.62;
            self.player.put(rest.at.x + ahead.x, rest.at.z + ahead.z);
            self.resting = None;
        }
    }

    /// someone right behind your back, until you turn around
    pub(super) fn appear_behind(&mut self, who: Who, far: f32, height: f32) {
        let view = self.view();
        let back = vec3(view.basis.forward.x, 0.0, view.basis.forward.z).normalized();
        let at = view.eye - back * far;
        let figure = Figure {
            who,
            at: vec3(at.x, ground::ground_height(at.x, at.z), at.z),
            height,
            looking: None,
        };
        self.behind = Some((figure, 0.0));
    }

    /// it leaves when you have had time to be sure
    pub(super) fn watch_behind(&mut self, dt: f32) {
        let view = self.view();
        let Some((figure, seen)) = &mut self.behind else {
            return;
        };
        let gap = figure.at - view.eye;
        let flat = vec3(gap.x, 0.0, gap.z);
        let ahead = vec3(view.basis.forward.x, 0.0, view.basis.forward.z);
        if flat.normalized().dot(ahead.normalized()) > 0.72 {
            if *seen == 0.0 {
                self.sound.play(Event::Scare);
                self.shake = 1.0;
            }
            *seen += dt;
        }
        if *seen > 0.7 || gap.length() > 60.0 {
            self.behind = None;
            self.sound.play(Event::Gone);
        }
    }
}

fn near_place(place: &Place, here: Vec3) -> bool {
    let gap = place.center - here;
    gap.x.hypot(gap.z) < PLACE_SIZE
}
