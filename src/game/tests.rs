use super::alone::TOO_CLOSE;
use super::*;
use crate::window::Next;
use crate::{HEIGHT, WIDTH};

const DT: f32 = 1.0 / 30.0;

fn keys(keys: &[KeyCode]) -> Input {
    Input {
        keys: keys.iter().copied().collect(),
        pressed: keys.iter().copied().collect(),
        ..Input::default()
    }
}

fn save(game: &mut Game, name: &str) {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    game.draw(&mut pixels);
    let mut bytes = format!("P6 {WIDTH} {HEIGHT} 255\n").into_bytes();
    for pixel in pixels {
        bytes.extend(&pixel.to_be_bytes()[1..]);
    }
    std::fs::write(format!("target/photos/{name}.ppm"), bytes).unwrap();
}

/// plays on its own, to know that every ending can be reached
struct Bot {
    game: Game,
}

impl Bot {
    fn new(seed: u32) -> Bot {
        let mut game = Game::new(WIDTH, HEIGHT, seed, Shared::new(seed), Vec::new());
        for _ in 0..500 {
            game.update(&Input::default(), DT);
        }
        assert_eq!(game.player.eyes_open(), 1.0);
        Bot { game }
    }

    /// nothing asks you to stop anymore
    fn free_road(&mut self) {
        self.game.story.found = vec![
            Memory::Tape,
            Memory::Voice,
            Memory::Photo,
            Memory::Receipt,
            Memory::Drawing,
        ];
        // the radio has nothing new to say about them
        (self.game.corrected, self.game.news) = (self.game.story.found.len(), usize::MAX);
        self.game.fuel_until = f32::INFINITY;
        for barrier in &mut self.game.barriers {
            barrier.done_part = 1.0;
        }
    }

    fn look_at(&mut self, point: Vec3) {
        let gap = point - self.game.view().eye;
        self.game.camera.look = gap.x.atan2(gap.z);
        self.game.camera.pitch = gap.y.atan2(gap.x.hypot(gap.z));
    }

    /// walk in a straight line until being this close to a point
    fn walk(&mut self, point: Vec3, close: f32) {
        let mut before = self.game.here();
        let mut around = 0;
        for i in 0..3000 {
            let here = self.game.here();
            // something is in the way, go around it for a while, each time to a different side
            if i % 20 == 19 {
                if (here - before).length() < 0.4 && around <= 0 {
                    around = 45 + i / 10;
                }
                before = here;
            }
            around -= 1;
            if (point.x - here.x).hypot(point.z - here.z) < close {
                return;
            }
            self.look_at(point);
            let aside = if i / 200 % 2 == 0 {
                KeyCode::KeyD
            } else {
                KeyCode::KeyA
            };
            let held = [KeyCode::KeyW, aside];
            self.game
                .update(&keys(&held[..1 + (around > 0) as usize]), DT);
            if self.game.story.ending.is_some() {
                return;
            }
        }
        panic!("stuck at {:?} going to {point:?}", self.game.here());
    }

    /// next to the door
    fn walk_to_car(&mut self) {
        let car = &self.game.car;
        let door = car.at() - car.basis().right * 1.5;
        self.walk(door, 0.3);
    }

    fn get_in(&mut self) {
        self.read();
        self.walk_to_car();
        // look away from everything else
        self.game.camera.pitch = 1.2;
        self.game.update(&keys(&[KeyCode::KeyE]), DT);
        assert!(self.game.player.is_driving());
    }

    fn get_out(&mut self) {
        for _ in 0..300 {
            if self.game.car.speed.abs() < 0.5 {
                break;
            }
            self.game.update(&keys(&[KeyCode::KeyS]), DT);
        }
        self.game.update(&keys(&[KeyCode::KeyE]), DT);
        assert!(!self.game.player.is_driving());
    }

    /// follow the road until a point of the trip, true if it gets there
    fn drive(&mut self, z: f32) -> bool {
        self.drive_beside(z, 0.0)
    }

    /// the same, but this far from the middle of the road
    fn drive_beside(&mut self, z: f32, side: f32) -> bool {
        for _ in 0..40_000 {
            let car = &self.game.car;
            if car.position > z {
                return true;
            }
            let ahead = car.position + 7.0;
            let wanted = (road_center(ahead) + side - car.offset).atan2(7.0);
            let wrong = wanted - car.heading;
            let mut held = vec![KeyCode::KeyW];
            if wrong.abs() > 0.02 {
                held.push(if wrong > 0.0 {
                    KeyCode::KeyD
                } else {
                    KeyCode::KeyA
                });
            }
            if self.game.sleepy > 0.5 {
                held.push(KeyCode::KeyE);
            }
            self.game.update(&keys(&held), DT);
        }
        false
    }

    /// wait until there is nothing to read
    fn read(&mut self) {
        while self.game.story.held && self.game.story.is_talking() {
            self.game.update(&keys(&[KeyCode::KeyE]), DT);
        }
    }

    /// use the first thing of the place that does something like this
    #[track_caller]
    fn use_thing(&mut self, wanted: impl Fn(&Use) -> bool) {
        self.read();
        let mut things: Vec<Vec3> = self
            .game
            .things()
            .filter(|thing| wanted(&thing.action))
            .map(|thing| thing.at)
            .collect();
        let here = self.game.here();
        let far = |at: &Vec3| (at.x - here.x).hypot(at.z - here.z);
        things.sort_by(|a, b| far(a).total_cmp(&far(b)));
        self.look_at(*things.first().expect("the thing is not here"));
        let here = self.game.here();
        let Some(target) = self.game.target() else {
            panic!("{:?} can't be reached from {here:?}", things[0]);
        };
        assert!(wanted(&target.action));
        self.game.update(&keys(&[KeyCode::KeyE]), DT);
    }

    /// the point of a place, x is the distance to the road
    fn point(&self, index: i32, x: f32, z: f32) -> Vec3 {
        let place = Place::new(index, &[], None);
        let side = (place.bench().x - place.center.x).signum();
        place.center + vec3(x * side, 1.0, z)
    }

    #[track_caller]
    fn visit(&mut self, index: i32, way: &[(f32, f32)], memory: Memory) {
        assert!(self.drive(index as f32 * APART - 6.0));
        self.get_out();
        let stops: Vec<Vec3> = way.iter().map(|&(x, z)| self.point(index, x, z)).collect();
        for &stop in &stops {
            self.walk(stop, 0.5);
        }
        self.use_thing(|action| *action == Use::Take(memory));
        assert!(self.game.story.found.contains(&memory));
        for &stop in stops.iter().rev().skip(1) {
            self.walk(stop, 0.5);
        }
        self.get_in();
    }

    /// take fuel from the pump, stopped in front of it
    #[track_caller]
    fn refuel(&mut self, index: i32) {
        assert!(self.drive(index as f32 * APART - 6.0));
        self.get_out();
        // the pump is useless without the can
        let stop = self.point(index, 7.2, -2.7);
        self.walk(stop, 0.4);
        self.use_thing(|action| matches!(action, Use::Pump(_)));
        assert!(self.game.can.is_none());
        self.use_thing(|action| matches!(action, Use::Can(_)));
        assert!(matches!(self.game.can, Some((_, false))));
        self.use_thing(|action| matches!(action, Use::Pump(_)));
        assert!(matches!(self.game.can, Some((_, true))));
        self.read();
        self.walk_to_car();
        self.game.update(&keys(&[KeyCode::KeyE]), DT);
        assert!(self.game.can.is_none());
        self.get_in();
    }

    /// get out and push what is in the road
    #[track_caller]
    fn open(&mut self, number: usize) {
        let z = self.game.barriers[number].z;
        assert!(self.drive(z - 16.0));
        self.get_out();
        let at = self.game.barriers[number].thing.at;
        self.walk(at, 1.5);
        for _ in 0..400 {
            if self.game.barriers[number].is_open() {
                break;
            }
            self.use_thing(|action| *action == Use::Move(number));
        }
        // it ends of moving, and what it says can be read
        for _ in 0..300 {
            self.game.update(&Input::default(), DT);
        }
        assert!(self.game.barriers[number].is_open());
        self.get_in();
    }

    /// ask for the key, take the photograph and wait until someone opens
    #[track_caller]
    fn motel(&mut self) {
        assert!(self.drive(3.0 * APART - 6.0));
        self.get_out();
        let stops = |list: &[(f32, f32)], bot: &Bot| -> Vec<Vec3> {
            list.iter().map(|&(x, z)| bot.point(3, x, z)).collect()
        };
        for stop in stops(&[(3.0, 5.5), (13.2, 5.5)], self) {
            self.walk(stop, 0.5);
        }
        // it is locked, and the photograph can't be reached
        self.use_thing(|action| *action == Use::Room);
        self.read();
        for stop in stops(&[(12.8, 10.5), (13.6, 10.6)], self) {
            self.walk(stop, 0.4);
        }
        self.use_thing(|action| *action == Use::Knock);
        self.use_thing(|action| *action == Use::Key);
        self.read();
        for stop in stops(&[(12.8, 10.0), (13.2, 5.5)], self) {
            self.walk(stop, 0.4);
        }
        self.use_thing(|action| *action == Use::Room);
        for stop in stops(&[(13.6, 5.5), (16.0, 5.5), (16.9, 5.1)], self) {
            self.walk(stop, 0.4);
        }
        self.use_thing(|action| *action == Use::Take(Memory::Photo));
        self.read();
        assert!(self.game.is_locked_in());
        let mut waited = 0.0;
        while self.game.is_locked_in() {
            self.game.update(&Input::default(), DT);
            waited += DT;
            assert!(waited < 25.0);
        }
        for stop in stops(&[(16.0, 5.5), (13.2, 5.5), (3.0, 5.5)], self) {
            self.walk(stop, 0.5);
        }
        self.get_in();
        for _ in 0..30 {
            self.game.update(&Input::default(), DT);
        }
        assert!(self.game.passenger.is_some());
    }

    /// drive the real road until the end, opening the eyes when they close
    #[track_caller]
    fn stay_awake(&mut self) {
        for _ in 0..12_000 {
            if self.game.story.ending.is_some() {
                return;
            }
            let Some(night) = &self.game.night else {
                panic!("it is still a dream")
            };
            if night.is_over() {
                self.game.camera.look = 2.8;
                self.game.update(&Input::default(), DT);
                continue;
            }
            let brake = night.prompt() == "S  BRAKE";
            let mut held = vec![if brake { KeyCode::KeyS } else { KeyCode::KeyW }];
            let tired = night.lids > 0.5;
            let car = &self.game.car;
            let ahead = car.position + 7.0;
            let wanted = (road_center(ahead) - car.offset).atan2(7.0) - car.heading;
            if wanted.abs() > 0.02 {
                let right = wanted > 0.0;
                held.push(if right { KeyCode::KeyD } else { KeyCode::KeyA });
            }
            if tired {
                held.push(KeyCode::KeyE);
            }
            self.game.update(&keys(&held), DT);
        }
        panic!("the night doesn't end");
    }

    /// play with the matches until the end
    fn play(&mut self, careful: bool) {
        for _ in 0..30_000 {
            let Some(table) = &self.game.table else {
                return;
            };
            if self.game.story.ending.is_some() {
                return;
            }
            let (lit, duds) = table.left();
            let him = careful && table.heard.unwrap_or(lit >= duds);
            let key = if careful && table.can_shake() {
                KeyCode::Space
            } else if him {
                KeyCode::KeyW
            } else {
                KeyCode::KeyS
            };
            self.game.update(&keys(&[key]), DT);
        }
        panic!("the game of matches never ends");
    }

    #[track_caller]
    fn sit(&mut self) {
        assert!(self.drive(5.0 * APART - 7.0));
        self.get_out();
        for (x, z) in [(2.2, -1.2), (4.4, -1.2)] {
            self.walk(self.point(5, x, z), 0.5);
        }
        self.use_thing(|action| *action == Use::Sit);
        assert!(self.game.table.is_some());
    }
}

