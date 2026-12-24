use super::*;
use crate::input::Took;
use crate::settings::Settings;
use crate::sights::Kind as Sight;
use crate::window::Next;
use crate::{dreams, snacks};

// a trip that nobody drives, always the same one, to know how fast this computer draws it.
// It starts from the settings, or with: the-road-dreams-back speed

/// where the results are kept, the new ones after the old ones
const FILE: &str = "speed.txt";
/// the same trip for everyone, or it couldn't be compared
const SEED: u32 = 7;
/// how long each part takes, in seconds
const SHOT: f32 = 4.0;
/// pictures at the start of each part that don't count, its world is being built
const SKIPPED: usize = 3;
/// the car waits this far from what is being looked at, in meters
const PARKED: f32 = 14.0;
/// how often the number on the screen changes, in seconds
const FRESH: f32 = 0.4;

/// how the camera moves
#[derive(Clone, Copy)]
enum Way {
    /// in the car: where it starts, and its speed
    Drive(f32, f32),
    /// around a place of the road: its number, how far, and how high it looks
    Place(i32, f32, f32),
    /// around something that shouldn't be there
    Sight(Sight, f32, f32),
    /// standing, as fast as a head can turn
    Turn(f32),
}

const SHOTS: [(&str, Way); 12] = [
    ("THE FIRST ROAD", Way::Drive(20.0, 16.0)),
    ("THE SHOP", Way::Place(4, 14.0, 1.5)),
    ("THE WHEAT", Way::Drive(1010.0, 16.0)),
    ("A FAST TURN", Way::Turn(1130.0)),
    ("THE MARSH", Way::Drive(1480.0, 16.0)),
    ("THE GIANT", Way::Sight(Sight::Giant, 16.0, 7.0)),
    ("THE SNOW", Way::Drive(1880.0, 16.0)),
    ("PLANTED CARS", Way::Sight(Sight::Planted, 8.0, 1.5)),
    ("THE CAROUSEL", Way::Sight(Sight::Carousel, 10.0, 2.0)),
    ("THE TOLL", Way::Place(5, 13.0, 1.5)),
    ("THE FLOWERS", Way::Drive(3490.0, 16.0)),
    ("THE ASH", Way::Drive(3930.0, 16.0)),
];

pub struct Test {
    game: Box<Game>,
    /// the part that is being shown, and for how long
    shot: usize,
    time: f32,
    /// what each picture of each part needed
    took: Vec<Vec<Took>>,
    /// pictures of this part so far
    count: usize,
    /// what the screen says, and when it was written
    now: (String, f32),
    /// it closes the game when it ends
    alone: bool,
    done: bool,
}

/// pictures in a second: the mean, and the one in a hundred that takes longer
struct Speed {
    mean: f32,
    low: f32,
    /// the slowest picture, in milliseconds
    worst: f32,
}

fn speed<'a>(took: impl Iterator<Item = &'a Took>) -> Speed {
    let mut all: Vec<f32> = took.map(|took| took.draw + took.show).collect();
    if all.is_empty() {
        all.push(1.0);
    }
    all.sort_by(|a, b| b.total_cmp(a));
    let rate = |some: &[f32]| some.len() as f32 / some.iter().sum::<f32>().max(1e-6);
    Speed {
        mean: rate(&all),
        low: rate(&all[..all.len().div_ceil(100)]),
        worst: all[0] * 1000.0,
    }
}

impl Test {
    pub fn new(sound: Arc<Shared>, settings: Settings, alone: bool) -> Test {
        // nobody waits for a face in the middle of it
        cast::paint_everyone();
        snacks::print_everything();
        let mut game = Game::new(crate::WIDTH, crate::HEIGHT, SEED, sound, Vec::new());
        game.settings = settings;
        game.fuel_until = f32::INFINITY;
        for barrier in &mut game.barriers {
            barrier.done_part = 1.0;
        }
        let mut test = Test {
            game: Box::new(game),
            shot: 0,
            time: 0.0,
            took: SHOTS.map(|_| Vec::new()).into(),
            count: 0,
            now: (String::new(), 0.0),
            alone,
            done: false,
        };
        test.begin();
        test
    }

    /// one picture of the test, or nothing when it has ended
    pub fn frame(&mut self, pixels: &mut [u32], input: &Input, dt: f32) -> Option<Next> {
        let pressed = |key| input.was_pressed(key);
        if pressed(KeyCode::Escape) || self.done && pressed(KeyCode::KeyE) {
            return if self.alone { Some(Next::Leave) } else { None };
        }
        if self.done {
            return Some(if self.alone { Next::Leave } else { Next::Wait });
        }
        // this is what the last picture needed
        if self.count > SKIPPED {
            self.took[self.shot].push(input.took);
        }
        self.time += dt;
        if self.time > SHOT && self.count > SKIPPED {
            self.shot += 1;
            if self.shot == SHOTS.len() {
                self.done = true;
                self.finish(pixels, input.took.window);
                return Some(Next::Wait);
            }
            self.begin();
        }
        self.count += 1;
        self.game.update(&Input::default(), dt);
        // nobody speaks, and nobody can stop it
        self.game.story.reset();
        self.game.sleepy = 0.0;
        self.look();
        self.game.draw(pixels);
        self.write(pixels, input.took);
        Some(Next::Race)
    }

    fn begin(&mut self) {
        (self.time, self.count) = (0.0, 0);
        let game = &mut self.game;
        let z = match SHOTS[self.shot].1 {
            Way::Drive(z, _) => z,
            Way::Turn(z) => z - PARKED,
            Way::Place(index, ..) => index as f32 * APART - PARKED,
            Way::Sight(kind, ..) => {
                let home = crate::sights::home(kind).unwrap_or_default();
                game.sights.ask(kind, home) - PARKED
            }
        };
        game.go(z);
        game.build_world();
        self.look();
    }

    /// put the camera where it has to be at this moment
    fn look(&mut self) {
        let game = &mut self.game;
        let part = self.time / SHOT;
        (game.camera.look, game.camera.pitch) = (0.0, -0.03);
        let (center, far, high) = match SHOTS[self.shot].1 {
            Way::Drive(z, speed) => {
                game.car.put(z + speed * self.time);
                game.car.speed = speed;
                game.player.sit_in_car();
                game.camera.look = (part * TAU).sin() * 0.35;
                return;
            }
            Way::Turn(z) => {
                game.stand(road_center(z) + 1.0, z);
                game.camera.look = part * TAU * 2.0;
                return;
            }
            Way::Place(index, far, high) => {
                let place = game.places.iter().find(|place| place.index == index);
                (place.map(|place| place.center), far, high)
            }
            Way::Sight(_, far, high) => {
                let z = game.car.position + PARKED;
                let mut near = game.sights.near.iter();
                let sight = near.find(|sight| (sight.at.z - z).abs() < 1.0);
                (sight.map(|sight| sight.at), far, high)
            }
        };
        let Some(center) = center else { return };
        // half a turn, on the side of the road
        let side = (road_center(center.z) - center.x).signum();
        let angle = side * (0.4 + 2.3 * part);
        let (sin, cos) = angle.sin_cos();
        game.stand(center.x + sin * far, center.z - cos * far);
        let gap = center + UP * high - game.player.view(&game.car, &game.camera).eye;
        game.camera.look = gap.x.atan2(gap.z);
        game.camera.pitch = gap.y.atan2(gap.x.hypot(gap.z));
    }

    /// how it goes, over the picture
    fn write(&mut self, pixels: &mut [u32], took: Took) {
        self.now.1 += took.draw + took.show;
        if self.now.1 > FRESH {
            let last = &self.took[self.shot];
            let speed = speed(last[last.len().saturating_sub(30)..].iter());
            if !last.is_empty() {
                self.now.0 = format!("{:.0} FPS", speed.mean);
            }
            self.now.1 = 0.0;
        }
        let width = self.game.width;
        write(pixels, width, (8, 6), &self.now.0, TITLE);
        write(pixels, width, (8, 6 + LINE), SHOTS[self.shot].0, SOFT);
    }