#[test]
fn remembering_everything_wakes_you_up() {
    // it depends on luck, but some of these trips have to be won
    for seed in 1..20 {
        let mut bot = Bot::new(seed);
        // who steals the car has a test of its own
        bot.game.thief = alone::Thief::Seen;
        bot.get_in();
        bot.refuel(1);
        bot.visit(
            1,
            &[(3.0, -0.5), (12.6, 0.0), (17.2, 0.0), (18.2, 2.6)],
            Memory::Tape,
        );
        bot.visit(2, &[(3.0, 0.0), (5.1, 0.0)], Memory::Voice);
        bot.open(0);
        bot.motel();
        bot.refuel(4);
        bot.visit(
            4,
            &[
                (3.0, -3.7),
                (13.3, -3.7),
                (13.7, 0.0),
                (17.2, 0.0),
                (18.2, 2.6),
            ],
            Memory::Receipt,
        );
        bot.open(1);
        bot.sit();
        bot.play(true);
        if bot.game.story.ending == Some(Ending::Chair) {
            continue;
        }
        for (x, z) in [(4.4, -1.2), (2.2, -1.2)] {
            bot.walk(bot.point(5, x, z), 0.5);
        }
        bot.get_in();
        bot.visit(
            6,
            &[(3.0, 0.0), (11.0, 0.0), (13.4, 0.0), (15.0, 1.3)],
            Memory::Drawing,
        );
        assert!(bot.game.story.remembers_everything());
        bot.open(2);
        // nobody has answered, and that is also an answer
        assert_eq!(bot.game.asked.len(), 3);
        assert!(bot.drive(8.0 * APART - 7.0));
        bot.get_out();
        bot.walk(bot.point(8, 4.4, -1.4), 0.5);
        bot.use_thing(|action| *action == Use::Driver);
        bot.stay_awake();
        assert_eq!(bot.game.story.ending, Some(Ending::Awake));
        println!(
            "a trip without distractions: {} minutes",
            bot.game.time / 60.0
        );

        // and then there is another trip
        for _ in 0..1500 {
            bot.game.update(&Input::default(), DT);
        }
        bot.game.update(&keys(&[KeyCode::KeyE]), DT);
        assert_eq!((bot.game.trip, bot.game.story.ending), (1, None));
        assert!(bot.game.story.found.is_empty() && bot.game.seed != seed);
        return;
    }
    panic!("nobody wins at the toll");
}

#[test]
fn the_one_with_your_coat_walks_to_your_car_and_gets_in() {
    let mut bot = Bot::new(7);
    bot.free_road();
    bot.get_in();
    bot.sit();
    bot.game.lost = Some(LOST_SWAP);
    let mut last: Option<Vec3> = None;
    while bot.game.lost.unwrap() < LOST_SWAP + LOST_WALK - DT {
        bot.game.update(&Input::default(), DT);
        let toll = bot.game.places.iter().find(|p| p.kind == Kind::Toll);
        let (at, _) = toll.unwrap().asleep.unwrap();
        // never faster than someone who walks
        if let Some(before) = last.replace(at) {
            assert!((at - before).length() < 2.5 * DT, "{at:?} after {before:?}");
        }
    }
    let door = last.unwrap() - bot.game.car.at();
    assert!(door.length() < 1.5, "{door:?}");
    let mut light = false;
    while bot.game.lost.unwrap() < LOST_SWAP + LOST_IN {
        bot.game.update(&Input::default(), DT);
        light |= bot.game.car.roof_light().is_some();
    }
    assert!(light);
    // and he closes the door
    assert!(bot.game.car.roof_light().is_none());
}

#[test]
fn striking_every_match_for_yourself_ends_on_the_chair() {
    for seed in 1..20 {
        let mut bot = Bot::new(seed);
        bot.get_in();
        bot.free_road();
        bot.sit();
        bot.play(false);
        if bot.game.story.ending == Some(Ending::Chair) {
            // the next dream keeps what was found in this one
            bot.game.story.found = vec![Memory::Tape, Memory::Name];
            for _ in 0..1500 {
                bot.game.update(&Input::default(), DT);
            }
            bot.game.update(&keys(&[KeyCode::KeyE]), DT);
            assert_eq!(bot.game.story.found, [Memory::Tape, Memory::Name]);
            for _ in 0..500 {
                bot.game.update(&Input::default(), DT);
            }
            // and the toll knows you already
            bot.free_road();
            bot.game.story.found.push(Memory::Name);
            bot.get_in();
            assert!(bot.drive(5.0 * APART + 30.0));
            return;
        }
    }
    panic!("losing is impossible");
}

#[test]
fn the_toll_closes_the_road() {
    let mut bot = Bot::new(3);
    bot.free_road();
    bot.get_in();
    assert!(bot.drive(5.0 * APART - 30.0));
    assert!(!bot.drive(5.0 * APART + 30.0));
}

#[test]
fn arriving_without_knowing_makes_you_the_next_one() {
    let mut bot = Bot::new(5);
    bot.game.fuel_until = f32::INFINITY;
    bot.game.car.put(8.0 * APART - 60.0);
    let car = bot.game.car.at();
    (bot.game.player.position, bot.game.player.offset) = (car.z - 3.0, car.x);
    bot.game.update(&Input::default(), DT);
    bot.get_in();
    assert!(bot.drive(8.0 * APART - 7.0));
    bot.get_out();
    bot.walk(bot.point(8, 4.4, -1.4), 0.5);
    bot.use_thing(|action| *action == Use::Driver);
    assert_eq!(bot.game.story.ending, Some(Ending::Keeper));
}

#[test]
fn the_road_makes_you_stop() {
    // without fuel the car dies soon after the station
    let mut bot = Bot::new(9);
    bot.get_in();
    for _ in 0..6000 {
        bot.game.update(&keys(&[KeyCode::KeyW]), DT);
    }
    assert!(bot.game.car.position < 2.0 * APART);

    // passing by the phone takes you back until you answer
    let mut bot = Bot::new(9);
    bot.free_road();
    bot.game.story.found = vec![Memory::Tape];
    bot.get_in();
    bot.game.car.put(2.0 * APART - 60.0);
    for _ in 0..6 {
        bot.drive(2.0 * APART + 71.0);
        for _ in 0..60 {
            bot.game.update(&Input::default(), DT);
        }
        assert!(bot.game.car.position < 2.0 * APART);
    }
    bot.game.story.found.push(Memory::Voice);
    assert!(bot.drive(2.0 * APART + 90.0));

    // what is in the road can't be crossed
    bot.game.barriers = Barrier::all();
    bot.game.barriers[1].done_part = 1.0;
    let z = bot.game.barriers[0].z;
    assert!(!bot.drive(z + 5.0));
}

#[test]
fn a_car_can_go_around_the_fallen_tree_but_not_leave_it() {
    for side in [-6.0, 6.0] {
        let mut bot = Bot::new(4);
        bot.free_road();
        bot.game.barriers = Barrier::all();
        bot.game.barriers[1].done_part = 1.0;
        let z = bot.game.barriers[0].z;
        bot.get_in();
        bot.game.car.put(z - 24.0);
        assert!(bot.drive_beside(z + 10.0, side), "no room at {side}");
        assert_eq!(bot.game.shake, 0.0);
        // the third time the road gets tired
        for _ in 0..2 {
            bot.game.car.put(z + 21.5);
            for _ in 0..90 {
                bot.game.update(&keys(&[KeyCode::KeyW]), DT);
            }
            assert!(bot.game.car.position < z);
        }
        bot.game.car.put(z + 21.5);
        assert!(bot.drive(z + 40.0));
    }
}

#[test]
fn the_call_and_the_endings_can_be_hurried() {
    // seconds until the voice stops talking, with the key or without it
    let talk = |ending: bool, hurry: bool| {
        let mut bot = Bot::new(4);
        if ending {
            bot.game.finish(Ending::Keeper);
        } else {
            bot.game.on_phone = true;
            bot.game.story.take(Memory::Voice);
        }
        let held: &[KeyCode] = if hurry { &[KeyCode::KeyE] } else { &[] };
        let mut time = 0.0;
        while bot.game.story.is_talking() {
            bot.game.update(&keys(held), DT);
            time += DT;
        }
        time
    };
    for ending in [false, true] {
        assert!(talk(ending, true) < talk(ending, false) * 0.5);
    }
}

#[test]
fn nobody_leaves_in_the_middle_of_a_call() {
    let mut bot = Bot::new(4);
    bot.free_road();
    bot.game.story.found = vec![Memory::Tape];
    bot.get_in();
    bot.game.car.put(2.0 * APART - 20.0);
    assert!(bot.drive(2.0 * APART));
    bot.get_out();
    for (x, z) in [(3.0, 0.0), (5.1, 0.0)] {
        let at = bot.point(2, x, z);
        bot.walk(at, 0.5);
    }
    bot.use_thing(|action| *action == Use::Take(Memory::Voice));
    let start = bot.game.here();
    let mut frames = 0;
    while bot.game.on_phone {
        bot.game.update(&keys(&[KeyCode::KeyS, KeyCode::KeyE]), DT);
        frames += 1;
        assert!(frames < 60 * 30, "the call doesn't end");
        assert!((bot.game.here() - start).length() < 0.2 && !bot.game.player.is_driving());
    }
    assert!(frames > 10 * 30);
}

#[test]
fn a_television_goes_through_its_channels_and_dies() {
    let mut bot = Bot::new(4);
    bot.game.touch_television(5);
    bot.game.touch_television(5);
    assert!(bot.game.channel(5) == Channel::You && bot.game.behind.is_some());
    // turn around
    bot.game.camera.look += std::f32::consts::PI;
    for _ in 0..60 {
        bot.game.watch_behind(DT);
    }
    assert!(bot.game.behind.is_none());
    bot.game.touch_television(5);
    bot.game.touch_television(5);
    assert_eq!(bot.game.channel(5), Channel::Off);
    assert_eq!(bot.game.channel(6), Channel::Noise);
}

#[test]
fn the_bed_of_the_road_is_also_an_ending() {
    let mut bot = Bot::new(8);
    bot.free_road();
    bot.game.barriers = Barrier::all();
    bot.game.barriers[0].done_part = 1.0;
    let z = bot.game.barriers[1].z;
    bot.get_in();
    bot.game.car.put(z - 30.0);
    bot.open(1);
    bot.get_out();
    // it is as solid there as it was in the road
    let bed = bot.game.bed.at;
    for wall in bot.game.barriers[1].walls().to_vec() {
        let (x, z) = wall.center();
        assert!((x - bed.x).hypot(z - bed.z) < 2.6);
        assert!((x - road_center(z)).abs() > 2.3);
    }
    bot.walk(vec3(bed.x, 0.0, bed.z - 1.4), 0.6);
    bot.use_thing(|action| *action == Use::Lie);
    assert_eq!(bot.game.story.ending, Some(Ending::Bed));
    assert_eq!(bot.game.dreams(), [Ending::Bed]);
}

#[test]
fn the_car_you_find_crashed_is_the_next_one_you_drive() {
    let mut bot = Bot::new(8);
    let sound = bot.game.sound.clone();
    bot.game = Game::new(WIDTH, HEIGHT, 8, sound, vec![Ending::Keeper]);
    for _ in 0..500 {
        bot.game.update(&Input::default(), DT);
    }
    bot.free_road();
    bot.get_in();
    bot.game.car.put(8.0 * APART - 60.0);
    for _ in 0..900 {
        bot.game.update(&keys(&[KeyCode::KeyW]), DT);
    }
    assert_eq!(bot.game.story.ending, Some(Ending::Crash));
    let tree = Place::new(8, &[], None).tree();
    let car = bot.game.car.at();
    assert!((car.x - tree.x).hypot(car.z - tree.z) < 3.5);
}

#[test]
fn groups_of_people_keep_you_away() {
    let mut bot = Bot::new(5);
    bot.game.fuel_until = f32::INFINITY;
    bot.game.car.put(7.0 * APART - 20.0);
    let car = bot.game.car.at();
    (bot.game.player.position, bot.game.player.offset) = (car.z, car.x - 1.5);
    bot.game.player.update(
        &keys(&[KeyCode::KeyE]),
        &mut bot.game.car,
        &mut bot.game.camera,
        DT,
    );
    assert!(bot.game.player.is_driving());
    bot.game.update(&Input::default(), DT);

    // the door doesn't open
    bot.game.update(&keys(&[KeyCode::KeyE]), DT);
    assert!(bot.game.player.is_driving() && bot.game.story.is_talking());

    // and walking there from far away is impossible
    let start = bot.point(7, 0.0, -60.0);
    bot.game.player = Player::new(start.x, start.z);
    let (center, _) = bot.game.crowd().unwrap();
    let mut closest = f32::MAX;
    let mut retreated = false;
    for _ in 0..4000 {
        if !bot.game.player.is_retreating() {
            bot.look_at(center);
        }
        let input = keys(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
        bot.game.update(&input, DT);
        retreated |= bot.game.player.is_retreating();
        closest = closest.min(bot.game.crowd().unwrap().1);
    }
    assert!(retreated && closest > TOO_CLOSE - 1.5, "{closest}");
}

#[test]
fn nothing_can_be_crossed_on_foot() {
    let mut bot = Bot::new(6);
    let mut checked = 0;
    for index in 1..70 {
        let z = index as f32 * 65.0;
        bot.game.player = Player::new(road_center(z), z);
        bot.game.build_world();
        let walls: Vec<_> = bot
            .game
            .sights
            .near
            .iter()
            .flat_map(|s| s.walls.clone())
            .collect();
        for wall in walls {
            // drop someone on each of them and see that they are moved away
            let (mut x, mut z) = wall.center();
            assert!(walls::stay_out(&[wall], &mut x, &mut z, player::RADIUS));
            (bot.game.player.offset, bot.game.player.position) = wall.center();
            bot.game.collide();
            let here = bot.game.here();
            let (x, z) = wall.center();
            assert!((here.x - x).hypot(here.z - z) > player::RADIUS);
            checked += 1;
        }
    }
    assert!(checked > 60, "{checked}");
}

/// in the places the shoes and the wheels are on the floor, not inside it
#[test]
fn nobody_sinks_in_the_floor() {
    let mut bot = Bot::new(4);
    bot.free_road();
    for (index, x) in [(1, 6.5), (1, 18.0), (3, 9.0), (5, 5.0), (0, 7.0)] {
        let at = bot.point(index, x, 0.0);
        bot.game.player.put(at.x, at.z);
        for _ in 0..40 {
            bot.game.build_world();
            bot.game.find_floor(DT);
        }
        let place = Place::new(index, &[], None);
        let floor = place.floor_at(at.x, at.z).unwrap();
        let eyes = bot.game.view().eye.y;
        assert!((eyes - floor - player::EYE_HEIGHT).abs() < 0.03, "{index}");
    }
    let mut car = Car::new(None);
    car.put(APART);
    car.offset = bot.point(1, 6.5, 0.0).x;
    for _ in 0..200 {
        let place = Place::new(1, &[], None);
        let [front, back] = car
            .axles()
            .map(|(x, z)| place.floor_at(x, z).unwrap() - ground::ground_height(x, z));
        car.step_on(front, back);
        car.update(&Input::default(), DT);
    }
    let floor = Place::new(1, &[], None).floor_at(car.offset, car.position);
    assert!((car.at().y - floor.unwrap()).abs() < 0.02);
}

#[test]
fn nobody_walks_on_the_water() {
    let mut walked = 0;
    for seed in 1..6 {
        let mut bot = Bot::new(seed);
        bot.free_road();
        for i in 0..8 {
            let z = 1300.0 + i as f32 * 55.0;
            bot.game.car.put(z);
            bot.game.player.put(road_center(z) + 3.0, z);
            for _ in 0..500 {
                bot.game.camera.look = if i % 2 == 0 { 1.57 } else { -1.57 };
                bot.game.update(&keys(&[KeyCode::KeyW]), DT);
                let here = bot.game.here();
                let boards = bot.game.sights.near.iter().filter_map(|s| s.boards);
                let dry = boards.map(|b| b.0).any(|wall| wall.has(here.x, here.z));
                assert!(dry || !ground::is_deep(here.x, here.z), "{here:?}");
            }
            let here = bot.game.here();
            walked += ((here.x - road_center(here.z)).abs() < 20.0) as i32;
        }
    }
    // it does stop you
    assert!(walked > 3, "{walked}");
}

/// they were once built with the seed of the trip before
#[test]
fn what_blocks_the_road_is_on_the_road() {
    crate::random::set_seed(99);
    let game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
    for barrier in &game.barriers {
        let gap = barrier.thing.at.x - road_center(barrier.z);
        assert!(gap.abs() < 0.01, "{gap}");
    }
}

#[test]
fn the_bed_can_be_pushed_from_any_side() {
    for (x, z) in [(0.0, -2.2), (0.0, 2.3), (-1.9, 0.0), (2.6, 0.0)] {
        let mut bot = Bot::new(4);
        bot.free_road();
        bot.game.barriers = Barrier::all();
        let bed = bot.game.barriers[1].thing.at;
        bot.game.car.put(bed.z - 12.0);
        bot.game.player.put(bed.x + x, bed.z + z);
        bot.look_at(bed);
        bot.game.camera.pitch = 0.0;
        for _ in 0..900 {
            if bot.game.barriers[1].is_open() {
                break;
            }
            bot.game.update(&keys(&[KeyCode::KeyE]), DT);
            let bed = bot.game.barriers[1].closest(bot.game.here());
            bot.look_at(bed);
            bot.game.camera.pitch = 0.0;
        }
        assert!(bot.game.barriers[1].is_open(), "{x} {z}");
    }
}

#[test]
fn who_sleeps_on_the_bench_leaves_when_you_look_away() {
    let mut bot = Bot::new(4);
    bot.game.dreams = vec![Ending::Back];
    bot.game.places.clear();
    let stand = bot.point(0, 5.0, 0.0);
    bot.game.player.put(stand.x, stand.z);
    bot.game.update(&Input::default(), DT);
    let bench = bot.game.places[0].bench();
    let is_there = |bot: &Bot| bot.game.places[0].asleep.is_some();
    for _ in 0..60 {
        bot.look_at(bench);
        bot.game.update(&Input::default(), DT);
    }
    assert!(is_there(&bot));
    bot.game.camera.look += 3.0;
    bot.game.update(&Input::default(), DT);
    assert!(!is_there(&bot));
    // and it doesn't come back with the place
    bot.game.places.clear();
    bot.game.update(&Input::default(), DT);
    assert!(!is_there(&bot));
}

/// they come while you look at the road, and they are quiet while you look at them
#[test]
fn someone_moves_when_you_do_not_look() {
    use crate::sights::Kind;
    let mut bot = Bot::new(4);
    bot.free_road();
    let z = crate::sights::home(Kind::Mannequins).unwrap();
    let z = bot.game.sights.ask(Kind::Mannequins, z);
    bot.game.car.put(z - 14.0);
    bot.game.player.put(road_center(z), z);
    bot.game.build_world();
    let sight = |bot: &Bot| {
        let near = &bot.game.sights.near;
        near.iter().position(|s| s.at.z == z).unwrap()
    };
    let closest = |bot: &Bot| {
        let here = bot.game.here();
        let walls = &bot.game.sights.near[sight(bot)].walls;
        let far = |(x, z): (f32, f32)| (x - here.x).hypot(z - here.z);
        walls.iter().map(|w| far(w.center())).fold(99.0, f32::min)
    };
    let at = bot.game.sights.near[sight(&bot)].at;
    let before = closest(&bot);
    for _ in 0..90 {
        bot.look_at(at);
        bot.game.update(&Input::default(), DT);
    }
    assert!((closest(&bot) - before).abs() < 0.01);
    bot.game.camera.look += 3.1;
    for _ in 0..600 {
        bot.game.update(&Input::default(), DT);
    }
    // very close, but they never touch you
    let after = closest(&bot);
    assert!((1.2..2.0).contains(&after), "{after}");
}

/// it stops in your hands, and it goes on when you look at something else
#[test]
fn the_cradle_waits_until_you_look_away() {
    use crate::sights::Kind;
    let mut bot = Bot::new(4);
    bot.free_road();
    let z = crate::sights::home(Kind::Cradle).unwrap();
    let z = bot.game.sights.ask(Kind::Cradle, z);
    bot.game.car.put(z - 14.0);
    bot.game.player.put(road_center(z), z);
    bot.game.build_world();
    let mut near = bot.game.sights.near.iter();
    let at = near.find(|s| s.at.z == z).unwrap().at;
    let side = (road_center(z) - at.x).signum();
    bot.game.player.put(at.x + side * 1.5, z);
    bot.look_at(at + vec3(0.0, 0.8, 0.0));
    let view = bot.game.view();
    let picture = |bot: &Bot, time: f32| {
        let mut screen = crate::triangles::Screen::new(WIDTH, HEIGHT, 200.0);
        bot.game.sights.draw(&mut screen, &view, time);
        screen.closeness
    };
    let rocks = |bot: &Bot| picture(bot, 10.0) != picture(bot, 10.8);
    assert!(rocks(&bot));
    bot.use_thing(|action| matches!(action, Use::Hold(_)));
    for _ in 0..90 {
        bot.game.update(&Input::default(), DT);
    }
    assert!(!rocks(&bot));
    bot.game.camera.look += 3.1;
    bot.game.update(&Input::default(), DT);
    assert!(rocks(&bot));
}

/// the child waits for an answer, and the honest ones are not asked again
#[test]
fn they_ask_from_the_back_seat() {
    let mut bot = Bot::new(4);
    bot.get_in();
    bot.free_road();
    for (z, key, honest) in [
        (1780.0, KeyCode::Digit2, true),
        (2120.0, KeyCode::Digit1, false),
    ] {
        bot.game.car.put(z);
        bot.drive(z + 45.0);
        let question = *bot.game.asked.last().unwrap();
        assert!(bot.game.story.is_asking());
        // stop, nobody holds the wheel while it is read
        bot.game.car.speed = 0.0;
        for _ in 0..150 {
            bot.game.update(&Input::default(), DT);
        }
        assert_eq!(bot.game.story.question(), Some(question));
        bot.game.update(&keys(&[key]), DT);
        assert!(!bot.game.story.is_asking());
        assert_eq!(bot.game.story.was_honest(question), honest);
    }
    bot.game.asked.clear();
    let mut twice = |z: f32| {
        bot.game.car.put(z);
        for _ in 0..200 {
            bot.game.update(&Input::default(), DT);
        }
        bot.drive(z + 70.0);
        bot.game.asked.len()
    };
    assert_eq!((twice(1780.0), twice(2120.0)), (0, 1));
}

/// falling asleep takes you back a bit, and the truth wakes you up once
#[test]
fn the_real_road_forgives() {
    let mut bot = Bot::new(4);
    bot.free_road();
    bot.game.begin_night();
    let start = bot.game.car.position;
    let mut asleep = |frames: i32| {
        let mut last = bot.game.car.position;
        let mut back = 0;
        for _ in 0..frames {
            bot.game.update(&Input::default(), DT);
            back += (bot.game.car.position < last) as i32;
            last = bot.game.car.position;
        }
        back
    };
    assert!(asleep(1200) >= 2);
    assert!(bot.game.car.position >= start - 1.0);
    assert!(bot.game.story.ending.is_none());
    bot.stay_awake();

    // nobody needs to press anything the first time
    let mut bot = Bot::new(4);
    bot.game.story.answers = vec![(Question::Call, true)];
    bot.game.begin_night();
    for _ in 0..2000 {
        let lids = bot.game.night.as_ref().unwrap().lids;
        bot.game.update(&Input::default(), DT);
        if lids > 0.8 && bot.game.night.as_ref().unwrap().lids == 0.0 {
            return;
        }
    }
    panic!("nobody said anything");
}

#[test]
fn what_you_find_is_put_away_before_the_next_thing() {
    let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
    for memory in [
        Memory::Tape,
        Memory::Photo,
        Memory::Receipt,
        Memory::Drawing,
    ] {
        game.use_thing(Use::Take(memory), Vec3::default());
        assert!(game.is_showing(), "{memory:?}");
        game.use_thing(Use::Look(&["something else."]), Vec3::default());
        assert!(!game.is_showing(), "{memory:?}");
    }
}

/// the tape says something in each part of the trip, and never twice in the same one
#[test]
fn the_tape_talks() {
    let mut bot = Bot::new(4);
    bot.free_road();
    bot.get_in();
    bot.game.car.put(560.0);
    bot.game.play_side(1);
    let (mut lines, mut last) = (0, String::new());
    while bot.game.car.position < 1200.0 {
        let next = bot.game.car.position + 3.0;
        assert!(bot.drive(next));
        let now = bot.game.story.line().map(|line| line.0);
        let now = now
            .filter(|line| line.starts_with('\''))
            .unwrap_or_default();
        lines += (last.is_empty() && !now.is_empty()) as i32;
        last = now;
    }
    assert_eq!(lines, 2);
}

/// a side ends on its own, and then the night has its music again
#[test]
fn the_tape_ends() {
    let mut bot = Bot::new(4);
    bot.game.story.found = vec![Memory::Tape];
    for side in [1, 2, 1] {
        bot.game.touch_radio();
        assert_eq!(bot.game.cassette, side);
        for _ in 0..60 {
            bot.game.turn_cassette(1.0);
        }
        assert_eq!(bot.game.cassette, side);
        for _ in 0..60 {
            bot.game.turn_cassette(1.0);
        }
        assert_eq!((bot.game.cassette, bot.game.car.display), (0, "FM 4.12"));
    }
}

/// what blocks the road ends out of it, but next to it
#[test]
fn what_you_push_stays_next_to_the_road() {
    for mut barrier in Barrier::all().into_iter().filter(|one| one.heavy) {
        barrier.push(1.0);
        for _ in 0..600 {
            barrier.update(DT);
        }
        for wall in barrier.walls() {
            let (x, z) = wall.center();
            let side = x - road_center(z);
            assert!((2.3..5.2).contains(&side), "{side} at {}", z - barrier.z);
        }
    }
}

/// the flowers take you back if you let them, and opening your eyes is enough to pass
#[test]
fn the_flowers_make_you_sleep() {
    let mut bot = Bot::new(4);
    bot.free_road();
    bot.get_in();
    bot.game.car.put(3420.0);
    let mut farthest = 0f32;
    for _ in 0..700 {
        bot.game.update(&keys(&[KeyCode::KeyW]), DT);
        farthest = farthest.max(bot.game.car.position);
    }
    assert!(farthest < 3560.0, "{farthest}");
    bot.game.car.put(3420.0);
    assert!(bot.drive(3920.0));
    for _ in 0..60 {
        bot.game.update(&Input::default(), DT);
    }
    assert_eq!(bot.game.sleepy, 0.0);
}

/// standing still in the snow ends the dream, but walking or going inside doesn't
#[test]
fn the_snow_and_the_flowers_want_you_to_stay() {
    let mut bot = Bot::new(4);
    bot.free_road();
    let z = 1860.0;
    bot.game.car.put(z);
    bot.game.player.put(road_center(z) + 3.0, z);
    let wait = |bot: &mut Bot, seconds: f32, held: &[KeyCode]| {
        for _ in 0..(seconds / DT) as i32 {
            if bot.game.story.ending.is_none() {
                bot.game.update(&keys(held), DT);
            }
        }
        bot.game.story.ending
    };
    for _ in 0..4 {
        assert_eq!(wait(&mut bot, 30.0, &[]), None);
        assert_eq!(wait(&mut bot, 1.0, &[KeyCode::KeyW]), None);
    }
    // the cold doesn't cut what you are reading
    let line = "a memory that is long enough to need more than twelve seconds. ".repeat(4);
    bot.game.story.tell(&[&line]);
    assert_eq!(wait(&mut bot, 12.5, &[]), None);
    assert!(bot.game.story.is_reading());
    assert_eq!(wait(&mut bot, 80.0, &[]), Some(Ending::Snow));

    let mut bot = Bot::new(4);
    bot.free_road();
    bot.get_in();
    bot.game.car.put(3420.0);
    assert_eq!(wait(&mut bot, 90.0, &[KeyCode::KeyW]), Some(Ending::Garden));
}

/// four lies empty the back seat, but silence is not a lie
#[test]
fn who_lies_drives_alone() {
    let trip = |key: Option<KeyCode>| {
        let mut bot = Bot::new(4);
        bot.get_in();
        bot.free_road();
        for z in [1780.0, 2120.0, 2780.0, 3550.0] {
            bot.game.car.put(z);
            bot.drive(z + 45.0);
            assert!(bot.game.story.is_asking());
            bot.game.car.speed = 0.0;
            for _ in 0..150 {
                bot.game.update(&Input::default(), DT);
            }
            bot.game.update(&keys(key.as_slice()), DT);
            // the last word, or the end of their patience
            for _ in 0..1000 {
                bot.game.update(&Input::default(), DT);
            }
        }
        bot.game.story.ending
    };
    assert_eq!(trip(Some(KeyCode::Digit1)), Some(Ending::Seat));
    assert_eq!(trip(Some(KeyCode::Digit2)), None);
    assert_eq!(trip(None), None);
}

/// the water has to be looked at three times, and it says so before
#[test]
fn someone_waits_under_the_pier() {
    // every pier can be reached from the road
    for i in 0..12 {
        let mut bot = Bot::new(4 + i % 3);
        bot.free_road();
        let near = 1290.0 + (i / 3) as f32 * 100.0;
        let z = bot.game.sights.ask(crate::sights::Kind::Pier, near);
        bot.game.car.put(z - 9.0);
        bot.game.player.put(road_center(z), z);
        bot.game.build_world();
        // there can be another one further away
        let mut things = bot.game.sights.near.iter().flat_map(|sight| &sight.things);
        let this = |thing: &&Thing| thing.action == Use::Lean && (thing.at.z - z).abs() < 5.0;
        let at = things.find(this).unwrap().at;
        bot.walk(at, 1.3);
        for _ in 0..3 {
            assert_eq!(bot.game.story.ending, None);
            bot.use_thing(|action| *action == Use::Lean);
            bot.read();
        }
        assert_eq!(bot.game.story.ending, Some(Ending::Water));
    }
}

/// the names come in order, one in each place
#[test]
fn every_place_is_a_chapter() {
    let mut bot = Bot::new(4);
    let mut seen = Vec::new();
    bot.free_road();
    bot.get_in();
    for index in 0..9 {
        bot.game.car.put(index as f32 * APART - 60.0);
        for _ in 0..60 {
            bot.game.update(&Input::default(), DT);
        }
        seen.push(bot.game.chapter.0);
    }
    assert_eq!(seen, (0..9).collect::<Vec<_>>());
}

/// the radar needs the screwdriver, and then your car
#[test]
fn a_piece_goes_from_a_broken_car_to_yours() {
    let mut bot = Bot::new(4);
    bot.free_road();
    let stop = |bot: &mut Bot| {
        let z = crate::sights::home(crate::sights::Kind::Broken).unwrap() + 66.0;
        bot.game.car.put(z - 8.0);
        bot.game.player.put(road_center(z), z);
        bot.game.build_world();
        let radar = Use::Part(Part::Radar);
        let at = bot.game.things().find(|t| t.action == radar).unwrap().at;
        let road = road_center(at.z);
        bot.game
            .player
            .put(at.x + (road - at.x).signum() * 1.3, at.z);
        bot.use_thing(|action| *action == radar);
    };
    stop(&mut bot);
    assert!(!bot.game.has(Part::Radar));

    let inside = bot.point(1, 16.2, 2.4);
    bot.game.player.put(inside.x, inside.z);
    bot.game.car.put(APART - 9.0);
    bot.game.build_world();
    bot.use_thing(|action| *action == Use::Part(Part::Screwdriver));
    stop(&mut bot);
    assert!(bot.game.has(Part::Radar) && bot.game.car.radar.is_none());
    let left = bot
        .game
        .things()
        .filter(|t| matches!(t.action, Use::Part(_)));
    assert_eq!(left.count(), 0);

    bot.get_in();
    bot.read();
    for _ in 0..200 {
        bot.game.update(&Input::default(), DT);
    }
    assert!(!bot.game.car.radar.as_ref().unwrap().is_empty());
}

/// the toll is closed for the legs too
#[test]
fn nobody_walks_past_what_closes_the_road() {
    let mut bot = Bot::new(4);
    bot.free_road();
    bot.game.car.put(5.0 * APART - 12.0);
    let start = bot.point(5, -7.0, -4.0);
    bot.game.player.put(start.x, start.z);
    let mut farthest: f32 = 0.0;
    for _ in 0..2000 {
        bot.game.camera.look = 0.0;
        bot.game.update(&keys(&[KeyCode::KeyW]), DT);
        farthest = farthest.max(bot.game.here().z - start.z);
    }
    assert!((8.0..16.0).contains(&farthest), "{farthest}");
}

#[test]
fn the_door_stays_closed_next_to_the_bathers_and_the_giants() {
    use crate::sights::{Kind, home};
    for kind in [Kind::Bathers, Kind::Giant] {
        let mut bot = Bot::new(7);
        bot.free_road();
        let z = bot.game.sights.ask(kind, home(kind).unwrap());
        bot.get_in();
        bot.game.car.put(z - 20.0);
        bot.game.update(&Input::default(), DT);
        bot.game.update(&keys(&[KeyCode::KeyE]), DT);
        assert!(bot.game.player.is_driving(), "{kind:?}");
    }
}

/// leave the car alone in the place where they want it, and look at it or not
#[test]
fn someone_takes_the_car_if_nobody_looks() {
    use super::alone::Thief;
    for looks in [false, true] {
        let mut bot = Bot::new(4);
        bot.free_road();
        let index = bot.game.thief_place();
        bot.game.car.put(index as f32 * APART - 14.0);
        let stand = bot.point(index, 3.0, 4.0);
        bot.game.player.put(stand.x, stand.z);
        for _ in 0..60 * 30 {
            let tried = matches!(bot.game.thief, Thief::Trying(time) if time > 2.0);
            if looks && tried {
                let car = bot.game.car.at();
                bot.look_at(car);
            } else {
                bot.game.camera.look = 0.0;
            }
            bot.game.update(&Input::default(), DT);
        }
        let ending = bot.game.story.ending;
        assert_eq!(ending == Some(Ending::Stolen), !looks, "{ending:?}");
        assert_eq!(bot.game.thief == Thief::Seen, looks);
    }
}

/// walking out of the first place in any direction ends somewhere
#[test]
fn nobody_can_walk_out_of_the_start() {
    for (name, look) in [
        ("right", 1.0),
        ("left", -1.0),
        ("ahead", 0.0),
        ("back", 2.0),
    ] {
        let mut bot = Bot::new(4);
        let look = look * std::f32::consts::FRAC_PI_2;
        // out of the shelter
        bot.game.player.offset = road_center(6.0) + look.sin() * 4.0;
        bot.game.player.position = 6.0;
        let mut farthest: f32 = 0.0;
        for _ in 0..4000 {
            bot.game.camera.look = look;
            let input = keys(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
            bot.game.update(&input, DT);
            farthest = farthest.max(bot.game.here().z.abs());
        }
        if look.abs() == std::f32::consts::FRAC_PI_2 {
            assert_eq!(bot.game.story.ending, Some(Ending::Field), "{name}");
        } else {
            assert!(farthest < super::alone::TOO_FAR + 5.0, "{name} {farthest}");
        }
    }
}

#[test]
fn leaving_the_road_or_going_back_ends_too() {
    let mut bot = Bot::new(4);
    // far from any place, straight to one side
    bot.game.player.position = 60.0;
    bot.game.player.offset = road_center(60.0) + 20.0;
    for _ in 0..3000 {
        bot.game.camera.look = std::f32::consts::FRAC_PI_2;
        let input = keys(&[KeyCode::KeyW, KeyCode::ShiftLeft]);
        bot.game.update(&input, DT);
    }
    assert_eq!(bot.game.story.ending, Some(Ending::Field));

    let mut bot = Bot::new(4);
    let stop = bot.point(-1, 5.6, 0.4);
    (bot.game.player.position, bot.game.player.offset) = (stop.z, stop.x);
    bot.game.update(&Input::default(), DT);
    bot.walk(bot.point(-1, 6.4, 0.3), 0.3);
    bot.use_thing(|action| *action == Use::Sleeper);
    assert_eq!(bot.game.story.ending, Some(Ending::Back));
}

/// press everything at random, nothing should break
#[test]
fn a_cat_walks_on_the_keyboard() {
    let all = [
        KeyCode::KeyW,
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::Space,
        KeyCode::ShiftLeft,
        KeyCode::Digit1,
        KeyCode::Digit2,
    ];
    let play = |seed: u32| {
        let mut pixels = vec![0; WIDTH * HEIGHT];
        let mut game = Game::new(WIDTH, HEIGHT, seed, Shared::new(seed), Vec::new());
        // start all along the trip, and also behind the beginning
        let z = seed as f32 * 230.0 - 700.0;
        game.car.put(z);
        (game.player.position, game.player.offset) = (z - 3.0, road_center(z));
        let mut held = Vec::new();
        for i in 0..3000 {
            let random = |salt| salted(i, salt + seed as i32 * 100);
            if i % 25 == 0 {
                held = all.to_vec();
                held.retain(|key| random(200 + *key as i32) < 0.45);
            }
            let mut input = keys(&held);
            input.mouse_x = (random(1) - 0.5) * 300.0;
            input.mouse_y = (random(2) - 0.5) * 300.0;
            // half of the cats find the menu, and anything can happen in the middle of anything
            if seed % 2 == 1 && i % 150 == 149 {
                game.make_any(random(3));
            }
            game.update(&input, 0.05);
            if i % 50 == 0 {
                game.draw(&mut pixels);
            }
            let view = game.view();
            assert!((view.eye.x + view.eye.y + view.eye.z).is_finite());
            let above = view.eye.y - ground::ground_height(view.eye.x, view.eye.z);
            // the bed of the last ending goes up to the sky
            let flies = game.story.ending == Some(Ending::Bed);
            assert!(
                flies || (0.2..3.5).contains(&above),
                "trip {seed}, frame {i}: eyes at {above}"
            );
            let here = game.here();
            let (mut x, mut z) = (here.x, here.z);
            for place in &game.places {
                place.stay_out(&mut x, &mut z, 0.1);
            }
            let inside = (x - here.x).hypot(z - here.z);
            assert!(
                inside < 0.4,
                "trip {seed}, frame {i}: inside a wall: {inside} at {here:?} driving {} room {} ending {:?}",
                game.player.is_driving(),
                matches!(game.room, Room::Shut(_)),
                game.story.ending
            );
        }
    };
    // some trips at the same time, each thread has its own seed
    std::thread::scope(|scope| {
        for first in 0..6 {
            scope.spawn(move || (first..24).step_by(6).for_each(play));
        }
    });
}

#[test]
fn the_settings_are_drawn_only_when_they_change() {
    let mut game = Bot::new(7).game;
    // true if the frame has touched the picture
    let mut draws = |input: Input| {
        let mut pixels = vec![1; WIDTH * HEIGHT];
        game.frame(&mut pixels, &input, DT);
        pixels.iter().any(|&pixel| pixel != 1)
    };
    let press = |key| keys(&[key]);
    assert!(draws(press(KeyCode::Escape)));
    assert!(!draws(Input::default()));
    assert!(draws(press(KeyCode::ArrowDown)));
    assert!(!draws(Input::default()));
    assert!(draws(press(KeyCode::Escape)) && draws(Input::default()));
}

#[test]
fn everything_you_have_can_be_read() {
    let mut game = Bot::new(7).game;
    let mut pixels = vec![0; WIDTH * HEIGHT];
    game.parts = Part::ALL.map(|part| (part, true)).to_vec();
    game.story.found = Memory::ALL.to_vec();
    game.story.answers = Question::ALL.map(|question| (question, true)).to_vec();
    for spanish in [false, true] {
        game.settings.spanish = spanish;
        // nothing moves until it is closed
        let time = game.time;
        press(&mut game, KeyCode::Tab);
        let count = Part::ALL.len() + MEMORIES + Question::ALL.len();
        for at in 0..count {
            assert_eq!(game.pocket.as_ref().unwrap().at, at);
            game.draw(&mut pixels);
            press(&mut game, KeyCode::KeyS);
        }
        // the call doesn't fit in one page, after the last one it starts again
        for _ in 0..4 {
            press(&mut game, KeyCode::KeyS);
        }
        press(&mut game, KeyCode::KeyE);
        assert_eq!(game.pocket.as_ref().unwrap().page, 1);
        press(&mut game, KeyCode::KeyW);
        let pocket = game.pocket.as_ref().unwrap();
        assert_eq!((pocket.at, pocket.page, game.time), (3, 0, time));
        // it closes, and that is all the key does
        press(&mut game, KeyCode::Escape);
        assert!(game.pocket.is_none() && !game.is_paused());
    }
    game.story.ending = Some(Ending::Snow);
    press(&mut game, KeyCode::Tab);
    assert!(game.pocket.is_none());
}

#[test]
fn escape_stops_the_dream_and_keeps_what_you_choose() {
    let mut bot = Bot::new(7);
    let mut pixels = vec![0; WIDTH * HEIGHT];
    bot.game.update(&keys(&[KeyCode::Escape]), DT);
    let (time, look) = (bot.game.time, bot.game.camera.look);
    let mut turn = keys(&[KeyCode::KeyA]);
    turn.mouse_x = 100.0;
    for _ in 0..30 {
        bot.game.update(&turn, DT);
    }
    assert_eq!((bot.game.time, bot.game.camera.look), (time, look));
    assert_eq!(bot.game.settings.volume, 0);
    assert_eq!(bot.game.sound.volume.get(), 0.0);
    bot.game.draw(&mut pixels);

    // the mouse, up to the top
    for _ in 0..4 {
        bot.game.update(&keys(&[KeyCode::ArrowDown]), DT);
    }
    for _ in 0..30 {
        bot.game.update(&keys(&[KeyCode::ArrowRight]), DT);
    }
    bot.game.update(&keys(&[KeyCode::Escape]), DT);
    assert!(!bot.game.is_paused() && bot.game.time > time);
    bot.game.update(
        &Input {
            mouse_x: 100.0,
            ..Input::default()
        },
        DT,
    );
    let turned = bot.game.camera.look - look;
    assert!((turned - 0.4).abs() < 0.001, "{turned}");

    // going to another window opens it, and the last line closes the game
    let away = Input {
        away: true,
        ..Input::default()
    };
    bot.game.update(&away, DT);
    bot.game.update(&away, DT);
    assert!(bot.game.next() == Next::Wait);
    bot.game.update(&keys(&[KeyCode::KeyE]), DT);
    assert!(bot.game.next() == Next::Wait);
    bot.game.update(&keys(&[KeyCode::ArrowUp]), DT);
    bot.game.update(&keys(&[KeyCode::KeyE]), DT);
    assert!(bot.game.next() == Next::Leave);
    bot.game.update(&keys(&[KeyCode::Escape]), DT);

    // another dream doesn't change it
    let chosen = bot.game.settings;
    bot.game.again();
    assert_eq!(bot.game.settings, chosen);
}

#[test]
fn the_radio_corrects_itself_with_what_you_remember() {
    let mut bot = Bot::new(7);
    bot.get_in();
    // everything that is said while driving to a point
    let listen = |bot: &mut Bot, meters: f32| {
        let mut said = String::new();
        let from = bot.game.car.position;
        while bot.game.car.position < from + meters {
            bot.drive(bot.game.car.position + 0.2);
            if let Some((line, length)) = bot.game.story.line()
                && line.len() == length
                && !said.contains(&line)
            {
                said += &line;
            }
        }
        said
    };
    let first = listen(&mut bot, 440.0);
    assert!(first.contains("a grey car has left the road at 4:12"));
    assert!(first.contains("ten minutes left"), "{first}");
    bot.game.story.found.push(Memory::Drawing);
    assert!(listen(&mut bot, 80.0).contains("a yellow window"));
    assert!(!listen(&mut bot, 80.0).contains("a correction"));

    // in the next dream it knows how the last one ended, and what you still remember
    bot.game.dreams = vec![Ending::Bed];
    bot.game.again();
    for _ in 0..500 {
        bot.game.update(&Input::default(), DT);
    }
    bot.get_in();
    let next = listen(&mut bot, 200.0);
    assert!(next.contains("there is a bed in the road"));
    assert!(!next.contains("a correction") && !next.contains("grey"));
}

#[test]
fn the_whisper_only_promises_what_can_be_done() {
    let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
    let mut heard = Vec::new();
    // following it always takes you to a new one, until there are none
    while game.dreamed() < Ending::ALL.len() {
        let whisper = game.whisper();
        assert!(!heard.contains(&whisper), "{whisper}");
        heard.push(whisper);
        let ending = Ending::ALL
            .into_iter()
            .find(|&one| news::hint(one) == whisper);
        game.dreams.push(ending.unwrap());
    }
    assert!(!heard.contains(&game.whisper()));

    // your name opens the toll forever, or until you wake up
    game.story.found.push(Memory::Name);
    game.dreams = Ending::ALL
        .into_iter()
        .filter(|&one| one != Ending::Chair)
        .collect();
    assert_ne!(game.whisper(), news::hint(Ending::Chair));
    game.dreams.push(Ending::Awake);
    assert_eq!(game.whisper(), news::hint(Ending::Chair));
}

#[test]
fn only_a_shop_brings_the_colors_of_the_brands() {
    let mut bot = Bot::new(7);
    // the purple of the chocolate, there is no other one in the woods
    let purple = |bot: &mut Bot| {
        let mut pixels = vec![0; WIDTH * HEIGHT];
        bot.game.draw(&mut pixels);
        bot.game.palette.pick(vec3(136.0, 44.0, 148.0), 0, 0)
    };
    let away = purple(&mut bot);
    bot.game.player.put(road_center(APART), APART);
    bot.game.update(&Input::default(), DT);
    assert_ne!(purple(&mut bot), away);
}

/// save what the game looks like: cargo test --release photos -- --ignored
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn photos() {
    std::fs::create_dir_all("target/photos").unwrap();

    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    save(&mut bot.game, "00_shelter");
    bot.get_in();
    save(&mut bot.game, "01_car");
    bot.game.camera.look = 0.35;
    bot.game.camera.pitch = 0.1;
    save(&mut bot.game, "02_mirror");
    for (name, look, pitch) in [
        ("03_floor", 0.0, -0.9),
        ("04_seats", 1.3, -0.6),
        ("05_door", -1.2, -0.7),
        ("06_back", 2.9, -0.3),
    ] {
        (bot.game.camera.look, bot.game.camera.pitch) = (look, pitch);
        save(&mut bot.game, name);
    }
    (bot.game.camera.look, bot.game.camera.pitch) = (0.0, 0.0);
    for (i, z) in [
        180.0, 440.0, 800.0, 1300.0, 1900.0, 2300.0, 2900.0, 3450.0, 3800.0, 4400.0,
    ]
    .into_iter()
    .enumerate()
    {
        bot.game.car.put(z);
        for _ in 0..10 {
            bot.game.update(&keys(&[KeyCode::KeyW]), DT);
        }
        save(&mut bot.game, &format!("1{i}_drive_{z}"));
    }

    // one trip without stopping, the pictures are taken while driving
    let mut bot = Bot::new(11);
    bot.game.story = Story::default();
    bot.free_road();
    bot.game.story.found.push(Memory::Name);
    bot.get_in();
    for i in 1..=48 {
        // jump over the toll
        if i == 25 {
            bot.game.car.put(5.0 * APART + 20.0);
        }
        let z = if i < 25 {
            105.0 * i as f32
        } else {
            580.0 + 85.0 * i as f32
        };
        assert!(bot.drive(z));
        let aside = i > 24 && i % 3 == 0;
        let camera = &mut bot.game.camera;
        (camera.look, camera.pitch) = if aside { (0.3, 0.12) } else { (0.0, 0.0) };
        save(&mut bot.game, &format!("6_trip_{i:02}"));
    }

    // a car that comes and never arrives
    let mut taken = 0;
    for i in 0..4000 {
        let z = i as f32;
        let Some([light, _]) = oncoming::lights(z) else {
            continue;
        };
        if ((light.at.z - z) as i32 - 75).abs() < 2 && taken < 3 {
            bot.game.car.put(z);
            bot.game.update(&Input::default(), DT);
            save(&mut bot.game, &format!("7_oncoming_{taken}"));
            taken += 1;
        }
    }

    // what is in the middle of the road, before and after
    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    for i in 0..3 {
        let z = bot.game.barriers[i].z;
        bot.game.car.put(z - 14.0);
        let eye = z - 7.0;
        (bot.game.player.offset, bot.game.player.position) = (road_center(eye) + 2.0, eye);
        bot.game.can = (i == 0).then_some((1, true));
        bot.game.update(&Input::default(), DT);
        let at = bot.game.barriers[i].thing.at;
        bot.look_at(at);
        save(&mut bot.game, &format!("8_barrier_{i}a"));
        bot.game.barriers[i].done_part = 1.0;
        for _ in 0..90 {
            bot.game.barriers[i].update(DT);
        }
        save(&mut bot.game, &format!("8_barrier_{i}b"));
    }

    // every place seen from the road and from inside
    let inside = [
        (7.0, -4.0, 5.0, 3.0),
        (16.0, 0.5, 19.0, 5.0),
        (3.2, -1.5, 6.0, 0.3),
        (15.3, 6.5, 19.0, 4.6),
        (16.0, 0.5, 19.0, 5.0),
        (2.0, -3.5, 7.0, 1.5),
        (12.8, 0.2, 18.0, 0.2),
        (13.0, 0.0, 19.0, 0.0),
        (2.6, -4.0, 6.4, 1.0),
    ];
    for index in -1..9 {
        let mut bot = Bot::new(7);
        bot.game.story = Story::default();
        let z = index as f32 * APART;
        bot.game.car.put(z - 8.0);
        let (x, z, to_x, to_z) = inside[index.max(0) as usize];
        for (name, from, to) in [
            ("road", (-3.0, -13.0), (8.0, 0.0)),
            ("near", (x, z), (to_x, to_z)),
        ] {
            let from = bot.point(index, from.0, from.1);
            (bot.game.player.offset, bot.game.player.position) = (from.x, from.z);
            bot.game.update(&Input::default(), DT);
            bot.look_at(bot.point(index, to.0, to.1) + vec3(0.0, 0.3, 0.0));
            save(&mut bot.game, &format!("2{}_place_{name}", index + 1));
        }
    }

    // closer to the furniture: the place, where from, where to, and the height to look at
    for (i, (index, from, to, high)) in [
        (1, (4.0, -9.0), (14.0, 2.0), 1.6),
        (1, (7.2, -3.6), (9.0, -2.2), 1.2),
        (1, (12.8, -1.5), (15.0, 1.5), 1.5),
        (1, (15.8, -5.2), (20.0, 2.0), 1.2),
        (1, (19.8, 5.0), (16.5, -2.0), 1.1),
        (1, (18.2, 2.2), (18.6, 4.0), 1.0),
        (3, (9.0, 2.0), (14.5, 7.0), 1.5),
        (3, (10.0, -8.0), (14.5, -3.0), 1.5),
        (3, (19.0, 6.9), (15.6, 3.1), 0.9),
        (3, (15.4, 6.6), (18.9, 5.0), 0.6),
        (6, (7.0, -3.0), (13.0, 0.0), 3.0),
        (6, (12.6, -0.5), (19.0, 2.5), 1.2),
        (6, (18.8, -1.0), (14.0, 3.6), 1.3),
        (6, (17.6, 2.4), (18.8, -3.0), 1.5),
        (5, (4.4, -1.6), (6.4, 1.4), 1.2),
        (0, (4.6, -1.8), (7.9, 0.6), 1.0),
        (2, (3.6, 0.5), (5.6, 0.0), 1.4),
        (7, (4.0, -9.0), (14.0, 2.0), 1.6),
        (4, (16.0, 0.5), (19.0, 5.0), 0.5),
        (4, (8.0, -3.6), (11.6, 0.6), 0.6),
        (4, (14.0, 2.2), (11.6, 0.6), 0.5),
        (8, (3.4, -3.4), (6.4, 0.0), 0.5),
        (1, (3.4, -7.0), (0.0, -8.0), 0.6),
        (1, (2.8, -4.0), (0.0, -7.0), 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let mut bot = Bot::new(7);
        bot.game.story = Story::default();
        bot.game.car.put(index as f32 * APART - 8.0);
        let at: Vec3 = bot.point(index, from.0, from.1);
        (bot.game.player.offset, bot.game.player.position) = (at.x, at.z);
        bot.game.update(&Input::default(), DT);
        let to: Vec3 = bot.point(index, to.0, to.1);
        let ground = bot.point(index, 0.0, 0.0).y;
        bot.look_at(vec3(to.x, ground + high, to.z));
        save(&mut bot.game, &format!("9_inside_{i:02}"));
    }

    // the fields, walking and driving
    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    for (i, z) in [835.0, 900.0, 960.0, 1100.0, 1150.0, 1200.0]
        .into_iter()
        .enumerate()
    {
        let x = road_center(z) + if i % 2 == 0 { 0.0 } else { 7.0 };
        (bot.game.player.offset, bot.game.player.position) = (x, z);
        bot.game.update(&Input::default(), DT);
        let near = bot.game.scarecrows.near.iter().map(|one| one.at);
        let far = |at: &Vec3| (at.x - x).hypot(at.z - z - 9.0);
        let to = near.min_by(|a, b| far(a).total_cmp(&far(b)));
        bot.look_at(to.map_or(vec3(x, 1.5, z + 9.0), |at| at + vec3(0.0, 1.4, 0.0)));
        for _ in 0..12 {
            bot.game.update(&Input::default(), DT);
        }
        save(&mut bot.game, &format!("9_field_{i}"));
        if let Some(at) = to {
            // close, and with a crow on its head
            (bot.game.player.offset, bot.game.player.position) = (at.x - 2.6, at.z - 2.0);
            bot.look_at(at + vec3(0.0, 1.3, 0.0));
            save(&mut bot.game, &format!("9_field_{i}_close"));
        }
    }

    // waking up, and one of the ends
    let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), Vec::new());
    for i in 0..330 {
        game.update(&Input::default(), DT);
        if [60, 165, 200, 240, 329].contains(&i) {
            save(&mut game, &format!("30_wake_{i:03}"));
        }
    }
    game.finish(Ending::Keeper);
    for i in 0..1200 {
        game.update(&Input::default(), DT);
        if [50, 160, 1199].contains(&i) {
            save(&mut game, &format!("31_end_{i:04}"));
        }
    }

    // the lonely things of the first kilometers
    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    for index in 1..70 {
        let z = index as f32 * 65.0;
        bot.game.player.position = z - 9.0;
        bot.game.player.offset = road_center(z - 9.0);
        bot.game.update(&Input::default(), DT);
        let Some(at) = bot.game.sights.at(index) else {
            continue;
        };
        bot.look_at(at + vec3(0.0, 2.0, 0.0));
        save(&mut bot.game, &format!("5_sight_{index:02}"));
        // and from closer, standing in the way to it
        let here = bot.game.here();
        let way = vec3(at.x - here.x, 0.0, at.z - here.z);
        let near = at - way.normalized() * (way.length() * 0.6).min(8.0);
        (bot.game.player.offset, bot.game.player.position) = (near.x, near.z);
        bot.look_at(at + vec3(0.0, 1.5, 0.0));
        save(&mut bot.game, &format!("5_sight_{index:02}b"));
    }

    let mut bot = Bot::new(7);
    bot.free_road();
    bot.get_in();
    bot.sit();
    while bot.game.story.is_talking() {
        bot.game.update(&Input::default(), DT);
    }
    bot.game.update(&Input::default(), DT);
    save(&mut bot.game, "40_table_deal");
    let mut seen = 0;
    for i in 0..4000 {
        let Some(table) = &bot.game.table else { break };
        if matches!(table.phase, Phase::Result { lit: true, .. }) && seen == 0 {
            save(&mut bot.game, "41_table_lit");
            seen += 1;
        }
        let key = if i % 2 == 0 {
            KeyCode::KeyW
        } else {
            KeyCode::KeyQ
        };
        bot.game.update(&keys(&[key]), DT);
    }
}

/// the moments that only happen once
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn scenes() {
    std::fs::create_dir_all("target/photos").unwrap();
    // each dream has its car and its charm
    let after = |seed: u32, last: Option<Ending>| {
        let sound = Shared::new(seed);
        let mut bot = Bot::new(seed);
        bot.game = Game::new(WIDTH, HEIGHT, seed, sound, last.into_iter().collect());
        for _ in 0..500 {
            bot.game.update(&Input::default(), DT);
        }
        bot.game.story = Story::default();
        bot
    };
    for (i, last) in std::iter::once(None)
        .chain(Ending::ALL.map(Some))
        .enumerate()
    {
        let mut bot = after(7, last);
        bot.walk(bot.game.car.at() + vec3(2.5, 0.0, -4.5), 0.6);
        bot.look_at(bot.game.car.at() + vec3(0.0, 0.8, 0.0));
        save(&mut bot.game, &format!("s1_car_{i}"));
        bot.get_in();
        (bot.game.camera.look, bot.game.camera.pitch) = (0.3, 0.1);
        save(&mut bot.game, &format!("s1_charm_{i}"));
    }

    // pushing the tree and the bed
    for number in [0, 1] {
        let mut bot = after(8, None);
        bot.free_road();
        bot.game.barriers = Barrier::all();
        let z = bot.game.barriers[number].z;
        let at = bot.game.barriers[number].thing.at;
        bot.game.car.put(z - 16.0);
        (bot.game.player.offset, bot.game.player.position) = (at.x, z - 1.9);
        bot.game.update(&Input::default(), DT);
        bot.look_at(at);
        for i in 0..4 {
            save(&mut bot.game, &format!("s2_push_{number}_{i}"));
            for _ in 0..60 {
                bot.game.update(&keys(&[KeyCode::KeyE]), DT);
            }
        }
        if number == 1 {
            bot.read();
            let bed = bot.game.bed.at;
            (bot.game.player.offset, bot.game.player.position) = (bed.x, bed.z - 1.5);
            bot.use_thing(|action| *action == Use::Lie);
            for i in 0..8 {
                save(&mut bot.game, &format!("s3_bed_{i}"));
                for _ in 0..12 {
                    bot.game.update(&Input::default(), DT);
                }
            }
        }
    }

    // what is left of the other dreams
    let mut bot = after(8, Some(Ending::Bed));
    let z = bot.game.barriers[1].z;
    (bot.game.player.offset, bot.game.player.position) = (road_center(z) - 1.4, z + 0.2);
    bot.game.build_world();
    bot.look_at(vec3(road_center(z), bot.game.barriers[1].thing.at.y, z));
    save(&mut bot.game, "s7_bed");
    for (name, last, index, from, to) in [
        ("s7_found", Ending::Awake, 0, (5.9, 0.2), (7.5, 1.95)),
        ("s7_back", Ending::Back, 0, (5.6, 0.0), (7.8, 0.0)),
        ("s7_flowers", Ending::Crash, 8, (3.0, 1.6), (5.4, 3.4)),
        ("s8_snowman", Ending::Snow, 0, (1.6, 6.4), (5.6, 1.5)),
        ("s9_garden", Ending::Garden, 0, (3.0, 3.6), (8.2, -0.8)),
        ("s9_seat", Ending::Seat, 0, (6.0, 0.6), (7.65, -0.9)),
        ("s9_water", Ending::Water, 0, (4.8, 1.0), (7.2, -0.9)),
    ] {
        let mut bot = after(8, Some(last));
        bot.game.reached = 10.0;
        let stand = bot.point(index, from.0, from.1);
        (bot.game.player.offset, bot.game.player.position) = (stand.x, stand.z);
        bot.game.build_world();
        bot.look_at(bot.point(index, to.0, to.1) - vec3(0.0, 0.4, 0.0));
        save(&mut bot.game, name);
        // what hangs from the mirror
        bot.game.player.sit_in_car();
        (bot.game.camera.look, bot.game.camera.pitch) = (0.42, 0.0);
        save(&mut bot.game, &format!("{name}_car"));
    }

    // losing at the toll, the second time you know who he is
    let mut bot = after(7, Some(Ending::Chair));
    bot.free_road();
    bot.get_in();
    bot.sit();
    bot.read();
    bot.game.update(&Input::default(), DT);
    save(&mut bot.game, "s4_again");
    if let Some(table) = &mut bot.game.table {
        table.candles[0] = 0;
    }
    bot.game.lost = Some(0.0);
    for i in 0..20 {
        save(&mut bot.game, &format!("s4_lose_{i:02}"));
        for _ in 0..27 {
            bot.game.update(&Input::default(), DT);
        }
    }

    // the red car
    let mut bot = after(7, Some(Ending::Keeper));
    bot.free_road();
    bot.get_in();
    bot.game.car.put(8.0 * APART - 45.0);
    bot.game.car.speed = 8.0;
    (bot.game.camera.look, bot.game.camera.pitch) = (0.0, 0.0);
    for i in 0..11 {
        save(&mut bot.game, &format!("s5_crash_{i:02}"));
        for _ in 0..16 {
            bot.game.update(&keys(&[KeyCode::KeyW]), DT);
        }
    }
    for _ in 0..1500 {
        bot.game.update(&Input::default(), DT);
    }
    save(&mut bot.game, "s6_end");
}

/// save half a minute of the music of each land
#[test]
#[ignore = "it only writes target/photos/land_*.wav"]
fn songs() {
    std::fs::create_dir_all("target/photos").unwrap();
    let save = |name: String, land: usize, strange: f32, side: f32| {
        let shared = Shared::new(7);
        shared.volume.set(1.0);
        shared.inside.set(1.0);
        shared.lands[land].set(1.0);
        shared.strange.set(strange);
        shared.cassette.set(side);
        let mut synth = crate::synth::Synth::new(shared.clone(), 44_100.0);
        // the first seconds still have something from the woods
        (0..44_100 * 8).for_each(|_| _ = synth.next());
        let samples: Vec<_> = (0..44_100 * 70).map(|_| synth.next()).collect();
        write_wav(&format!("target/photos/{name}.wav"), &samples);
    };
    std::thread::scope(|all| {
        for (i, strange) in [0.05, 0.2, 0.4, 0.65, 0.9, 0.45, 0.8]
            .into_iter()
            .enumerate()
        {
            all.spawn(move || save(format!("land_{i}"), i, strange, 0.0));
        }
        for (side, strange) in [(1, 0.1), (2, 0.7)] {
            all.spawn(move || save(format!("tape_{side}"), 0, strange, side as f32));
        }
    });
}

/// giants and giant hands where they really are
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn giants() {
    std::fs::create_dir_all("target/photos").unwrap();
    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    // without the help of the keys
    bot.game.reached = 10.0;
    let (mut giants, mut hands) = (0, 0);
    for i in 0..160 {
        let z = 500.0 + i as f32 * 45.0;
        (bot.game.player.offset, bot.game.player.position) = (road_center(z), z);
        bot.game.build_world();
        if let Some(at) = bot.game.sights.giant()
            && (at.z - z).abs() < 23.0
            && giants < 8
        {
            bot.look_at(at + vec3(0.0, 7.0, 0.0));
            save(&mut bot.game, &format!("g_giant_{giants}"));
            giants += 1;
        }
        if let Some((at, size)) = trees::nearest_hand(road_center(z), z)
            && hands < 8
        {
            let way = (vec3(road_center(z), at.y, z) - at).normalized();
            let stand = at + way * (size * 1.1);
            bot.game.player.offset = stand.x;
            bot.game.player.position = stand.z;
            bot.look_at(at + vec3(0.0, size * 0.55, 0.0));
            save(&mut bot.game, &format!("g_hand_{hands}"));
            hands += 1;
        }
    }
    assert!(giants > 2 && hands > 2, "{giants} {hands}");
}

/// save the engine alone: it starts, goes through the gears, brakes and dies
#[test]
#[ignore = "it only writes target/photos/engine.wav"]
fn engine() {
    std::fs::create_dir_all("target/photos").unwrap();
    for (name, inside) in [("inside", 1.0), ("outside", 0.0)] {
        let shared = Shared::new(3);
        shared.volume.set(1.0);
        shared.lands[4].set(1.0);
        shared.inside.set(inside);
        let mut synth = crate::synth::Synth::new(shared.clone(), 44_100.0);
        let mut samples = Vec::new();
        for i in 0..36 * 60 {
            let time = i as f32 / 60.0;
            let up = 1.0 - (-(time - 6.0).max(0.0) / 5.0).exp();
            let down = 1.0 - ((time - 24.0) / 5.0).clamp(0.0, 1.0);
            shared.speed.set(up * down);
            shared.engine.set((2.0..33.0).contains(&time) as i32 as f32);
            samples.extend((0..735).map(|_| synth.next()));
        }
        write_wav(&format!("target/photos/engine_{name}.wav"), &samples);
    }
}

/// save the steps on each surface: road, grass and floor
#[test]
#[ignore = "it only writes target/photos/steps.wav"]
fn steps() {
    std::fs::create_dir_all("target/photos").unwrap();
    let shared = Shared::new(3);
    shared.volume.set(1.0);
    let mut synth = crate::synth::Synth::new(shared.clone(), 44_100.0);
    let mut samples = Vec::new();
    for surface in [Surface::Road, Surface::Grass, Surface::Floor, Surface::Snow] {
        for _ in 0..8 {
            shared.play(Event::Step(surface));
            samples.extend((0..23_000).map(|_| synth.next()));
        }
    }
    write_wav("target/photos/steps.wav", &samples);
}

/// save how a trip sounds, with the car driving alone
#[test]
#[ignore = "it only writes target/photos/trip.wav"]
fn recording() {
    std::fs::create_dir_all("target/photos").unwrap();
    let rate = 44_100;
    let mut bot = Bot::new(7);
    let mut synth = crate::synth::Synth::new(bot.game.sound.clone(), rate as f32);
    bot.get_in();
    let mut samples = Vec::new();
    for start in [20.0, 960.0, 2400.0, 4000.0] {
        bot.game.car.put(start);
        for _ in 0..25 * 30 {
            let input = keys(&[KeyCode::KeyW]);
            bot.game.car.speed = 8.0;
            bot.game.car.heading = crate::road::road_heading(bot.game.car.position);
            bot.game.update(&input, DT);
            samples.extend((0..rate / 30).map(|_| synth.next()));
        }
    }
    write_wav("target/photos/trip.wav", &samples);
}

fn write_wav(path: &str, samples: &[(f32, f32)]) {
    let (rate, size) = (44_100u32, samples.len() as u32 * 4);
    let mut file = b"RIFF".to_vec();
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    file.extend(rate.to_le_bytes());
    file.extend((rate * 4).to_le_bytes());
    file.extend(b"\x04\0\x10\0data");
    file.extend(size.to_le_bytes());
    for side in samples.iter().flat_map(|&(left, right)| [left, right]) {
        file.extend(((side * 32_000.0) as i16).to_le_bytes());
    }
    std::fs::write(path, file).unwrap();
}

#[test]
#[ignore = "it only measures, run it with --release"]
fn speed() {
    let mut bot = Bot::new(7);
    bot.get_in();
    let mut pixels = vec![0; WIDTH * HEIGHT];
    for z in [10.0, 1040.0, 1950.0, 3100.0, 3520.0, 4100.0] {
        bot.game.car.put(z);
        bot.game.update(&Input::default(), DT);
        // the first time some drawings have to be painted
        bot.game.draw(&mut pixels);
        let start = std::time::Instant::now();
        for _ in 0..60 {
            bot.game.draw(&mut pixels);
        }
        println!("{z}: {:?} per frame", start.elapsed() / 60);
    }
}

/// what you see of yourself: cargo test --release yourself -- --ignored
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn yourself() {
    std::fs::create_dir_all("target/photos").unwrap();
    let mut bot = Bot::new(7);
    bot.game.story = Story::default();
    let photo = |bot: &mut Bot, name: &str, look: f32, pitch: f32| {
        (bot.game.camera.look, bot.game.camera.pitch) = (look, pitch);
        save(&mut bot.game, &format!("y_{name}"));
    };
    let z = 1.0 * APART - 9.0;
    (bot.game.player.position, bot.game.player.offset) = (z, road_center(z));
    bot.game.car.put(z - 9.0);
    for (name, pressed, pitch) in [
        ("0_stand", vec![], -1.0),
        ("1_walk", vec![KeyCode::KeyW], -1.0),
        ("2_run", vec![KeyCode::KeyW, KeyCode::ShiftLeft], -0.7),
    ] {
        bot.game.camera.look = 0.0;
        for _ in 0..24 {
            bot.game.update(&keys(&pressed), DT);
        }
        photo(&mut bot, name, 0.0, pitch);
    }
    photo(&mut bot, "3_down", 0.0, -1.4);
    // a jump, from the beginning to the landing
    for i in 0..32 {
        let pressed = if i == 0 { vec![KeyCode::Space] } else { vec![] };
        bot.game.update(&keys(&pressed), DT);
        if [2, 9, 16, 22, 25].contains(&i) {
            photo(&mut bot, &format!("3_jump_{i:02}"), 0.0, -1.2);
        }
    }
    bot.game.can = Some((1, true));
    photo(&mut bot, "4_can", 0.0, -0.2);
    photo(&mut bot, "5_can_down", 0.0, -0.9);
    bot.game.can = None;
    bot.game.on_phone = true;
    photo(&mut bot, "6_phone", 0.0, 0.0);
    photo(&mut bot, "7_phone_down", 0.0, -0.8);
    bot.game.on_phone = false;
    bot.get_in();
    photo(&mut bot, "8_car", 0.0, 0.0);
    photo(&mut bot, "9_car_down", 0.0, -0.75);
    photo(&mut bot, "a_car_left", -0.8, -0.9);
    photo(&mut bot, "b_car_right", 0.6, -0.9);

    for seed in 1..9 {
        let mut bot = Bot::new(seed);
        bot.free_road();
        bot.get_in();
        bot.game.car.put(5.0 * APART - 30.0);
        bot.sit();
        for _ in 0..20_000 {
            let Some(table) = &bot.game.table else { break };
            if matches!(table.phase, Phase::Strike { face: Side::You }) {
                photo(&mut bot, "c_match", 0.0, -0.3);
                photo(&mut bot, "d_table", 0.0, -0.8);
                return;
            }
            bot.game.update(&keys(&[KeyCode::KeyS]), DT);
        }
    }
}

/// one picture of each anomaly: cargo test --release oddities -- --ignored
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn oddities() {
    std::fs::create_dir_all("target/photos").unwrap();
    use crate::sights::Kind;
    let all = Kind::ALL;
    let photo = |i: usize| {
        let kind = all[i];
        let mut bot = Bot::new(7);
        bot.game.story = Story::default();
        bot.game.reached = 10.0;
        let z = crate::sights::home(kind).unwrap();
        let z = bot.game.sights.ask(kind, z);
        bot.game.car.put(z - 11.0);
        bot.game.player.put(road_center(z - 4.0), z - 4.0);
        bot.game.build_world();
        let near = bot.game.sights.near.iter().find(|s| s.at.z == z).unwrap();
        let at = near.at;
        let away = at.x - road_center(z);
        // from as far as its size needs, with the lamps of the car behind you
        let far = match kind {
            Kind::Giant | Kind::Pylon | Kind::Windmill | Kind::Wheel => 24.0,
            Kind::Eyes => 18.0,
            Kind::Hanging | Kind::Head | Kind::Drowned => 15.0,
            Kind::Moon | Kind::Carousel | Kind::Bus => 10.0,
            Kind::Pier | Kind::Whale | Kind::Phones | Kind::Billboard | Kind::Lamps => 9.0,
            Kind::Shoes | Kind::Footprints | Kind::Frozen => 3.6,
            _ => 6.5,
        };
        if away.abs() > 2.0 {
            let turn = Basis::new((away.signum() * 0.9).atan2(0.45), 0.0);
            let stand = at - turn.forward * far;
            let car = stand - turn.forward * 9.0 - turn.right * 2.2;
            bot.game.player.put(stand.x, stand.z);
            bot.game.car.put(car.z);
            (bot.game.car.offset, bot.game.car.heading) =
                (car.x, turn.forward.x.atan2(turn.forward.z));
            bot.game.build_world();
        }
        let high = match kind {
            Kind::Hanging => 7.0,
            Kind::Pylon | Kind::Lamp | Kind::TrafficLight | Kind::Billboard => 2.5,
            _ => far * 0.1,
        };
        bot.look_at(at + vec3(0.0, high, 0.0));
        save(&mut bot.game, &format!("o_{i:02}_{kind:?}"));
    };
    std::thread::scope(|scope| {
        for first in 0..6 {
            scope.spawn(move || (first..all.len()).step_by(6).for_each(photo));
        }
    });
}

/// the small things, from where you see them: cargo test --release details -- --ignored
#[test]
#[ignore = "it only writes pictures to target/photos"]
fn details() {
    std::fs::create_dir_all("target/photos").unwrap();
    let photo = |bot: &mut Bot, name: &str, at: Vec3| {
        bot.look_at(at);
        save(&mut bot.game, &format!("d_{name}"));
    };
    let fresh = |index: i32| {
        let mut bot = Bot::new(7);
        bot.game.story = Story::default();
        bot.game.car.put(index as f32 * APART - 9.0);
        bot
    };
    for (index, name, (x, z), at) in [
        (1, "can", (5.6, -4.6), (8.0, 0.5, -3.3)),
        (1, "ground", (3.5, -8.0), (9.0, 0.0, 0.0)),
        (1, "counter", (17.2, 1.8), (18.4, 1.0, 3.8)),
        (1, "tape", (17.6, 2.9), (18.0, 1.05, 3.86)),
        (5, "barrier", (1.0, -3.5), (1.5, 0.9, 3.2)),
        (5, "machine", (1.8, 0.8), (3.6, 1.0, 3.2)),
        (5, "toll", (1.6, -8.0), (4.6, 2.0, -2.7)),
    ] {
        let mut bot = fresh(index);
        let stand = bot.point(index, x, z);
        bot.game.player.put(stand.x, stand.z);
        bot.game.build_world();
        let mut at = bot.point(index, at.0, at.2) + vec3(0.0, at.1 - 1.0, 0.0);
        at.y += 0.1;
        photo(&mut bot, name, at);
        if name == "barrier" {
            for place in &mut bot.game.places {
                place.open_gate();
            }
            photo(&mut bot, "barrier_up", at + vec3(0.0, 1.5, 0.0));
        }
    }

    // what you find, in your hand
    for memory in [
        Memory::Photo,
        Memory::Receipt,
        Memory::Drawing,
        Memory::Tape,
    ] {
        let mut bot = fresh(0);
        bot.game.story.take(memory);
        bot.game.build_world();
        let ahead = bot.game.view().eye + vec3(0.0, 0.0, 5.0);
        photo(&mut bot, &format!("take_{memory:?}"), ahead);
    }

    // the table, from the chair
    let mut bot = Bot::new(7);
    bot.free_road();
    bot.get_in();
    bot.game.car.put(5.0 * APART - 30.0);
    bot.sit();
    let mut seen = Vec::new();
    for _ in 0..9000 {
        let Some(table) = &bot.game.table else { break };
        let name = format!("{:?}", table.phase);
        let name = name.split([' ', '{', '(']).next().unwrap().to_string();
        if !seen.contains(&name) {
            save(&mut bot.game, &format!("d_table_{name}"));
            seen.push(name);
        }
        bot.game.update(&keys(&[KeyCode::KeyW]), DT);
    }

    // the car on the floor of the station, and who sleeps on the bench
    let mut bot = fresh(1);
    let (stand, at) = (bot.point(1, 9.8, 1.0), bot.point(1, 6.4, -2.0));
    bot.game.car.put(APART - 2.0);
    bot.game.car.offset = at.x;
    bot.game.player.put(stand.x, stand.z);
    for _ in 0..90 {
        bot.game.update(&Input::default(), DT);
    }
    photo(&mut bot, "car_on_floor", at - vec3(0.0, 0.6, 0.0));
    let mut bot = fresh(0);
    bot.game.dreams = vec![Ending::Back];
    bot.game.places.clear();
    let stand = bot.point(0, 6.0, 0.6);
    bot.game.player.put(stand.x, stand.z);
    bot.game.update(&Input::default(), DT);
    let bench = bot.point(0, 7.8, -0.1) - vec3(0.0, 0.5, 0.0);
    photo(&mut bot, "sleeper", bench);

    // the matches, when nobody knows yet, and after
    let mut bot = fresh(5);
    let mut table = Matches::new();
    bot.game.player.put(0.0, 5.0 * APART);
    bot.game.build_world();
    let chair = bot.game.places[0].chair.unwrap();
    bot.game.player.put(chair.0.x, chair.0.z);
    (bot.game.camera.look, bot.game.camera.pitch) = (0.0, -0.12);
    use Side::{Him, You};
    for (name, phase) in [
        ("choose", Phase::Choose),
        ("strike", Phase::Strike { face: Him }),
        (
            "lit",
            Phase::Result {
                face: Him,
                lit: true,
            },
        ),
        (
            "dud",
            Phase::Result {
                face: Him,
                lit: false,
            },
        ),
        (
            "yours",
            Phase::Result {
                face: You,
                lit: true,
            },
        ),
    ] {
        table.phase = phase;
        bot.game.table = Some(table);
        save(&mut bot.game, &format!("d_match_{name}"));
        table = bot.game.table.take().unwrap();
    }

    // who sits behind, and the room of the motel
    let mut bot = fresh(4);
    bot.game.player.sit_in_car();
    bot.game.passenger = Some(0.0);
    (bot.game.camera.look, bot.game.camera.pitch) = (0.0, 0.0);
    save(&mut bot.game, "d_child");
    (bot.game.camera.look, bot.game.camera.pitch) = (0.36, 0.1);
    save(&mut bot.game, "d_child_mirror");
    bot.game.story.ask(Question::People);
    for _ in 0..200 {
        bot.game.update(&Input::default(), DT);
    }
    save(&mut bot.game, "d_question");
    bot.game.story.answer(Some(true));
    bot.game.story.answers.push((Question::Call, false));
    bot.game.update(&keys(&[KeyCode::Tab]), DT);
    bot.game.pocket.as_mut().unwrap().at = 9;
    save(&mut bot.game, "d_said");
    let mut bot = fresh(3);
    let stand = bot.point(3, 12.6, 7.4);
    bot.game.player.put(stand.x, stand.z);
    bot.game.update(&Input::default(), DT);
    let door = bot.point(3, 14.4, 5.5);
    photo(&mut bot, "room_locked", door);
    let stand = bot.point(3, 13.2, 10.9);
    bot.game.player.put(stand.x, stand.z);
    bot.game.use_room(Use::Knock);
    let key = bot.point(3, 14.1, 10.5) - vec3(0.0, 0.9, 0.0);
    photo(&mut bot, "room_key", key);
    let stand = bot.game.places[0].inside_room();
    bot.game.player.put(stand.x, stand.z);
    bot.game.room = tale::Room::Open;
    bot.game.lock_in();
    photo(&mut bot, "room_shut", door);

    // the new lands from the outside
    for (index, name) in [(4, "frost"), (7, "bloom")] {
        let mut bot = fresh(index);
        let stand = bot.point(index, -7.0, -13.0);
        bot.game.player.put(stand.x, stand.z);
        bot.game.build_world();
        bot.game.update(&Input::default(), DT);
        let at = bot.point(index, 9.0, 3.0) + vec3(0.0, 1.0, 0.0);
        photo(&mut bot, &format!("land_{name}"), at);
        let away = bot.point(index, 30.0, 60.0);
        photo(&mut bot, &format!("land_{name}_away"), away);
    }

    // the real road
    let mut bot = fresh(8);
    bot.game.begin_night();
    let start = bot.game.car.position;
    for (name, along, lids) in [
        ("awake", 60.0, 0.0),
        ("tired", 300.0, 0.45),
        ("asleep", 600.0, 0.8),
        ("end", 1026.0, 0.1),
    ] {
        bot.game.car.put(start + along);
        bot.game.build_world();
        for _ in 0..160 {
            bot.game.car.put(start + along);
            bot.game.night.as_mut().unwrap().lids = 0.0;
            bot.game.update(&Input::default(), DT);
        }
        bot.game.night.as_mut().unwrap().lids = lids;
        save(&mut bot.game, &format!("d_night_{name}"));
    }
    bot.game.car.speed = 0.0;
    for _ in 0..40 {
        bot.game.update(&keys(&[KeyCode::KeyS]), DT);
    }
    bot.game.camera.look = 2.75;
    bot.game.camera.pitch = -0.15;
    for _ in 0..200 {
        bot.game.update(&Input::default(), DT);
    }
    save(&mut bot.game, "d_night_seat");

    // the pieces of the car
    for (name, further) in [("radar", 0.0), ("lamps", 24.0 * 65.0)] {
        let mut bot = fresh(0);
        let z = crate::sights::home(crate::sights::Kind::Broken).unwrap() + 66.0 + further;
        bot.game.player.put(road_center(z + 3.2), z + 3.2);
        bot.game.car.put(z - 40.0);
        bot.game.build_world();
        let near = bot
            .game
            .sights
            .near
            .iter()
            .find(|s| (s.at.z - z).abs() < 2.0);
        let at = near.unwrap().at + vec3(0.0, 1.0, 0.5);
        photo(&mut bot, &format!("broken_{name}"), at);
        let at = bot.game.things().find(|t| matches!(t.action, Use::Part(_)));
        let at = at.unwrap().at;
        let road = road_center(at.z);
        let ahead = if name == "lamps" { 1.4 } else { 0.0 };
        bot.game
            .player
            .put(at.x + (road - at.x).signum() * 1.2, at.z + ahead);
        photo(&mut bot, &format!("part_{name}"), at);
    }
    let mut bot = fresh(1);
    let (stand, at) = (bot.point(1, 16.1, 2.4), bot.point(1, 15.04, 2.6));
    bot.game.player.put(stand.x, stand.z);
    bot.game.build_world();
    photo(&mut bot, "part_screwdriver", at);
    bot.game.player.sit_in_car();
    bot.game.car.put(3000.0);
    bot.game.parts = Part::ALL.map(|part| (part, true)).to_vec();
    for name in ["dashboard", "pocket"] {
        let mut input = Input::default();
        if name == "pocket" {
            input.pressed.insert(KeyCode::Tab);
        }
        bot.game.update(&input, DT);
        bot.game.story = Story::default();
        (bot.game.camera.look, bot.game.camera.pitch) = (0.1, -0.12);
        save(&mut bot.game, &format!("d_{name}"));
    }

    // the menu, and a scarecrow from two sides
    let mut bot = Bot::new(7);
    bot.game.update(&keys(&[KeyCode::F1]), DT);
    save(&mut bot.game, "d_menu");
    bot.game.update(&keys(&[KeyCode::Escape]), DT);
    save(&mut bot.game, "d_settings");
    let mut bot = fresh(0);
    for i in 0..60 {
        let z = 900.0 + i as f32 * 20.0;
        bot.game.player.put(road_center(z), z);
        bot.game.build_world();
        let view = bot.game.view();
        bot.game.scarecrows.update(&view);
        let Some(one) = bot.game.scarecrows.near.first() else {
            continue;
        };
        let at = one.at;
        for (name, x, z) in [("front", -2.6, 0.4), ("side", 0.5, -2.6)] {
            bot.game.player.put(at.x + x, at.z + z);
            photo(
                &mut bot,
                &format!("scarecrow_{name}"),
                at + vec3(0.0, 1.1, 0.0),
            );
        }
        break;
    }
}

/// a game in the menu, with these endings and memories
fn stopped(dreams: &[Ending], found: &[Memory]) -> Game {
    let mut game = Game::new(WIDTH, HEIGHT, 7, Shared::new(7), dreams.to_vec());
    game.bring_back(Kept {
        found: found.to_vec(),
        ..Kept::default()
    });
    game.wait_at_the_stop();
    game
}

fn press(game: &mut Game, key: KeyCode) {
    game.update(&keys(&[key]), DT);
}

fn wait(game: &mut Game, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        game.update(&Input::default(), DT);
    }
}