    fn finish(&self, pixels: &mut [u32], window: (u32, u32)) {
        let all = || self.took.iter().flatten();
        let whole = speed(all());
        let mean = |what: fn(&Took) -> f32| {
            all().map(what).sum::<f32>() / all().count().max(1) as f32 * 1000.0
        };
        let (draw, show) = (mean(|took| took.draw), mean(|took| took.show));
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let computer = format!(
            "{} {}  {} {}  {} X {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS.to_uppercase(),
            cores,
            said("CORES"),
            window.0,
            window.1
        );
        let mut lines = vec![
            (said("SPEED TEST").to_string(), computer, TITLE),
            (
                said("PICTURES A SECOND").into(),
                format!("{:.0}", whole.mean),
                TEXT,
            ),
            (
                said("THE WORST 1 OF 100").into(),
                format!("{:.0}", whole.low),
                TEXT,
            ),
            (
                said("DRAWING, SHOWING").into(),
                format!("{draw:.1} MS, {show:.1} MS"),
                TEXT,
            ),
            (String::new(), String::new(), SOFT),
        ];
        for ((name, _), took) in SHOTS.iter().zip(&self.took) {
            let speed = speed(took.iter());
            let numbers = format!(
                "{:>4.0}  {:>4.0}  {:>6.1} MS",
                speed.mean, speed.low, speed.worst
            );
            lines.push((said(name).into(), numbers, SOFT));
        }
        let text: String = lines
            .iter()
            .map(|(name, what, _)| format!("{name:24}{what}\n"))
            .collect();
        println!("{text}");
        dreams::keep(FILE, &(dreams::recall(FILE) + &text + "\n"));

        pixels.fill(0);
        let width = self.game.width;
        for (i, (name, what, color)) in lines.iter().enumerate() {
            let y = 5 + i * LINE;
            write(pixels, width, (20, y), name, *color);
            write(pixels, width, (20 + LETTER * 22, y), what, *color);
        }
        let y = 5 + (lines.len() + 1) * LINE;
        write_centered(pixels, width, y, "[E]  GO BACK", TEXT);
    }
}

impl Game {
    /// on foot, at a point
    fn stand(&mut self, x: f32, z: f32) {
        if self.player.is_driving() {
            self.player.leave_car(&mut self.car, &mut self.camera);
        }
        self.player.put(x, z);
    }

    /// true once, when it is chosen in the settings
    pub fn wants_test(&mut self) -> bool {
        std::mem::take(&mut self.test)
    }

    /// the test has ended, this dream was waiting
    pub fn after_test(&mut self, pixels: &mut [u32]) {
        set_seed(self.seed);
        self.sound.seed.store(self.seed, Ordering::Relaxed);
        self.draw(pixels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worst_pictures_are_not_hidden_by_the_others() {
        let mut took = vec![
            Took {
                draw: 0.009,
                show: 0.001,
                ..Took::default()
            };
            200
        ];
        took[50].draw = 0.099;
        took[51].draw = 0.099;
        let speed = speed(took.iter());
        assert!((speed.mean - 200.0 / 2.18).abs() < 0.1, "{}", speed.mean);
        assert!((speed.low - 10.0).abs() < 0.01 && (speed.worst - 100.0).abs() < 0.01);
    }

    #[test]
    fn the_test_sees_everything_and_ends() {
        let settings = Settings::default();
        let mut test = Test::new(Shared::new(1), settings, false);
        let mut pixels = vec![0; crate::WIDTH * crate::HEIGHT];
        let mut frames = 0;
        // the end writes a file, it stops before that
        while test.shot < SHOTS.len() - 1 || test.time < SHOT - 0.5 {
            let next = test.frame(&mut pixels, &Input::default(), 0.25);
            assert!(next == Some(Next::Race));
            // something is seen, and nobody has ended the dream
            assert!(pixels.iter().any(|&pixel| pixel != pixels[0]));
            assert!(test.game.story.ending.is_none() && test.game.fade == 0.0);
            frames += 1;
        }
        assert!(frames < 300);
        assert!(test.took[..SHOTS.len() - 1].iter().all(|one| one.len() > 5));
    }
}