#[test]
fn the_menu_goes_on_with_what_you_had() {
    let mut game = stopped(&[Ending::Snow], &[Memory::Tape]);
    assert!(game.next() == Next::Wait);
    wait(&mut game, 1.0);
    press(&mut game, KeyCode::KeyE);
    wait(&mut game, 6.0);
    assert!(game.stop.is_none() && game.next() == Next::Play);
    assert_eq!(game.story.found, [Memory::Tape]);
    assert_eq!(game.player.eyes_open(), 1.0);
    // the car is where it always waits
    assert_eq!(game.car.offset, Car::new(None).offset);
    assert!(!game.has_forgotten());
}

#[test]
fn a_new_game_asks_before_forgetting() {
    let mut game = stopped(&[Ending::Snow], &[Memory::Tape]);
    game.settings.volume = 3;
    press(&mut game, KeyCode::KeyS);
    press(&mut game, KeyCode::Enter);
    // the first answer is no
    press(&mut game, KeyCode::Enter);
    wait(&mut game, 3.0);
    assert!(game.stop.is_some() && !game.has_forgotten());
    for key in [KeyCode::Enter, KeyCode::KeyS, KeyCode::Enter] {
        press(&mut game, key);
    }
    wait(&mut game, 3.0);
    assert!(game.stop.is_none() && game.has_forgotten() && !game.has_forgotten());
    assert!(game.dreams().is_empty() && game.kept() == Kept::default());
    assert_eq!(game.settings.volume, 3);

    // the first time there is nothing to go on with, and nothing to lose
    let mut game = stopped(&[], &[]);
    press(&mut game, KeyCode::Enter);
    wait(&mut game, 3.0);
    assert!(game.stop.is_none());
}

#[test]
fn the_bus_never_stops() {
    for dreams in [&[][..], &[Ending::Back]] {
        let mut game = stopped(dreams, &[]);
        // backwards, the list is upside down too
        press(&mut game, KeyCode::Escape);
        press(&mut game, KeyCode::KeyE);
        let mut time = 0.0;
        while game.next() != Next::Leave {
            game.update(&Input::default(), DT);
            time += DT;
            assert!(time < 12.0);
        }
        assert!(time > 4.0);
        // and nobody has to wait for it
        let mut game = stopped(dreams, &[]);
        for key in [KeyCode::Escape, KeyCode::KeyE, KeyCode::KeyE] {
            press(&mut game, key);
        }
        assert!(game.next() == Next::Leave);
    }
}

#[test]
fn the_menu_changes_the_options() {
    let mut game = stopped(&[Ending::Snow], &[]);
    let options = [
        KeyCode::KeyS,
        KeyCode::KeyS,
        KeyCode::KeyE,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::KeyS,
        KeyCode::KeyE,
        // out of the keys, out of the options, and the language
        KeyCode::Escape,
        KeyCode::Escape,
        KeyCode::KeyS,
        KeyCode::KeyE,
        KeyCode::KeyS,
        KeyCode::KeyE,
    ];
    let mut pixels = vec![0; WIDTH * HEIGHT];
    for key in options {
        press(&mut game, key);
        game.draw(&mut pixels);
    }
    let chosen = game.settings;
    let wanted = Settings {
        volume: 9,
        music: 9,
        effects: 10,
        brightness: 6,
        mouse: 6,
        invert: true,
        full: true,
        spanish: true,
    };
    assert_eq!(chosen, wanted);
    assert_eq!(spanish::said("NEW GAME"), "NUEVA PARTIDA");
}

#[test]
fn another_language_writes_everything_again() {
    let mut game = stopped(&[Ending::Snow], &[Memory::Voice]);
    let squares = |game: &Game| game.places[0].model.triangles.len();
    let english = squares(&game);
    let turn = [KeyCode::KeyE, KeyCode::KeyS, KeyCode::KeyE];
    for key in [KeyCode::KeyS; 3].into_iter().chain(turn) {
        press(&mut game, key);
    }
    assert_ne!(squares(&game), english);
    for key in turn {
        press(&mut game, key);
    }
    assert_eq!(squares(&game), english);

    // and from the settings, in the middle of a dream
    let mut game = Bot::new(7).game;
    for key in [KeyCode::Escape].into_iter().chain([KeyCode::KeyS; 7]) {
        press(&mut game, key);
    }
    press(&mut game, KeyCode::KeyD);
    game.story.say(&["again."]);
    assert_eq!(spanish::said("again."), "otra vez.");
    press(&mut game, KeyCode::KeyA);
    assert_eq!(spanish::said("again."), "again.");
}
