use crate::barriers;
use crate::biome::{Biome, biome};
use crate::camera::View;
use crate::cast::{self, Figure};
use crate::furniture;
use crate::ground::{ground_height, is_deep, wetness};
use crate::light::Light;
use crate::mood::strangeness;
use crate::oddities;
use crate::parts::Part;
use crate::people::Crowd;
use crate::places::{Thing, Use};
use crate::random::{salted, smooth};
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::shapes::{Model, Slice};
use crate::spanish::said;
use crate::surface::{BARK, BOARDS, BRICK, PLASTER, RUSTY, TILES};
use crate::television::Television;
use crate::triangles::{GLOW, PAINT, STATIC, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use crate::walls::{Wall, row};
use std::f32::consts::TAU;

/// distance between one sight and the next, in meters
const SPACING: f32 = STRETCH / 2.0;
/// further than this the fog hides them, in meters
const VISIBLE: f32 = 150.0;

const WOOD: u32 = 0x004A3224;
const METAL: u32 = 0x00747080;
const DARK: u32 = 0x00201C28;
const PAPER: u32 = 0x00E8E4D8;
const RED: u32 = 0x00802424;
/// the light of the lamps that nobody holds
const WISP: u32 = 0x0090E0B0;
const WARM: u32 = 0x00F6DC96;

/// what the billboards say, the first ones are almost normal
const BILLBOARDS: [[&str; 2]; 9] = [
    ["TIRED?", "REST AREA 5 KM"],
    ["TIRED?", "REST AREA 5 KM"],
    ["DRIVE SAFELY", "SOMEONE WAITS"],
    ["TIRED?", "KEEP DRIVING"],
    ["HAVE YOU SEEN", "THIS ROAD"],
    ["YOU PASSED IT", "GO ON"],
    ["DO NOT WAKE", "THE DRIVER"],
    ["WE MISS YOU", "WE MISS YOU"],
    ["IT DREAMS", "BACK"],
];

/// size of what you hit when you walk into someone who stalks, in meters
const STALKER: f32 = 0.4;
/// they stop this close to you, and they don't care about you further than this, in meters
const STALK_CLOSE: f32 = 1.4;
const STALK_FROM: f32 = 26.0;
/// in meters per second
const STALK_SPEED: f32 = 1.5;

/// how a piece of a sight moves, everything starts again from time
#[derive(Clone, Copy)]
enum Motion {
    /// turns around the vertical, in turns per second
    Spin(f32),
    /// turns like a clock, looking at the road
    Roll(f32),
    /// goes up and down, how much and how fast
    Float(f32, f32),
    /// goes to the front and to the back, hanging from its origin, the same two numbers
    Swing(f32, f32),
    /// it grows and shrinks, like someone asleep
    Breathe,
    /// it closes for a moment, each one at its own time, and it doesn't let you get close
    Blink(f32),
    /// it only moves when nobody looks, `Sights::stalk` does it
    Stalk,
}

/// a part that moves, around the point where it is
struct Piece {
    model: Model,
    at: Vec3,
    /// where its front looks
    turn: Basis,
    motion: Motion,
}

impl Piece {
    fn draw(&self, screen: &mut Screen, view: &View, base: Vec3, time: f32) {
        let mut at = base + self.at;
        let moved = match self.motion {
            Motion::Swing(much, fast) => Basis::new(0.0, (time * fast).sin() * much),
            Motion::Breathe => {
                let k = 1.0 + (time * 0.55).sin() * 0.018;
                scaled(k)
            }
            Motion::Blink(own) => {
                let gap = view.eye - at;
                if (time * 0.21 + own).fract() < 0.05 || gap.length() < 17.0 {
                    return;
                }
                // they follow you
                Basis::new(gap.x.atan2(gap.z), 0.0)
            }
            Motion::Spin(speed) => Basis::new(time * speed * TAU, 0.0),
            Motion::Stalk => Basis::new(0.0, 0.0),
            Motion::Roll(speed) => roll(time * speed * TAU),
            Motion::Float(much, fast) => {
                at.y += (time * fast + self.at.x).sin() * much;
                Basis::new((time * fast * 0.3).sin() * 0.4, 0.0)
            }
        };
        screen.model(view, &self.model, at, &self.turn.turn(&moved));
    }
}

/// a turn around the direction it looks at
fn roll(angle: f32) -> Basis {
    let (sin, cos) = angle.sin_cos();
    Basis {
        right: vec3(cos, sin, 0.0),
        up: vec3(-sin, cos, 0.0),
        forward: vec3(0.0, 0.0, 1.0),
    }
}

/// what there can be in each land, the first ones could be real
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Billboard,
    Door,
    Television,
    Chairs,
    Lamp,
    Pylon,
    Circle,
    Giant,
    /// stairs that go up to nothing
    Stairs,
    Mailboxes,
    Windmill,
    /// a wall of cold drinks in the middle of nowhere
    Fridge,
    /// the roof of a house, the rest is under the water
    Drowned,
    /// a car that went into the water with the lights on
    Sunken,
    Pier,
    /// lamps of a street that isn't there anymore
    Lamps,
    /// lights that go up and down over the water
    Wisps,
    /// people with the water to their waist
    Bathers,
    Wheel,
    /// a wall of televisions
    Screens,
    TrafficLight,
    /// ribs of something very big, over the road
    Ribs,
    /// a house that hangs from the sky
    Hanging,
    /// furniture that goes around nothing
    Orbit,
    /// a head, half of it is still under the ground
    Head,
    /// people with suitcases who look at your car
    Hitchers,
    Piano,
    Laundry,
    /// a table with the dinner ready
    Dinner,
    /// houses that don't reach your knee
    Town,
    /// cars that fell from the sky, or that grow there
    Planted,
    Bath,
    Lift,
    Signs,
    Swings,
    Shoes,
    Clocks,
    Umbrellas,
    Whale,
    /// a room of a hospital without the room
    Beds,
    /// telephones in a row, one of them is for you
    Phones,
    Eyes,
    /// they only move when you don't look
    Mannequins,
    /// it is day on the other side
    Window,
    Carousel,
    /// the one that never comes to the shelter
    Bus,
    Well,
    /// one that fell, or a spare one
    Moon,
    /// they also move when you don't look, and someone has given them clothes
    Snowmen,
    /// someone inside a block of ice
    Frozen,
    /// small steps that leave the road and don't come back
    Footprints,
    /// a ball of glass with the shelter inside
    Globe,
    Greenhouse,
    /// your car, and what has grown through it
    Overgrown,
    /// one that didn't stop growing
    Flower,
    /// a car that didn't get further, it still has something you can use
    Broken,
    /// a cradle that someone is still rocking
    Cradle,
}

/// where the broken cars are, they are always the same
const BROKEN: [i32; 2] = [21, 45];
/// points of the marsh where there can be a pier. One of the endings needs it, so there is always one
const PIERS: [i32; 4] = [22, 23, 25, 26];

impl Kind {
    pub const ALL: [Kind; 57] = {
        use Kind::*;
        [
            Billboard,
            Door,
            Television,
            Chairs,
            Lamp,
            Pylon,
            Circle,
            Giant,
            Stairs,
            Mailboxes,
            Windmill,
            Fridge,
            Drowned,
            Sunken,
            Pier,
            Lamps,
            Wisps,
            Bathers,
            Wheel,
            Screens,
            TrafficLight,
            Ribs,
            Hanging,
            Orbit,
            Head,
            Hitchers,
            Piano,
            Laundry,
            Dinner,
            Town,
            Planted,
            Bath,
            Lift,
            Signs,
            Swings,
            Shoes,
            Clocks,
            Umbrellas,
            Whale,
            Beds,
            Phones,
            Eyes,
            Mannequins,
            Window,
            Carousel,
            Bus,
            Well,
            Moon,
            Snowmen,
            Frozen,
            Footprints,
            Globe,
            Greenhouse,
            Overgrown,
            Flower,
            Broken,
            Cradle,
        ]
    };
}

/// why you don't get close to some of them
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Far {
    Giant,
    Deep,
    People,
}

fn kinds(land: Biome) -> &'static [Kind] {
    use Kind::*;
    match land {
        Biome::Woods => &[
            Billboard, Lamp, Mailboxes, Pylon, Chairs, Television, Stairs, Door, Circle, Swings,
            Phones, Eyes, Signs, Shoes, Clocks, Hitchers, Window, Bus, Well, Cradle,
        ],
        Biome::Fields => &[
            Billboard, Windmill, Pylon, Television, Fridge, Chairs, Door, Stairs, Giant, Piano,
            Laundry, Dinner, Town, Swings, Planted, Hitchers, Mannequins, Window, Well,
        ],
        Biome::Marsh => &[
            Pier, Lamps, Sunken, Drowned, Wisps, Bathers, Television, Umbrellas, Whale, Giant,
            Bath, Shoes, Piano, Clocks, Lamps, Beds, Moon, Carousel,
        ],
        Biome::Wires => &[
            Pylon,
            TrafficLight,
            Screens,
            Wheel,
            Billboard,
            Lamp,
            Circle,
            Fridge,
            Hanging,
            Giant,
            Planted,
            Lift,
            Phones,
            Signs,
            Hitchers,
            Clocks,
            Carousel,
            Mannequins,
            Bus,
        ],
        Biome::Ash => &[
            Ribs, Hanging, Orbit, Head, Door, Giant, Circle, Chairs, Stairs, Screens, Beds, Dinner,
            Lift, Eyes, Town, Whale, Mannequins, Moon, Window, Bus,
        ],
        Biome::Frost => &[
            Lamp, Mailboxes, Door, Fridge, Piano, Clocks, Orbit, Swings, Shoes, Chairs, Window,
            Carousel, Television, Phones, Giant, Stairs, Snowmen, Frozen, Footprints, Globe,
        ],
        Biome::Bloom => &[
            Eyes, Head, Carousel, Beds, Dinner, Giant, Umbrellas, Bath, Mannequins, Moon, Swings,
            Television, Wheel, Clocks, Piano, Greenhouse, Overgrown, Flower,
        ],
    }
}

/// a point of the trip where a sight belongs
pub fn home(kind: Kind) -> Option<f32> {
    if kind == Kind::Broken {
        // asking for it gives the next one
        return Some((BROKEN[0] - 1) as f32 * SPACING - 1.0);
    }
    (1..70).map(|i| i as f32 * SPACING).find(|&z| {
        kinds(biome(z)).contains(&kind) && kinds(biome(z + SPACING * 3.0)).contains(&kind)
    })
}

/// one lonely thing next to the road, that shouldn't be there
pub struct Sight {
    index: i32,
    pub at: Vec3,
    /// there is something here that you don't want to touch
    pub far: Option<Far>,
    /// boards over the water: where, and how high
    pub boards: Option<(Wall, f32)>,
    /// how much space it needs without wheat around, in meters
    pub space: f32,
    /// one of the telephones rings
    pub rings: bool,
    model: Model,
    pub light: Option<Light>,
    pub walls: Vec<Wall>,
    pub crowd: Option<Crowd>,
    pieces: Vec<Piece>,
    /// when you held it, its pieces stay as they were then
    held: Option<f32>,
    figures: Vec<Figure>,
    pub television: Option<Television>,
    pub things: Vec<Thing>,
}

/// the ones around the player, built ahead and forgotten behind
#[derive(Default)]
pub struct Sights {
    pub near: Vec<Sight>,
    /// one that has been asked for, and where
    pub asked: Option<(i32, Kind)>,
}

impl Sights {
    /// where the giant is, if there is one
    #[cfg(test)]
    pub fn giant(&self) -> Option<Vec3> {
        let mut all = self.near.iter().flat_map(|sight| &sight.figures);
        all.find(|one| cast::GIANTS.contains(&one.who))
            .map(|one| one.at)
    }

    pub fn update(&mut self, z: f32) {
        let first = ((z - VISIBLE) / SPACING).ceil() as i32;
        let last = ((z + VISIBLE) / SPACING).floor() as i32;
        self.near.retain(|s| (first..=last).contains(&s.index));
        for index in first..=last {
            if let Some((_, kind)) = self.asked.filter(|asked| asked.0 == index) {
                if !self.near.iter().any(|s| s.index == index) {
                    self.near.push(Sight::new(index, kind));
                }
                continue;
            }
            let known = self.near.iter().any(|s| s.index == index);
            // the places have enough with their own things
            let busy =
                index.rem_euclid(PLACE_EVERY * 2) == 0 || barriers::is_near(index as f32 * SPACING);
            if !known && !busy {
                self.near.push(Sight::new(index, kind_at(index)));
            }
        }
    }

    /// where nothing can grow: some points, and how much space they need
    pub fn clear(&self) -> Vec<(Vec3, f32)> {
        let boards = self.near.iter().filter_map(|sight| sight.boards);
        let boards = boards.map(|(wall, high)| {
            let (x, z) = wall.center();
            (vec3(x, high, z), 5.0)
        });
        let sights = self.near.iter().map(|sight| (sight.at, sight.space));
        sights.chain(boards).collect()
    }

    /// put one of these ahead, the answer is its point of the trip
    pub fn ask(&mut self, kind: Kind, z: f32) -> f32 {
        let mut index = (z / SPACING).ceil() as i32 + 1;
        let busy = |index: i32| {
            let z = index as f32 * SPACING;
            let dry = kind == Kind::Pier && biome(z) == Biome::Marsh && shore(index).is_none();
            index.rem_euclid(PLACE_EVERY * 2) == 0 || barriers::is_near(z) || dry
        };
        while busy(index) {
            index += 1;
        }
        self.asked = Some((index, kind));
        self.near.clear();
        index as f32 * SPACING
    }

    #[cfg(test)]
    pub fn asked_at(&self) -> Option<f32> {
        self.asked.map(|asked| asked.0 as f32 * SPACING)
    }

    #[cfg(test)]
    pub fn at(&self, index: i32) -> Option<Vec3> {
        self.near.iter().find(|s| s.index == index).map(|s| s.at)
    }

    /// whoever is not being looked at comes closer, the answer is where they walk
    ///
    /// free says if someone can be at a point
    pub fn stalk(&mut self, view: &View, dt: f32, free: impl Fn(f32, f32) -> bool) -> Option<Vec3> {
        let mut heard = None;
        for sight in &mut self.near {
            for i in 0..sight.pieces.len() {
                let piece = &sight.pieces[i];
                let now = sight.at + piece.at;
                let mut gap = view.eye - now;
                gap.y = 0.0;
                let far = gap.length();
                let is_seen = is_seen(view, now);
                let near = (STALK_CLOSE..STALK_FROM).contains(&far);
                if !matches!(piece.motion, Motion::Stalk) || is_seen || !near {
                    continue;
                }
                let step = gap * (STALK_SPEED * dt / far);
                let next = now + step;
                let others = sight.pieces.iter().enumerate();
                let alone = others.filter(|other| other.0 != i).all(|(_, other)| {
                    let (dx, dz) = (sight.at.x + other.at.x, sight.at.z + other.at.z);
                    (dx - next.x).hypot(dz - next.z) > 0.75
                });
                if !alone || !free(next.x, next.z) {
                    continue;
                }
                let height = ground_height(next.x, next.z) - sight.at.y;
                let piece = &mut sight.pieces[i];
                piece.at = vec3(piece.at.x + step.x, height, piece.at.z + step.z);
                piece.turn = Basis::new(gap.x.atan2(gap.z), 0.0);
                sight.walls[i] = Wall::new(next, STALKER, STALKER);
                heard = Some(next);
            }
        }
        heard
    }

    /// stop the one that has a thing at this point
    pub fn hold(&mut self, at: Vec3, time: f32) {
        for sight in &mut self.near {
            if sight.things.iter().any(|thing| thing.at == at) {
                sight.held = Some(time);
            }
        }
    }

    /// what you held goes on when you stop looking at it
    pub fn let_go(&mut self, view: &View) {
        for sight in &mut self.near {
            if !is_seen(view, sight.at) {
                sight.held = None;
            }
        }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View, time: f32) {
        for sight in &self.near {
            let turn = Basis::new(0.0, 0.0);
            let time = sight.held.unwrap_or(time);
            screen.model(view, &sight.model, sight.at, &turn);
            for piece in &sight.pieces {
                piece.draw(screen, view, sight.at, time);
            }
            for thing in &sight.things {
                screen.model(view, &thing.model, thing.at, &turn);
            }
            for figure in &sight.figures {
                figure.draw(screen, view);
            }
        }
    }
}

/// true if a point is in front of the eyes, or almost. The height doesn't matter
fn is_seen(view: &View, at: Vec3) -> bool {
    let mut gap = at - view.eye;
    gap.y = 0.0;
    let seen = view.basis.undo(gap);
    seen.z > 0.0 && seen.x.abs() < seen.z * 1.3 + 0.6
}

/// which one there is at each point
fn kind_at(index: i32) -> Kind {
    if BROKEN.contains(&index) {
        return Kind::Broken;
    }
    if PIERS.contains(&index) {
        // the first one with water, starting from a different one in each trip
        let start = (salted(0, 104) * (PIERS.len() as f32 - 0.01)) as usize;
        let mut turns = PIERS.iter().cycle().skip(start).take(PIERS.len());
        if turns.find(|&&one| shore(one).is_some()) == Some(&index) {
            return Kind::Pier;
        }
    }
    let z = index as f32 * SPACING;
    // each one is different from the one before, and the first kilometer could be real
    let all = kinds(biome(z));
    let real = if strangeness(z) < 0.12 { 5 } else { all.len() };
    let start = (salted(index.div_euclid(real as i32), 102) * 16.0) as i32;
    let kind = all[(start + index * 7).rem_euclid(real as i32) as usize];
    // you need to be able to get out of the car near the places
    let next_to_place = matches!(index.rem_euclid(PLACE_EVERY * 2), 1 | 2 | 7);
    if next_to_place
        && matches!(
            kind,
            Kind::Circle | Kind::Giant | Kind::Hitchers | Kind::Bathers
        )
    {
        Kind::Lamp
    } else if kind == Kind::Pier && shore(index).is_none() {
        // there is no water to look at
        Kind::Lamps
    } else {
        kind
    }
}

/// where a pier starts: the side of the road, and how far the water is. It needs it close
fn shore(index: i32) -> Option<(f32, f32)> {
    let z = index as f32 * SPACING;
    let side = side_of(index);
    let steps = (10..36).map(|i| i as f32 * 0.5);
    [side, -side]
        .into_iter()
        .flat_map(|side| steps.clone().map(move |away| (side, away)))
        .find(|(side, away)| {
            // the boards start before the water in all their width
            let x = road_center(z) + side * away;
            [-1.0, 0.0, 1.0].iter().any(|along| is_deep(x, z + along))
        })
}

fn side_of(index: i32) -> f32 {
    if salted(index, 100) < 0.5 { -1.0 } else { 1.0 }
}

impl Sight {
    fn new(index: i32, kind: Kind) -> Sight {
        let z = index as f32 * SPACING;
        let strange = strangeness(z);
        let random = |salt| salted(index, salt);
        let shore = shore(index).filter(|_| kind == Kind::Pier);
        let side = shore.map_or(side_of(index), |shore| shore.0);
        // towards the road
        let turn = Basis::new(-side * 1.9, 0.0);

        let mut model = Model::default();
        let mut light = None;
        // from here on, everything is relative to the point where the sight is
        let mut walls: Vec<Wall> = Vec::new();
        let mut members = Vec::new();
        let mut television = None;
        // where they are is also relative until the end
        let mut figures: Vec<Figure> = Vec::new();
        let square = |x: f32, z: f32, size: f32| Wall::new(vec3(x, 0.0, z), size, size);
        let mut away = 8.0 + random(101) * 5.0;
        let mut pieces: Vec<Piece> = Vec::new();
        let mut things: Vec<Thing> = Vec::new();
        let mut far = None;
        let mut boards = None;
        let still = Basis::new(0.0, 0.0);
        // over the road there is only air
        let mut on_road = false;
        // some of them float, or sink
        let mut lift = -0.05;
        // from some point on, nothing has the size it should
        let k = if random(103) < strange * 0.6 {
            5.0
        } else {
            1.0
        };

        match kind {
            Kind::Billboard => {
                billboard(&mut model, index, strange);
                walls.extend([-2.0, 2.0].map(|x| square(x, 0.0, 0.2)));
            }
            Kind::Door => {
                door(&mut model, k);
                let half = turn.right * (0.6 * k);
                walls.extend(row(-half, half, 0.16 * k));
            }
            Kind::Television => {
                model.soft_block(Vec3::default(), vec3(0.95, 0.42, 0.5), 0.02, BOARDS | WOOD);
                let top = vec3(0.0, 0.42, 0.0);
                television = Some(Television::new(index, &mut model, top, -side * 1.9));
                walls.push(square(0.0, 0.0, 0.75));
            }
            Kind::Chairs => {
                chairs(&mut model, &turn, k, &mut walls);
                if k == 1.0 {
                    for i in 0..12 {
                        let at = turn.apply(chair_at(i)) + vec3(0.0, 0.4, 0.0);
                        let lines = &[
                            "you wait. everyone here is waiting.",
                            "you don't remember what for.",
                        ];
                        things.push(seat(at, -side * 1.9, lines));
                    }
                } else {
                    things.push(look(
                        turn.apply(vec3(-0.2, 0.0, 0.2) * (k * 3.0)) + vec3(0.0, 1.2, 0.0),
                        "touch it",
                        &["it is your size. you are not."],
                    ));
                }
            }
            Kind::Lamp => {
                away = 4.2;
                walls.push(square(0.0, 0.0, 0.22));
                model.add(&furniture::street_lamp(), Vec3::default(), &turn);
                let lamp = vec3(-side * 1.2, 4.75, 0.0);
                light = Some((lamp, vec3(1.4, 1.1, 0.6), 15.0));
            }
            Kind::Pylon => {
                away = 30.0;
                pylon(&mut model);
                for x in [-2.6, 2.6] {
                    walls.extend([-2.6, 2.6].map(|z| square(x, z, 0.4)));
                }
            }
            Kind::Circle => circle(&mut model, &mut members, strange),
            Kind::Stairs => {
                let steps = 9 + (strange * 14.0) as i32;
                model.add(
                    &furniture::stairs(steps),
                    Vec3::default(),
                    &Basis::new(0.0, 0.0),
                );
                let end = turn.forward * (steps as f32 * -0.26);
                walls.extend(row(Vec3::default(), end, 0.9));
                things.push(look(
                    vec3(0.0, 1.0, 0.0) + turn.forward * 0.4,
                    "count the steps",
                    &["one less than when you started counting."],
                ));
            }
            Kind::Mailboxes => {
                away = 4.6;
                mailboxes(&mut model);
                walls.extend(row(turn.right * -1.1, turn.right * 1.1, 0.25));
                things.push(look(
                    vec3(0.0, 1.1, 0.0),
                    "open one",
                    &[
                        "a letter for you. it is only the envelope.",
                        "it was sent tomorrow.",
                    ],
                ));
            }
            Kind::Windmill => {
                away = 24.0 + random(107) * 6.0;
                windmill(&mut model);
                let mut sails = Model::default();
                for i in 0..4 {
                    let turn = roll(i as f32 * TAU / 4.0);
                    sails.add(&sail(), Vec3::default(), &turn);
                }
                pieces.push(Piece {
                    model: sails,
                    at: vec3(0.0, 11.0, 0.0) + turn.forward * 2.3,
                    turn,
                    // the wind blows from the other side as it gets strange
                    motion: Motion::Roll(if strange > 0.2 { -0.07 } else { 0.05 }),
                });
                walls.push(square(0.0, 0.0, 5.6));
                light = Some((
                    vec3(0.0, 5.0, 0.0) + turn.forward * 2.7,
                    vec3(0.9, 0.7, 0.35),
                    9.0,
                ));
            }
            Kind::Fridge => {
                model.add(&furniture::fridge(3), Vec3::default(), &turn);
                walls.extend(row(turn.right * -1.0, turn.right * 1.0, 0.7));
                let cold = vec3(0.0, 1.3, 0.0) + turn.forward * 0.9;
                light = Some((cold, vec3(0.5, 0.75, 0.8), 8.0));
                things.push(look(
                    vec3(0.0, 1.2, 0.0) + turn.forward * 0.4,
                    "open it",
                    &[
                        "all the bottles are full of the same water.",
                        "it tastes like rain.",
                    ],
                ));
            }
            Kind::Drowned => {
                away = 17.0;
                lift = -1.6;
                far = Some(Far::Deep);
                drowned_house(&mut model, side);
                walls.push(square(0.0, 0.0, 6.4));
                let window = vec3(-side * 3.6, 2.4, 0.0);
                light = Some((window, vec3(1.1, 0.8, 0.4), 13.0));
            }
            Kind::Sunken => {
                away = 9.5;
                lift = -0.75;
                let down = Basis::new(side * 1.9, -0.42);
                model.add(
                    &crate::car::outside(crate::car::RED),
                    vec3(0.0, 0.55, 0.0),
                    &down,
                );
                walls.extend(row(down.forward * -1.4, down.forward * 1.4, 1.5));
                let lamp = down.forward * 2.6 + vec3(0.0, 0.9, 0.0);
                light = Some((lamp, vec3(1.0, 0.9, 0.55), 9.0));
                things.push(look(
                    vec3(-side * 1.3, 1.6, 0.0),
                    "look inside",
                    &[
                        "it is dry inside.",
                        "someone has left the radio on. it is your song.",
                    ],
                ));
            }
            Kind::Pier => {
                away = 7.0;
                pier(&mut model, side);
                boards = Some((Wall::new(vec3(side * 4.0, 0.0, 0.0), 9.6, 2.1), 0.27));
                pieces.push(Piece {
                    model: boat(),
                    at: vec3(side * 9.4, -0.02, 1.9),
                    turn: Basis::new(0.4, 0.0),
                    motion: Motion::Float(0.05, 1.1),
                });
                for z in [-0.95, 0.95] {
                    walls.extend((0..5).map(|i| square(side * (0.4 + i as f32 * 2.1), z, 0.14)));
                }
                let lamp = vec3(side * 8.8, 2.1, -0.9);
                light = Some((lamp, vec3(0.9, 0.75, 0.4), 11.0));
                things.push(Thing {
                    at: vec3(side * 7.4, 0.8, 1.2),
                    action: Use::Lean,
                    prompt: "look at the water",
                    model: Model::default(),
                });
            }
            Kind::Lamps => {
                away = 8.0;
                lift = -2.0;
                let lamp = furniture::street_lamp();
                for i in 0..5 {
                    let i = i as f32;
                    let at = vec3(side * (i * 6.5), -i * 0.55, i * 5.0 - 6.0);
                    model.add(&lamp, at, &Basis::new(side * 1.2, 0.05 * (i - 2.0)));
                    walls.push(square(at.x, at.z, 0.25));
                }
                light = Some((vec3(side * 1.0, 4.7, -5.6), vec3(1.0, 0.95, 0.6), 17.0));
            }
            Kind::Wisps => {
                away = 11.0;
                for i in 0..9 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let at = vec3(own(110) * 13.0, 0.9 + own(111) * 1.1, own(112) * 13.0);
                    let mut ball = Model::default();
                    let size = 0.05 + (own(113) + 0.5) * 0.06;
                    ball.ball(Vec3::default(), vec3(size, size, size), 6, GLOW | WISP);
                    pieces.push(Piece {
                        model: ball,
                        at,
                        turn: Basis::new(0.0, 0.0),
                        motion: Motion::Float(0.35, 0.7 + own(114) * 0.5),
                    });
                }
                light = Some((vec3(0.0, 1.0, 0.0), vec3(0.3, 0.75, 0.55), 12.0));
            }
            Kind::Bathers => {
                away = 13.0;
                lift = -0.95;
                far = Some(Far::People);
                for i in 0..6 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let at = vec3(own(115) * 9.0, 0.0, i as f32 * 2.0 - 5.0);
                    figures.push(Figure {
                        who: cast::ALL[(i + index).rem_euclid(cast::NORMAL as i32) as usize],
                        at,
                        height: 1.75,
                        looking: Some(vec3(side * 60.0, 0.0, 0.0)),
                    });
                    walls.push(square(at.x, at.z, 0.45));
                }
                // one of them has heard you
                figures[2].looking = None;
                // without it nobody sees them from the road
                light = Some((vec3(-side * 3.0, 2.6, 0.0), vec3(0.7, 0.95, 0.85), 14.0));
            }
            Kind::Wheel => {
                away = 34.0;
                for x in [-1.0, 1.0] {
                    let x = turn.forward * (x * 1.5);
                    for k in [-1.0, 1.0] {
                        let foot = x + turn.right * (k * 5.5);
                        model.stick(foot, x + vec3(0.0, 13.0, 0.0), (0.3, 0.22), 5, DARK);
                        walls.push(square(foot.x, foot.z, 0.7));
                    }
                }
                pieces.push(Piece {
                    model: ferris_wheel(),
                    at: vec3(0.0, 13.0, 0.0),
                    turn,
                    motion: Motion::Roll(0.018),
                });
                light = Some((
                    vec3(0.0, 9.0, 0.0) + turn.forward * 4.0,
                    vec3(1.0, 0.5, 0.35),
                    20.0,
                ));
            }
            Kind::Screens => {
                screens(&mut model, &turn);
                walls.extend(row(turn.right * -1.5, turn.right * 1.5, 0.5));
                let front = vec3(0.0, 1.2, 0.0) + turn.forward * 1.2;
                light = Some((front, vec3(0.35, 0.45, 0.5), 9.0));
                things.push(look(
                    vec3(0.0, 1.2, 0.0) + turn.forward * 0.5,
                    "watch",
                    &[
                        "the same road in all of them.",
                        "in one of them the car is empty.",
                    ],
                ));
            }
            Kind::TrafficLight => {
                away = 3.4;
                traffic_light(&mut model, side, strange);
                walls.push(square(0.0, 0.0, 0.2));
                light = Some((vec3(-side * 3.2, 4.4, -0.6), vec3(1.4, 0.2, 0.15), 14.0));
            }
            Kind::Ribs => {
                on_road = true;
                for i in 0..6 {
                    let z = i as f32 * 5.0 - 12.5;
                    let size = 1.0 - (i as f32 - 2.5).abs() * 0.1;
                    let center = road_center(index as f32 * SPACING + z)
                        - road_center(index as f32 * SPACING);
                    for side in [-1.0, 1.0] {
                        rib(&mut model, vec3(center, 0.0, z), side, size);
                        walls.push(square(center + side * 5.9 * size, z, 1.1));
                    }
                }
            }
            Kind::Hanging => {
                away = 19.0;
                let mut house = Model::default();
                small_house(&mut house);
                pieces.push(Piece {
                    model: house,
                    at: vec3(0.0, 12.5, 0.0),
                    // the roof is where the floor should be
                    turn: Basis {
                        right: turn.right,
                        up: -UP,
                        forward: -turn.forward,
                    },
                    motion: Motion::Float(0.5, 0.35),
                });
                light = Some((
                    vec3(0.0, 8.0, 0.0) + turn.forward * 3.0,
                    vec3(1.0, 0.75, 0.4),
                    15.0,
                ));
            }
            Kind::Orbit => {
                away = 13.0;
                let around = [
                    furniture::chair(),
                    furniture::table_lamp(),
                    furniture::clock(),
                    furniture::chair(),
                    furniture::drawers(1.0, 0.8, 3),
                    furniture::picture(2),
                    furniture::chair(),
                ];
                let mut ring = Model::default();
                for (i, one) in around.iter().enumerate() {
                    let angle = i as f32 / around.len() as f32 * TAU;
                    let out = vec3(angle.sin(), 0.0, angle.cos());
                    let high = vec3(0.0, 1.6 + (i % 3) as f32 * 0.8, 0.0);
                    let tilt = Basis::new(angle, 0.5 - (i % 4) as f32 * 0.35);
                    ring.add(one, out * 2.9 + high, &tilt);
                }
                pieces.push(Piece {
                    model: ring,
                    at: Vec3::default(),
                    turn: Basis::new(0.0, 0.0),
                    motion: Motion::Spin(0.03),
                });
                light = Some((vec3(0.0, 2.2, 0.0), vec3(1.1, 0.8, 0.45), 10.0));
            }
            Kind::Hitchers => {
                away = 6.5;
                for i in 0..4 {
                    let at = vec3(-side * salted(i, 384) * 0.9, 0.0, i as f32 * 1.15 - 1.7);
                    members.push(at);
                    let color = [0x00604028, 0x00404C60, 0x00702C30][i as usize % 3];
                    let bag = at + vec3(-side * 0.45, 0.05, 0.4);
                    let lean = Basis::new(salted(i, 385) * 2.0, 0.0);
                    model.add(&oddities::suitcase(color), bag, &lean);
                    walls.push(square(bag.x, bag.z, 0.4));
                }
                let words: [&[&str]; 3] = [&["ANYWHERE", "PLEASE"], &["OUT"], &["NOT HERE"]];
                let sign = oddities::cardboard(words[index.rem_euclid(3) as usize]);
                // for the ones who arrive
                let to_car = Basis::new(std::f32::consts::PI + side * 0.35, 0.0);
                model.add(&sign, vec3(-side * 1.2, 0.0, -2.6), &to_car);
                walls.push(square(-side * 1.2, -2.6, 0.8));
                light = Some((vec3(-side, 1.6, -2.0), vec3(0.5, 0.4, 0.25), 7.0));
            }
            Kind::Piano => {
                away = 7.5;
                model.add(&oddities::piano(), Vec3::default(), &turn);
                let chair = turn.apply(vec3(0.1, 0.0, 0.95));
                let to_keys = Basis::new(-side * 1.9 + std::f32::consts::PI, 0.0);
                model.add(&furniture::chair(), chair, &to_keys);
                walls.push(square(chair.x, chair.z, 0.42));
                for z in [0.0, 0.3] {
                    let line = turn.forward * z;
                    let half = turn.right * 0.6;
                    walls.extend(row(line - half, line + half, 0.4));
                }
                let flame = turn.apply(vec3(-0.55, 1.5, 0.2));
                light = Some((flame, vec3(0.8, 0.55, 0.25), 7.0));
                things.push(Thing {
                    at: turn.apply(vec3(0.0, 0.8, 0.4)),
                    action: Use::Keys,
                    prompt: "play something",
                    model: Model::default(),
                });
            }
            Kind::Laundry => {
                away = 9.0;
                model.add(&oddities::laundry(), Vec3::default(), &turn);
                walls.extend([-3.0, 3.0].map(|x| {
                    let foot = turn.right * x;
                    square(foot.x, foot.z, 0.15)
                }));
                things.push(look(
                    vec3(0.0, 1.5, 0.0) + turn.forward * 0.3,
                    "touch the clothes",
                    &[
                        "all of them are your size.",
                        "they are wet, and it hasn't rained.",
                        "the dress is not yours. the dress is new.",
                    ],
                ));
            }
            Kind::Dinner => {
                away = 9.0;
                let table = furniture::table(vec3(1.9, 0.75, 1.1));
                model.add(&table, Vec3::default(), &turn);
                // a cloth that falls on every side
                let mut cloth = Model::default();
                cloth.block(vec3(0.0, 0.745, 0.0), vec3(2.0, 0.008, 1.2), PAPER);
                for (x, z, wide, deep) in [
                    (0.0, -0.6, 2.0, 0.01),
                    (0.0, 0.6, 2.0, 0.01),
                    (-1.0, 0.0, 0.01, 1.2),
                    (1.0, 0.0, 0.01, 1.2),
                ] {
                    cloth.block(vec3(x, 0.5, z), vec3(wide, 0.25, deep), PAPER);
                }
                model.add(&cloth, Vec3::default(), &turn);
                walls.extend(row(turn.right * -0.6, turn.right * 0.6, 0.9));
                for (x, z, heading) in [
                    (-0.45, -0.95, 0.0),
                    (0.45, -0.95, 0.0),
                    (-0.45, 0.95, 1.0),
                    (0.45, 0.95, 1.0),
                ] {
                    let heading = heading * std::f32::consts::PI - side * 1.9;
                    let at = turn.apply(vec3(x, 0.0, z));
                    model.add(&furniture::chair(), at, &Basis::new(heading, 0.0));
                    walls.push(square(at.x, at.z, 0.42));
                    let plate = turn.apply(vec3(x, 0.755, z * 0.36));
                    let shape = [(0.07, 0.0), (0.13, 0.02), (0.06, 0.008), (0.0, 0.008)];
                    model.turned(plate, &shape, 12, PAINT | 0x00607088);
                    let lines = &[
                        "there are four plates. this one is yours.",
                        "nobody starts to eat.",
                    ];
                    things.push(seat(at + vec3(0.0, 0.45, 0.0), heading, lines));
                }
                // it hangs from the night
                model.add(&furniture::hanging_lamp(14.0), vec3(0.0, 1.9, 0.0), &still);
                light = Some((vec3(0.0, 1.75, 0.0), vec3(1.3, 0.95, 0.5), 10.0));
            }
            Kind::Town => {
                away = 9.0;
                let mut house = Model::default();
                small_house(&mut house);
                for i in 0..15 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let at = vec3((i % 5) as f32 * 1.7 - 3.4, 0.03, (i / 5) as f32 * 2.0 - 2.0);
                    let at = at + vec3(own(386) * 0.4, 0.0, own(387) * 0.5);
                    let size = scaled(0.12 + own(388) * 0.05);
                    let lean = Basis::new(own(389) * 0.6, 0.0).turn(&size);
                    model.add(&house, at, &lean);
                    walls.push(square(at.x, at.z, 0.6));
                }
                light = Some((vec3(0.0, 0.7, 0.0), vec3(0.9, 0.7, 0.35), 6.5));
                things.push(look(
                    vec3(-side * 3.4, 0.4, 0.0),
                    "look through a window",
                    &[
                        "there is a table, and a lamp, and someone very small.",
                        "they are looking through the window at something smaller.",
                    ],
                ));
            }
            Kind::Planted => {
                away = 12.0;
                for i in 0..3 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let color = [0x00584C62, crate::car::RED, 0x00305C98][i as usize];
                    let at = vec3(own(390) * 1.5, 1.3, i as f32 * 3.6 - 3.6);
                    let down = Basis::new(own(391) * 1.2, -1.32 + own(392) * 0.3);
                    model.add(&crate::car::outside(color), at, &down);
                    for lean in [-0.45, 0.45] {
                        let part = at + Basis::new(own(391) * 1.2, 0.0).forward * lean;
                        walls.extend(row(part - down.right * 0.4, part + down.right * 0.4, 1.7));
                    }
                }
                things.push(look(
                    vec3(-side * 1.0, 1.4, -1.5),
                    "look inside",
                    &[
                        "the seat belt is fastened. there is nobody in it.",
                        "the counter says 0412.",
                    ],
                ));
            }
            Kind::Cradle => {
                away = 6.0;
                pieces.push(Piece {
                    model: oddities::cradle(),
                    at: Vec3::default(),
                    turn,
                    motion: Motion::Swing(0.07, 1.8),
                });
                walls.extend(row(turn.forward * -0.5, turn.forward * 0.5, 0.6));
                light = Some((vec3(0.0, 1.8, 0.0), vec3(0.6, 0.5, 0.35), 7.0));
                things.push(Thing {
                    at: vec3(0.0, 0.8, 0.0),
                    action: Use::Hold(&[
                        "the mattress is warm.",
                        "you hold it. it waits until you look away.",
                    ]),
                    prompt: "hold the cradle",
                    model: Model::default(),
                });
            }
            Kind::Bath => {
                away = 7.0;
                let across = Basis::new(0.5, 0.0);
                model.add(&oddities::bath(), Vec3::default(), &across);
                walls.extend(row(across.forward * -0.5, across.forward * 0.5, 0.8));
                light = Some((vec3(0.0, 1.5, 0.0), vec3(0.45, 0.6, 0.6), 7.0));
                things.push(look(
                    vec3(0.0, 0.65, 0.0),
                    "touch the water",
                    &[
                        "it is warm.",
                        "someone has just got out. there are no steps.",
                    ],
                ));
            }
            Kind::Lift => {
                away = 8.0;
                model.add(&oddities::lift(), Vec3::default(), &turn);
                let back = turn.forward * -0.75;
                walls.extend(row(back - turn.right * 0.7, back + turn.right * 0.7, 1.4));
                let front = vec3(0.0, 1.4, 0.0) + turn.forward * 0.8;
                light = Some((front, vec3(0.9, 0.7, 0.4), 7.0));
                things.push(look(
                    turn.apply(vec3(0.9, 1.15, 0.0)),
                    "call it",
                    &[
                        "you hear it come up. it comes from very far down.",
                        "it stops here. something inside is out of breath.",
                        "the doors don't open.",
                    ],
                ));
            }
            Kind::Signs => {
                away = 4.4;
                let to_car = Basis::new(std::f32::consts::PI + side * 0.5, 0.0);
                model.add(&oddities::signs(), Vec3::default(), &to_car);
                walls.extend(row(to_car.right * -1.1, to_car.right * 1.1, 0.4));
                things.push(look(
                    vec3(0.0, 1.7, 0.0),
                    "read them",
                    &[
                        "all of them point to different places.",
                        "all of them are the place where you are standing.",
                    ],
                ));
            }
            Kind::Swings => {
                away = 9.0;
                model.add(&oddities::swing_frame(), Vec3::default(), &turn);
                let front = vec3(0.0, 2.7, 0.0) + turn.forward * 1.5;
                light = Some((front, vec3(0.6, 0.65, 0.6), 9.0));
                for (x, motion) in [
                    (-0.75, Motion::Swing(0.5, 2.2)),
                    (0.75, Motion::Swing(0.015, 1.3)),
                ] {
                    pieces.push(Piece {
                        model: oddities::swing(),
                        at: vec3(0.0, 2.4, 0.0) + turn.right * x,
                        turn,
                        motion,
                    });
                }
                for x in [-1.8, 1.8] {
                    for z in [-0.75, 0.75] {
                        let foot = turn.apply(vec3(x, 0.0, z));
                        walls.push(square(foot.x, foot.z, 0.12));
                    }
                }
                things.push(look(
                    vec3(0.0, 1.2, 0.0) + turn.right * -0.75 + turn.forward * 0.5,
                    "stop it",
                    &[
                        "you hold the chain until it is still.",
                        "when you let it go it starts again. higher.",
                    ],
                ));
            }
            Kind::Shoes => {
                away = 3.6;
                let across = Basis::new(-side * std::f32::consts::FRAC_PI_2, 0.0);
                model.add(&oddities::shoes(), vec3(0.0, 0.06, 0.0), &across);
                things.push(look(
                    vec3(0.0, 0.3, 0.0),
                    "look at the shoes",
                    &[
                        "nine pairs, very tidy, looking at the road.",
                        "you look at your feet. just in case.",
                    ],
                ));
            }
            Kind::Clocks => {
                away = 7.0;
                model.add(&oddities::clocks(), Vec3::default(), &turn);
                let behind = turn.forward * -0.1;
                walls.extend(row(
                    behind - turn.right * 2.1,
                    behind + turn.right * 2.1,
                    0.2,
                ));
                let front = vec3(0.0, 2.4, 0.0) + turn.forward * 1.4;
                light = Some((front, vec3(0.7, 0.55, 0.35), 7.0));
                things.push(look(
                    vec3(0.0, 1.5, 0.0) + turn.forward * 0.2,
                    "listen",
                    &[
                        "they don't tick. they breathe in at the same time.",
                        "it is 4:12.",
                    ],
                ));
            }
            Kind::Umbrellas => {
                away = 8.0;
                for i in 0..9 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let color = [0x00302C38, 0x00702C30, 0x00404C60][i as usize % 3];
                    pieces.push(Piece {
                        model: oddities::umbrella(color),
                        at: vec3(own(393) * 9.0, 1.3 + (own(394) + 0.5) * 2.6, own(395) * 9.0),
                        turn: Basis::new(own(396) * 6.0, own(397) * 0.35),
                        motion: Motion::Float(0.13, 0.7 + own(398) * 0.4),
                    });
                }
                light = Some((vec3(0.0, 1.2, 0.0), vec3(0.45, 0.5, 0.6), 11.0));
                things.push(look(
                    vec3(0.0, 1.6, 0.0),
                    "hold one",
                    &["there is already a hand on it.", "you let it go."],
                ));
            }
            Kind::Whale => {
                away = 12.0;
                let along = Basis::new(-side * 0.35, 0.0);
                pieces.push(Piece {
                    model: oddities::whale(),
                    at: vec3(0.0, -0.1, 0.0),
                    turn: along,
                    motion: Motion::Breathe,
                });
                walls.extend(row(along.forward * -4.5, along.forward * 4.0, 2.8));
                light = Some((vec3(-side * 3.4, 2.2, 2.5), vec3(0.5, 0.6, 0.7), 11.0));
                things.push(look(
                    along.apply(vec3(-side * 1.7, 1.2, 1.5)),
                    "touch it",
                    &[
                        "it is warm. it breathes once every minute.",
                        "the sea is 412 kilometers from here.",
                        "it was looking for it too.",
                    ],
                ));
            }
            Kind::Beds => {
                away = 9.0;
                for i in 0..6 {
                    let at =
                        turn.apply(vec3((i % 3) as f32 * 2.3 - 2.3, 0.0, (i / 3) as f32 * -3.2));
                    model.add(&furniture::bed(), at, &turn);
                    walls.extend(row(at - turn.forward * 0.4, at + turn.forward * 0.4, 1.4));
                }
                model.add(&furniture::hanging_lamp(14.0), vec3(0.0, 2.25, 0.0), &still);
                light = Some((vec3(0.0, 2.1, 0.0), vec3(0.75, 0.85, 0.8), 10.0));
                things.push(look(
                    turn.apply(vec3(0.0, 0.7, 1.1)),
                    "look at the bed",
                    &[
                        "there is a card with your name on it.",
                        "'he hasn't woken up yet. talk to him.'",
                    ],
                ));
            }
            Kind::Phones => {
                away = 5.6;
                for i in 0..5 {
                    let at = vec3(0.0, 0.0, i as f32 * 1.7 - 3.4);
                    let to_road = Basis::new(-side * std::f32::consts::FRAC_PI_2, 0.0);
                    model.add(&furniture::booth(), at, &to_road);
                    walls.push(square(at.x + side * 0.1, at.z, 1.0));
                }
                light = Some((vec3(-side * 0.8, 2.2, 0.0), vec3(0.8, 0.9, 0.9), 9.0));
                things.push(look(
                    vec3(-side * 0.5, 1.4, 1.7),
                    "answer this one",
                    &[
                        "'can you pass the phone to the one next to you?'",
                        "you look. there is nobody next to you.",
                        "'thank you', says the voice.",
                    ],
                ));
            }
            Kind::Eyes => {
                away = 18.0;
                for i in 0..16 {
                    let own = |salt| salted(index * 16 + i, salt);
                    let at = vec3(
                        own(400) * side * 9.0,
                        0.7 + own(401) * 2.6,
                        own(402) * 26.0 - 13.0,
                    );
                    pieces.push(Piece {
                        model: oddities::eyes(0.1 + own(403) * 0.12),
                        at,
                        turn: still,
                        motion: Motion::Blink(own(404)),
                    });
                }
            }
            Kind::Mannequins => {
                away = 9.0;
                for i in 0..5 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let at = vec3(own(405) * 3.0, 0.0, i as f32 * 1.7 - 3.4);
                    // `stalk` needs the walls in the same order
                    walls.push(square(at.x, at.z, STALKER));
                    pieces.push(Piece {
                        model: oddities::mannequin(i),
                        at,
                        turn: Basis::new(-side * 1.6 + own(406) * 0.8, 0.0),
                        motion: Motion::Stalk,
                    });
                }
            }
            Kind::Window => {
                away = 7.0;
                model.add(&oddities::window(), Vec3::default(), &turn);
                walls.extend(row(turn.right * -1.0, turn.right * 1.0, 0.4));
                let front = vec3(0.0, 1.6, 0.0) + turn.forward * 0.8;
                light = Some((front, vec3(0.75, 0.95, 1.05), 8.0));
                things.push(look(
                    vec3(0.0, 1.5, 0.0) + turn.forward * 0.15,
                    "look through it",
                    &[
                        "it is morning there. someone is hanging out the clothes.",
                        "they wave at you to come in.",
                        "it doesn't open from this side.",
                    ],
                ));
            }
            Kind::Carousel => {
                away = 11.0;
                pieces.push(Piece {
                    model: oddities::carousel(),
                    at: Vec3::default(),
                    turn: still,
                    motion: Motion::Spin(0.035),
                });
                walls.push(square(0.0, 0.0, 4.6));
                walls.extend(row(vec3(-1.4, 0.0, 0.0), vec3(1.4, 0.0, 0.0), 3.0));
                walls.extend(row(vec3(0.0, 0.0, -1.4), vec3(0.0, 0.0, 1.4), 3.0));
                light = Some((vec3(-side * 3.4, 2.6, 0.0), vec3(1.1, 0.8, 0.4), 12.0));
                things.push(look(
                    vec3(-side * 2.9, 1.2, 0.0),
                    "count the horses",
                    &[
                        "seven. there is a place for eight.",
                        "the eighth has been walking next to the car for a while.",
                    ],
                ));
            }
            Kind::Bus => {
                away = 6.6;
                // it was going the same way as you
                let along = Basis::new(-side * std::f32::consts::FRAC_PI_2, 0.0);
                model.add(&oddities::bus(), Vec3::default(), &along);
                for i in 0..5 {
                    let seat = vec3(-3.1 + i as f32 * 1.16, 0.42, 0.1);
                    figures.push(Figure {
                        who: cast::ALL[(i + index).rem_euclid(cast::NORMAL as i32) as usize],
                        at: along.apply(seat),
                        height: 1.72,
                        looking: None,
                    });
                }
                walls.extend(row(along.right * -3.1, along.right * 3.1, 2.5));
                light = Some((along.apply(vec3(0.0, 2.3, 1.7)), vec3(0.45, 0.36, 0.2), 9.0));
                things.push(look(
                    along.apply(vec3(3.3, 1.5, 1.2)),
                    "get on",
                    &[
                        "'not today', says the driver. 'you came by car.'",
                        "all of them have a ticket with your name.",
                    ],
                ));
            }
            Kind::Well => {
                away = 7.5;
                model.add(&oddities::well(), Vec3::default(), &turn);
                walls.push(square(0.0, 0.0, 1.8));
                light = Some((vec3(0.0, 1.3, 0.0), vec3(0.9, 0.65, 0.3), 6.0));
                things.push(look(
                    vec3(0.0, 1.0, 0.0) + turn.forward * 0.5,
                    "look down",
                    &[
                        "there is a light at the bottom, and a road.",
                        "a car goes by, very small. it is yours.",
                    ],
                ));
            }
            Kind::Moon => {
                away = 13.0;
                model.add(&oddities::moon(), Vec3::default(), &turn);
                walls.extend(row(vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), 4.6));
                walls.extend(row(vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 1.0), 4.6));
                // the ladder, the bucket and the ropes
                for (x, z) in [(0.4, 3.5), (0.8, 4.0), (-2.7, 2.7), (2.9, 2.7)] {
                    walls.push(Wall::new(turn.apply(vec3(x, 0.0, z)), 0.9, 0.9));
                }
                let front = vec3(0.0, 3.0, 0.0) + turn.forward * 4.6;
                light = Some((front, vec3(0.75, 0.75, 0.68), 16.0));
                things.push(look(
                    turn.apply(vec3(-0.9, 1.4, 2.9)),
                    "touch it",
                    &[
                        "paper and wire. the paint is wet.",
                        "then what is that one up there?",
                    ],
                ));
            }
            Kind::Snowmen => {
                away = 9.0;
                // one for each of you, and one more
                for i in 0..4 {
                    let own = |salt| salted(index * 16 + i, salt) - 0.5;
                    let at = vec3(own(405) * 2.4, 0.0, i as f32 * 1.9 - 2.8);
                    // `stalk` needs the walls in the same order
                    walls.push(square(at.x, at.z, 0.62));
                    pieces.push(Piece {
                        model: oddities::snowman(i),
                        at,
                        turn: Basis::new(-side * 1.6 + own(406), 0.0),
                        motion: Motion::Stalk,
                    });
                }
            }
            Kind::Frozen => {
                away = 6.5;
                model.add(&oddities::ice(), Vec3::default(), &turn);
                walls.push(square(0.0, 0.0, 1.5));
                figures.push(Figure {
                    who: cast::ALL[(salted(index, 430) * cast::NORMAL as f32 * 0.99) as usize],
                    at: turn.apply(vec3(0.0, 0.22, 0.2)),
                    height: 1.74,
                    looking: None,
                });
                light = Some((turn.apply(vec3(0.3, 1.9, 1.5)), vec3(0.6, 0.8, 1.0), 6.0));
                things.push(look(
                    turn.apply(vec3(0.0, 1.3, 0.75)),
                    "touch the ice",
                    &[
                        "it is warm.",
                        "one of the feet is still looking for the brake.",
                    ],
                ));
            }
            Kind::Footprints => {
                away = 12.0;
                let base = ground_height(road_center(z) + side * away, z) + lift;
                for i in 0..24 {
                    // the last two are together
                    let along = -9.2 + (i / 2 * 2).min(22) as f32 * 0.4 + (i % 2) as f32 * 0.4;
                    let along = if i > 21 { 0.0 } else { along };
                    let foot = if i % 2 == 0 { -0.07 } else { 0.07 };
                    let (dx, dz) = (side * along, foot + (along * 0.8).sin() * 0.5);
                    let high = ground_height(road_center(z) + side * away + dx, z + dz) - base;
                    let at = vec3(dx, high + 0.012, dz);
                    model.ball(at, vec3(0.085, 0.006, 0.038), 5, PAINT | 0x00283048);
                    model.ball(
                        at + vec3(-side * 0.075, 0.0, 0.0),
                        vec3(0.035, 0.006, 0.03),
                        4,
                        PAINT | 0x00283048,
                    );
                }
                let toy = vec3(side * 0.25, 0.09, 0.05);
                oddities::toy_car(&mut model, toy);
                things.push(look(
                    toy,
                    "pick it up",
                    &[
                        "a red car, as long as a finger.",
                        "the steps are small. they come from the road and stop here.",
                        "you leave it where it was. someone will come back for it.",
                    ],
                ));
            }
            Kind::Globe => {
                away = 8.0;
                model.add(&oddities::globe(), Vec3::default(), &turn);
                walls.push(square(0.0, 0.0, 3.0));
                pieces.push(Piece {
                    model: oddities::flakes(),
                    at: vec3(0.0, 1.85, 0.0),
                    turn: still,
                    motion: Motion::Spin(0.05),
                });
                light = Some((vec3(0.0, 2.6, 0.0), vec3(0.9, 0.85, 0.7), 7.0));
                things.push(look(
                    turn.apply(vec3(0.0, 1.0, 1.5)),
                    "shake it",
                    &[
                        "it starts to snow inside.",
                        "someone wakes up in the shelter and looks at you.",
                        "here it also snows a bit more.",
                    ],
                ));
            }
            Kind::Greenhouse => {
                away = 10.0;
                model.add(&oddities::greenhouse(), Vec3::default(), &turn);
                // nobody can go in, so all of it is a wall
                for z in [-1.2, -0.4, 0.4, 1.2] {
                    let middle = turn.forward * z;
                    let half = turn.right * 1.95;
                    walls.extend(row(middle - half, middle + half, 1.0));
                }
                figures.push(Figure {
                    who: cast::Who::Nightdress,
                    at: turn.apply(vec3(1.2, 0.05, 0.7)),
                    height: 1.7,
                    looking: Some(turn.apply(vec3(-3.0, 0.0, -1.0))),
                });
                light = Some((vec3(0.0, 2.2, 0.0), vec3(1.5, 1.2, 0.8), 9.0));
                things.push(look(
                    turn.apply(vec3(0.0, 1.3, 1.85)),
                    "knock on the glass",
                    &["'close the door. they catch cold.'", "there is no door."],
                ));
            }
            Kind::Overgrown => {
                away = 7.0;
                let along = Basis::new(0.5 * side, 0.06);
                model.add(
                    &crate::car::outside(crate::car::paint(None)),
                    vec3(0.0, -0.1, 0.0),
                    &along,
                );
                for step in [-1.4, -0.7, 0.0, 0.7, 1.4] {
                    let at = along.forward * step;
                    walls.push(square(at.x, at.z, 1.75));
                }
                for (i, (x, y, z)) in [
                    (-0.35, 0.7, 1.35),
                    (0.3, 0.75, 1.2),
                    (0.05, 0.72, 1.6),
                    (-0.3, 1.25, 0.1),
                    (0.35, 1.25, -0.3),
                    (0.1, 0.85, -1.5),
                    (-0.45, 0.8, -1.4),
                ]
                .into_iter()
                .enumerate()
                {
                    let size = 0.9 + salted(i as i32, 431) * 0.5;
                    let grown = Basis::new(i as f32 * 1.3, 0.0).turn(&scaled(size));
                    let flower = crate::grass::flower(i as i32);
                    model.add(&flower, along.apply(vec3(x, y, z)), &grown);
                }
                light = Some((along.apply(vec3(0.0, 0.7, 2.4)), vec3(0.9, 0.8, 0.5), 6.0));
                things.push(look(
                    along.apply(vec3(-0.9, 1.1, 0.1)),
                    "look inside",
                    &[
                        "there are roots around the wheel. the engine is warm.",
                        "you parked it here a moment ago.",
                    ],
                ));
            }
            Kind::Flower => {
                away = 8.5;
                walls.push(square(0.0, 0.0, 0.7));
                pieces.push(Piece {
                    model: crate::grass::flower(3),
                    at: Vec3::default(),
                    turn: turn.turn(&scaled(3.4)),
                    motion: Motion::Breathe,
                });
                things.push(look(
                    vec3(0.0, 1.3, 0.0) + turn.forward * 0.4,
                    "listen to it",
                    &[
                        "it breathes when you breathe.",
                        "you hold your breath. it doesn't.",
                    ],
                ));
            }
            Kind::Broken => {
                away = 5.6;
                let first = index < BROKEN[1];
                let lean = Basis::new(side * 0.22, 0.0);
                let color = if first { 0x00587068 } else { 0x00786848 };
                oddities::broken_car(&mut model, color, &lean);
                walls.extend(row(lean.forward * -1.2, lean.forward * 1.2, 1.5));
                // the only thing that still works
                let blink = lean.apply(vec3(-side * 0.72, 0.8, -2.1));
                light = Some((blink, vec3(1.1, 0.55, 0.12), 8.0));
                let part = if first { Part::Radar } else { Part::Lamps };
                let mut piece = Model::default();
                let (at, prompt) = if first {
                    // on the roof, for whoever comes by the road
                    let to_road = Basis::new(side * std::f32::consts::FRAC_PI_2, 0.0);
                    let sized = to_road.turn(&scaled(1.7));
                    let dots = [(0.0, -0.3), (0.0, 0.0)];
                    piece.add(&crate::car::radar(&dots), Vec3::default(), &sized);
                    (vec3(-side * 0.3, 1.5, -0.25), "take the radar")
                } else {
                    piece.add(&furniture::fog_lamps(0.8), Vec3::default(), &lean);
                    (vec3(0.0, 0.5, 2.0), "take the fog lamps")
                };
                things.push(Thing {
                    at: lean.apply(at),
                    action: Use::Part(part),
                    prompt,
                    model: piece,
                });
                things.push(look(
                    lean.apply(vec3(-side * 0.8, 1.0, -0.5)),
                    "look inside",
                    if first {
                        &["the seat is still warm.", "the counter stopped at 1365."]
                    } else {
                        &["there is a map. every road on it is this one."]
                    },
                ));
            }
            Kind::Head => {
                away = 15.0;
                giant_head(&mut model, &turn);
                walls.push(square(0.0, 0.0, 6.0));
                things.push(look(
                    vec3(0.0, 1.0, 0.0) + turn.forward * 3.4,
                    "listen",
                    &["it is snoring.", "you breathe at the same time."],
                ));
            }
            Kind::Giant => {
                far = Some(Far::Giant);
                away = 26.0 + strange * 14.0;
                let height = 9.0 + 13.0 * smooth(strange) + random(104) * 4.0;
                // at first it could be a tree
                figures.push(Figure {
                    who: cast::GIANTS[(strange * 2.0 + random(106) * 0.99) as usize],
                    at: Vec3::default(),
                    height,
                    looking: None,
                });
                for foot in [-0.055, 0.055] {
                    let foot = turn.right * (foot * height);
                    walls.push(square(foot.x, foot.z, height * 0.09));
                }
            }
        }

        let wet = matches!(
            kind,
            Kind::Pier | Kind::Drowned | Kind::Sunken | Kind::Bathers | Kind::Wisps
        ) && biome(z) == Biome::Marsh;
        let deepest = |meters: i32, sign: f32| {
            let depth = |shift: f32| {
                let x = road_center(z) + side * (away + shift);
                let water = wetness(x, z) + wetness(x, z + 2.5) + wetness(x, z - 2.5);
                water * sign - shift * 0.01
            };
            let shifts = (0..meters).map(|i| i as f32);
            shifts
                .max_by(|a, b| depth(*a).total_cmp(&depth(*b)))
                .unwrap_or(0.0)
        };
        if on_road {
            away = 0.0;
        } else if let Some((_, start)) = shore {
            // on the ground, or nobody could get to it
            away = start;
        } else if wet {
            // the deepest water around
            away += deepest(8, 1.0);
        } else if biome(z) == Biome::Marsh && far.is_none() {
            // you have to be able to walk there
            away += deepest(5, -1.0);
        }
        let x = road_center(z) + side * away;
        let at = vec3(x, ground_height(x, z) + lift, z);
        // this is built looking to +z
        if matches!(kind, Kind::Door | Kind::Mailboxes | Kind::Stairs) {
            let mut turned = Model::default();
            turned.add(&model, Vec3::default(), &turn);
            model = turned;
        }
        let crowd = (!members.is_empty()).then(|| Crowd {
            center: at,
            members: members
                .into_iter()
                .enumerate()
                .map(|(i, member): (usize, Vec3)| {
                    let foot = at + member;
                    Figure {
                        who: cast::ALL[(i as i32 + index).rem_euclid(cast::NORMAL as i32) as usize],
                        at: vec3(foot.x, ground_height(foot.x, foot.z), foot.z),
                        height: 1.75,
                        looking: Some(at),
                    }
                })
                .collect(),
        });
        let mut walls: Vec<Wall> = walls.iter().map(|wall| wall.moved(at)).collect();
        walls.extend(crowd.iter().flat_map(Crowd::walls));
        for figure in &mut figures {
            figure.at += at;
            if let Some(target) = &mut figure.looking {
                *target += at;
            }
        }
        let television = television.map(|one: Television| one.moved(at));
        for thing in &mut things {
            thing.at += at;
        }
        things.extend(television.iter().map(Television::thing));
        Sight {
            index,
            far,
            boards: boards.map(|(wall, high): (Wall, f32)| (wall.moved(at), at.y + high)),
            space: match kind {
                Kind::Giant | Kind::Pylon | Kind::Windmill => 0.0,
                Kind::Town | Kind::Planted | Kind::Circle | Kind::Whale => 5.5,
                Kind::Carousel | Kind::Moon | Kind::Bus | Kind::Mannequins => 5.5,
                Kind::Snowmen | Kind::Greenhouse => 5.0,
                // the flowers can get closer to these
                Kind::Overgrown | Kind::Flower => 2.2,
                _ => 3.6,
            },
            rings: kind == Kind::Phones,
            things,
            pieces,
            held: None,
            television,
            figures,
            at,
            model,
            walls,
            crowd,
            light: light.map(|(shift, color, reach)| Light {
                at: at + shift,
                color,
                reach,
                beam: None,
                // the small ones are not a lamp, only a bit of light
                haze: match kind {
                    Kind::Bath | Kind::Whale | Kind::Umbrellas | Kind::Beds => 0.15,
                    Kind::Window | Kind::Bus | Kind::Moon | Kind::Carousel => 0.15,
                    Kind::Frozen | Kind::Globe | Kind::Greenhouse | Kind::Overgrown => 0.1,
                    Kind::Swings | Kind::Shoes | Kind::Clocks | Kind::Lift | Kind::Hitchers => 0.1,
                    _ => 1.2,
                },
            }),
        }
    }
}

fn look(at: Vec3, prompt: &'static str, lines: &'static [&'static str]) -> Thing {
    Thing {
        at,
        action: Use::Look(lines),
        prompt,
        model: Model::default(),
    }
}

fn seat(at: Vec3, heading: f32, lines: &'static [&'static str]) -> Thing {
    Thing {
        at,
        action: Use::Rest(heading, lines),
        prompt: "sit down",
        model: Model::default(),
    }
}

/// a row of boxes for letters, there are no houses
fn mailboxes(model: &mut Model) {
    for x in [-1.0, 1.0] {
        model.block(vec3(x, 0.0, 0.0), vec3(0.1, 1.0, 0.1), WOOD);
    }
    model.block(vec3(0.0, 0.98, 0.0), vec3(2.4, 0.06, 0.36), BOARDS | WOOD);
    for i in 0..5 {
        let x = i as f32 * 0.46 - 0.92;
        let color = PAINT | [0x00505C78, 0x00704038, 0x00606858][i % 3];
        let box_slices = [-0.2, 0.2].map(|z| Slice {
            at: vec3(x, 1.18, z),
            half: (0.11, 0.14),
        });
        model.body(&box_slices, UP, 0.5, 12, color);
        // one is open, and it is deeper than it should
        if i == 3 {
            model.ball(vec3(x, 1.18, 0.2), vec3(0.09, 0.11, 0.006), 8, 0x00080608);
            model.block(vec3(x, 1.03, 0.31), vec3(0.2, 0.01, 0.22), color);
        } else {
            model.ball(vec3(x, 1.26, 0.205), vec3(0.02, 0.012, 0.012), 5, METAL);
        }
        model.block(vec3(x + 0.125, 1.2, 0.05), vec3(0.012, 0.18, 0.03), RED);
        model.block(vec3(x + 0.125, 1.34, 0.09), vec3(0.012, 0.05, 0.1), RED);
    }
}

fn windmill(model: &mut Model) {
    let wall = [(2.9, 0.0), (2.6, 3.0), (2.2, 7.0), (1.9, 10.2)];
    model.turned(Vec3::default(), &wall, 10, PLASTER | 0x00807868);
    model.turned(
        vec3(0.0, 10.1, 0.0),
        &[(2.2, 0.0), (2.0, 0.6), (1.2, 1.9), (0.0, 2.5)],
        10,
        TILES | 0x00403038,
    );
    // small windows with light, all around
    for (angle, y) in [(0.0f32, 5.0), (1.6, 3.2), (3.1, 5.0), (4.7, 3.2)] {
        let out = vec3(angle.sin(), 0.0, angle.cos());
        let at = out * (2.62 - y * 0.075) + vec3(0.0, y, 0.0);
        let mut window = Model::default();
        window.block(vec3(0.0, 0.0, 0.0), vec3(0.6, 0.9, 0.16), GLOW | WARM);
        window.block(vec3(0.0, 0.42, 0.02), vec3(0.72, 0.06, 0.2), WOOD);
        window.block(vec3(0.0, -0.06, 0.02), vec3(0.72, 0.08, 0.24), WOOD);
        window.block(vec3(0.0, 0.0, 0.02), vec3(0.06, 0.9, 0.18), WOOD);
        model.add(&window, at, &Basis::new(angle, 0.0));
    }
}

/// one arm of the windmill, it goes up
fn sail() -> Model {
    let mut model = Model::default();
    model.stick(Vec3::default(), vec3(0.0, 7.6, 0.0), (0.14, 0.07), 5, WOOD);
    for i in 0..9 {
        let y = 1.4 + i as f32 * 0.76;
        model.stick(
            vec3(0.0, y, 0.0),
            vec3(1.3, y, 0.05),
            (0.035, 0.03),
            4,
            WOOD,
        );
    }
    model.stick(
        vec3(1.3, 1.4, 0.05),
        vec3(1.3, 7.5, 0.05),
        (0.03, 0.03),
        4,
        WOOD,
    );
    // the cloth is broken
    for i in [0, 1, 2, 4, 5, 7] {
        let y = 1.42 + i as f32 * 0.76;
        let p = |x: f32, y: f32| vec3(x, y, 0.04);
        model.quad(
            [p(0.05, y), p(1.28, y), p(1.28, y + 0.74), p(0.05, y + 0.74)],
            0x00706458,
        );
    }
    model
}

/// what can be seen of a house when the water gets to the roof
fn drowned_house(model: &mut Model, side: f32) {
    model.block(Vec3::default(), vec3(6.0, 3.0, 5.6), BOARDS | 0x00686060);
    model.wedge(
        vec3(0.0, 3.0, 0.0),
        vec3(6.9, 2.6, 6.4),
        0.25,
        TILES | 0x00403844,
    );
    model.block(vec3(1.2, 4.2, 1.2), vec3(0.6, 2.2, 0.6), BRICK | 0x006A4840);
    for z in [-1.5, 1.5] {
        let x = -side * 3.02;
        model.block(vec3(x, 1.75, z), vec3(0.06, 0.95, 0.9), GLOW | WARM);
        model.block(vec3(x, 1.75, z), vec3(0.1, 0.95, 0.05), WOOD);
        model.block(vec3(x, 2.2, z), vec3(0.1, 0.05, 0.9), WOOD);
        for (y, high) in [(1.68, 0.09), (2.68, 0.09)] {
            model.block(vec3(x, y, z), vec3(0.14, high, 1.08), WOOD);
        }
    }
    // someone is up, behind the light
    let at = vec3(-side * 3.06, 1.75, 1.72);
    model.ball(at + vec3(0.0, 0.55, 0.0), vec3(0.012, 0.13, 0.1), 7, DARK);
    model.block(at, vec3(0.015, 0.44, 0.34), DARK);
}

/// boards that go into the water, with a lamp at the end
fn pier(model: &mut Model, side: f32) {
    for i in 0..34 {
        let random = |salt| salted(i, salt) - 0.5;
        // some boards are missing
        if random(116) > 0.4 {
            continue;
        }
        let at = vec3(
            side * i as f32 * 0.27,
            0.22 + random(117) * 0.02,
            random(118) * 0.12,
        );
        model.block(at, vec3(0.24, 0.05, 1.8), BOARDS | 0x00584838);
    }
    for i in 0..5 {
        for z in [-0.95, 0.95] {
            let foot = vec3(side * (0.4 + i as f32 * 2.1), -1.5, z);
            let high = 2.2 + salted(i, 119) * 0.35;
            model.stick(
                foot,
                foot + vec3(0.0, high, 0.0),
                (0.09, 0.08),
                7,
                BARK | 0x00504038,
            );
        }
    }
    let post = vec3(side * 8.8, 0.0, -0.95);
    model.stick(post, post + vec3(0.0, 2.3, 0.0), (0.05, 0.04), 6, WOOD);
    model.stick(
        post + vec3(0.0, 2.25, 0.0),
        post + vec3(0.0, 2.25, 0.35),
        (0.025, 0.02),
        5,
        WOOD,
    );
    let lamp = post + vec3(0.0, 1.95, 0.32);
    model.ball(lamp, vec3(0.07, 0.1, 0.07), 7, GLOW | WARM);
    model.turned(
        lamp + vec3(0.0, 0.08, 0.0),
        &[(0.11, 0.0), (0.02, 0.08)],
        8,
        DARK,
    );
}

/// a small boat with one oar
fn boat() -> Model {
    let mut model = Model::default();
    let hull = |y: f32, k: f32| {
        [
            (0.0, 1.5),
            (0.42, 0.7),
            (0.52, -0.2),
            (0.4, -1.2),
            (0.0, -1.3),
        ]
        .map(|(x, z)| vec3(x * k, y, z * (0.75 + k * 0.25)))
    };
    let (high, low) = (hull(0.34, 1.0), hull(-0.1, 0.6));
    for i in 0..4 {
        for side in [-1.0, 1.0] {
            let p = |v: Vec3| vec3(v.x * side, v.y, v.z);
            let sheet = [p(low[i]), p(low[i + 1]), p(high[i + 1]), p(high[i])];
            model.quad(sheet, 0x00504030);
            model.stick(p(high[i]), p(high[i + 1]), (0.03, 0.03), 4, 0x00705844);
        }
        let bottom = [low[i], low[i + 1]].map(|v| vec3(-v.x, v.y + 0.03, v.z));
        let floor = [low[i], low[i + 1]].map(|v| vec3(v.x, v.y + 0.03, v.z));
        model.quad([floor[0], floor[1], bottom[1], bottom[0]], 0x00302820);
    }
    for z in [-0.6, 0.35] {
        model.block(vec3(0.0, 0.2, z), vec3(0.88, 0.04, 0.22), 0x00705844);
    }
    model.stick(
        vec3(-0.35, 0.28, -0.9),
        vec3(0.5, 0.42, 0.9),
        (0.02, 0.02),
        5,
        0x00806850,
    );
    model.block(vec3(0.6, 0.41, 1.12), vec3(0.14, 0.02, 0.4), 0x00806850);
    model
}

fn ferris_wheel() -> Model {
    let mut model = Model::default();
    let point = |i: usize, radius: f32| {
        let (sin, cos) = (i as f32 / 12.0 * TAU).sin_cos();
        vec3(cos * radius, sin * radius, 0.0)
    };
    for i in 0..12 {
        for z in [-0.8, 0.8] {
            let z = vec3(0.0, 0.0, z);
            model.stick(z, point(i, 10.5) + z, (0.09, 0.07), 4, METAL);
            model.stick(
                point(i, 10.5) + z,
                point(i + 1, 10.5) + z,
                (0.1, 0.1),
                4,
                METAL,
            );
            model.stick(
                point(i, 7.0) + z,
                point(i + 1, 7.0) + z,
                (0.05, 0.05),
                3,
                METAL,
            );
        }
        // the cabins turn with it, so half of the time they are upside down
        let color = [0x00803830, 0x00386058, 0x00907038][i % 3];
        let at = point(i, 11.4);
        model.soft_block(at - vec3(0.0, 0.7, 0.0), vec3(1.5, 1.3, 1.3), 0.15, color);
        model.block(at - vec3(0.0, 0.1, 0.0), vec3(1.54, 0.5, 1.0), 0x00141018);
        let bulb = if i % 4 == 1 { DARK } else { GLOW | WARM };
        model.ball(
            point(i, 10.5) + vec3(0.0, 0.0, 0.95),
            vec3(0.16, 0.16, 0.1),
            5,
            bulb,
        );
    }
    model.ball(Vec3::default(), vec3(0.6, 0.6, 1.1), 8, GLOW | RED);
    model
}

/// televisions one over the other, all of them on
fn screens(model: &mut Model, turn: &Basis) {
    let mut wall = Model::default();
    for i in 0..11 {
        let (column, line) = ((i % 4) as f32, (i / 4) as f32);
        let random = |salt| salted(i, salt) - 0.5;
        let at = vec3(
            column * 0.8 - 1.2 + random(120) * 0.08,
            line * 0.62,
            random(121) * 0.12,
        );
        let mut one = Model::default();
        one.soft_block(Vec3::default(), vec3(0.76, 0.6, 0.5), 0.03, BOARDS | WOOD);
        one.soft_block(vec3(-0.06, 0.07, 0.24), vec3(0.56, 0.46, 0.03), 0.03, DARK);
        let color = if i == 6 {
            0x000C0A10
        } else {
            STATIC | 0x00B8C0C8
        };
        one.block(vec3(-0.06, 0.12, 0.25), vec3(0.46, 0.36, 0.02), color);
        one.ball(vec3(0.3, 0.42, 0.25), vec3(0.03, 0.03, 0.02), 6, METAL);
        wall.add(&one, at, &Basis::new(random(122) * 0.3, 0.0));
    }
    model.add(&wall, Vec3::default(), turn);
}

/// it is always red
fn traffic_light(model: &mut Model, side: f32, strange: f32) {
    let pole = [(0.11, 0.0), (0.11, 0.4), (0.07, 0.5), (0.06, 5.2)];
    model.turned(Vec3::default(), &pole, 8, RUSTY | METAL);
    let arm = vec3(-side * 3.4, 5.3, 0.0);
    model.stick(vec3(0.0, 5.1, 0.0), arm, (0.05, 0.04), 6, METAL);
    // more lamps than colors
    let count = 3 + (strange * 5.0) as i32;
    let at = vec3(-side * 3.2, 5.2 - count as f32 * 0.34, 0.0);
    let high = count as f32 * 0.34 + 0.08;
    model.soft_block(at, vec3(0.36, high, 0.26), 0.04, 0x00302C28);
    for i in 0..count {
        let lamp = at + vec3(0.0, 0.2 + i as f32 * 0.34, -0.14);
        let color = if i == count - 1 {
            GLOW | 0x00E04030
        } else {
            0x00241C1C
        };
        model.ball(lamp, vec3(0.12, 0.12, 0.03), 8, color);
        model.block(
            lamp + vec3(0.0, 0.12, -0.08),
            vec3(0.28, 0.02, 0.18),
            0x00302C28,
        );
    }
}

/// one half of the arch, it goes from the ground to the top of the road
fn rib(model: &mut Model, at: Vec3, side: f32, size: f32) {
    let path = [
        (5.4, -0.6, 0.42),
        (6.1, 1.6, 0.4),
        (5.9, 4.2, 0.34),
        (4.6, 6.6, 0.28),
        (2.4, 8.1, 0.22),
        (0.5, 8.5, 0.09),
    ]
    .map(|(x, y, thick)| (at + vec3(side * x, y, 0.0) * size, thick * size));
    model.pipe(&path, 8, PLASTER | 0x00A89C90);
}

/// what a child would draw
fn small_house(model: &mut Model) {
    model.block(Vec3::default(), vec3(5.0, 3.0, 5.0), 0x00706868);
    model.wedge(vec3(0.0, 3.0, 0.0), vec3(6.0, 3.2, 6.0), 0.06, 0x00503038);
    model.block(vec3(1.3, 4.0, -1.0), vec3(0.6, 2.4, 0.6), 0x00604440);
    for side in [-1.0, 1.0] {
        let z = side * 2.52;
        model.block(vec3(0.0, 0.0, z), vec3(1.0, 2.1, 0.06), WOOD);
        for x in [-1.6, 1.6] {
            model.block(vec3(x, 1.1, z), vec3(0.9, 1.0, 0.06), GLOW | WARM);
            model.block(vec3(x, 1.1, z), vec3(0.06, 1.0, 0.1), WOOD);
            model.block(vec3(x, 1.57, z), vec3(0.9, 0.06, 0.1), WOOD);
            model.block(vec3(x, 1.02, z), vec3(1.1, 0.08, 0.16), WOOD);
        }
    }
    // roots, as if somebody had pulled it out
    for i in 0..12 {
        let random = |salt| salted(i, salt) - 0.5;
        let foot = vec3(random(123) * 4.6, 0.0, random(124) * 4.6);
        let tip = foot + vec3(random(125) * 1.6, -1.2 - random(126), random(127) * 1.6);
        model.stick(foot, tip, (0.12, 0.02), 4, 0x00403028);
    }
}

/// asleep, with the ground at the height of the mouth
fn giant_head(model: &mut Model, turn: &Basis) {
    let stone = PLASTER | 0x00988C88;
    let mut head = Model::default();
    head.ball(vec3(0.0, 1.9, 0.0), vec3(2.5, 3.3, 2.8), 16, stone);
    // nose, brow, lips and ears
    let nose = [
        (vec3(0.0, 3.0, 2.45), 0.2),
        (vec3(0.0, 2.2, 2.95), 0.34),
        (vec3(0.0, 1.75, 3.0), 0.46),
        (vec3(0.0, 1.5, 2.7), 0.3),
    ];
    head.pipe(&nose, 9, stone);
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, z);
        let brow = [
            (p(0.25, 3.15, 2.5), 0.16),
            (p(1.0, 3.4, 2.4), 0.24),
            (p(1.8, 3.05, 1.8), 0.14),
        ];
        head.pipe(&brow, 7, stone);
        // the eyes are closed, for now
        head.ball(p(0.95, 2.72, 2.25), vec3(0.6, 0.38, 0.4), 10, stone);
        let lid = [
            (p(0.42, 2.66, 2.5), 0.03),
            (p(0.95, 2.52, 2.66), 0.05),
            (p(1.48, 2.64, 2.3), 0.03),
        ];
        head.pipe(&lid, 5, DARK);
        let lips = [
            (p(0.0, 0.95, 2.72), 0.2),
            (p(0.5, 0.9, 2.62), 0.17),
            (p(1.0, 0.75, 2.3), 0.06),
        ];
        head.pipe(&lips, 7, 0x00887070);
        head.ball(p(2.5, 2.1, -0.1), vec3(0.2, 0.7, 0.45), 8, stone);
    }
    model.add(&head, vec3(0.0, -0.5, 0.0), turn);
}

fn billboard(model: &mut Model, index: i32, strange: f32) {
    let choice = strange * 6.0 + salted(index, 105) * 2.99;
    let lines = BILLBOARDS[(choice as usize).min(BILLBOARDS.len() - 1)];
    for x in [-2.0, 2.0] {
        // behind the letters, not through them
        model.block(vec3(x, 0.0, 0.17), vec3(0.18, 4.8, 0.18), WOOD);
        model.stick(vec3(x, 0.0, 1.5), vec3(x, 3.0, 0.27), (0.06, 0.06), 4, WOOD);
    }
    model.block(vec3(0.0, 2.4, 0.0), vec3(6.4, 2.5, 0.14), PLASTER | PAPER);
    for y in [2.32, 4.88] {
        model.block(vec3(0.0, y, 0.0), vec3(6.6, 0.1, 0.24), BOARDS | WOOD);
    }
    for x in [-3.25, 3.25] {
        model.block(vec3(x, 2.4, 0.0), vec3(0.1, 2.5, 0.24), WOOD);
    }
    // a walk for the one who changes the letters
    model.block(vec3(0.0, 2.1, -0.4), vec3(6.4, 0.05, 0.5), BOARDS | WOOD);
    for x in [-1.8, 0.0, 1.8] {
        let foot = vec3(x, 2.15, -0.6);
        model.stick(foot, foot + vec3(0.0, 0.1, -0.2), (0.02, 0.02), 4, METAL);
        model.ball(
            foot + vec3(0.0, 0.14, -0.22),
            vec3(0.1, 0.07, 0.07),
            6,
            GLOW | WARM,
        );
    }
    for (line, y) in lines.iter().zip([3.9, 2.95]) {
        let line = said(line);
        let long = (line.chars().count() * 6 - 1) as f32;
        let dot = (5.8 / (long + 1.0)).min(0.09);
        let left = -(long * dot) / 2.0;
        let (right, up) = (vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
        model.letters(line, vec3(left, y, -0.09), right, up, dot, DARK);
    }
}

fn door(model: &mut Model, k: f32) {
    let sized = scaled(k);
    model.add(&furniture::door(0x00704838, "4"), Vec3::default(), &sized);
    // light under the door, from no room
    model.block(
        vec3(0.0, 0.0, 0.05) * k,
        vec3(0.9, 0.03, 0.02) * k,
        GLOW | WARM,
    );
}

fn scaled(k: f32) -> Basis {
    Basis {
        right: vec3(k, 0.0, 0.0),
        up: UP * k,
        forward: vec3(0.0, 0.0, k),
    }
}

/// where each chair of the rows is
fn chair_at(i: i32) -> Vec3 {
    vec3((i % 4) as f32 * 0.8 - 1.2, 0.0, (i / 4) as f32 * -1.35)
}

/// rows of chairs looking at the road, or a single one the size of a house
fn chairs(model: &mut Model, turn: &Basis, k: f32, walls: &mut Vec<Wall>) {
    let mut row = Model::default();
    if k > 1.0 {
        let k = k * 3.0;
        row.add(&furniture::chair(), Vec3::default(), &scaled(k));
        for (x, z) in [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)] {
            let leg = turn.apply(vec3(x, 0.0, z) * k);
            walls.push(Wall::new(leg, 0.06 * k, 0.06 * k));
        }
    } else {
        for i in 0..12 {
            let at = chair_at(i);
            row.add(&furniture::chair(), at, &scaled(1.0));
            walls.push(Wall::new(turn.apply(at), 0.5, 0.5));
        }
    }
    model.add(&row, Vec3::default(), turn);
}

/// a tower for wires that are not there
fn pylon(model: &mut Model) {
    let height = 27.0;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let foot = vec3(x * 2.6, 0.0, z * 2.6);
        model.stick(foot, vec3(x * 0.4, height, z * 0.4), (0.16, 0.1), 4, DARK);
        let mut low = foot;
        for i in 1..6 {
            let t = i as f32 / 6.0;
            let k = 2.6 + (0.4 - 2.6) * t;
            // the next corner, so the bars go around
            let high = vec3(-z * k, height * t, x * k);
            model.stick(low, high, (0.07, 0.07), 3, DARK);
            low = vec3(x * k, height * t, z * k);
        }
    }
    for (y, wide) in [(19.0, 6.5), (23.0, 5.0)] {
        for side in [-1.0, 1.0] {
            let tip = vec3(side * wide, y + 0.4, 0.0);
            model.stick(vec3(0.0, y + 1.4, 0.0), tip, (0.1, 0.06), 4, DARK);
            model.stick(vec3(0.0, y, 0.0), tip, (0.1, 0.06), 4, DARK);
            model.stick(tip, tip - vec3(0.0, 1.3, 0.0), (0.09, 0.09), 4, DARK);
        }
    }
    model.block(
        vec3(0.0, height, 0.0),
        vec3(0.3, 0.3, 0.3),
        GLOW | 0x00B02C2C,
    );
}

/// people in a circle, looking at the middle
fn circle(model: &mut Model, members: &mut Vec<Vec3>, strange: f32) {
    let count = 5 + (strange * 6.0) as i32;
    for i in 0..count {
        let angle = i as f32 / count as f32 * std::f32::consts::TAU;
        members.push(vec3(angle.sin(), 0.0, angle.cos()) * 2.6);
    }
    if strange > 0.4 {
        model.block(Vec3::default(), vec3(0.4, 0.04, 0.4), GLOW | WARM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome;
    use crate::random::set_seed;

    #[test]
    fn every_land_has_its_own_and_none_is_on_the_road() {
        let mut lands: Vec<Vec<usize>> = vec![Vec::new(); biome::COUNT];
        for index in 1..120 {
            let sight = Sight::new(index, kind_at(index));
            for wall in &sight.walls {
                let (x, z) = wall.center();
                let side = (x - road_center(z)).abs();
                assert!(side > 2.9, "sight {index} is {side} from the road");
            }
            let count = sight.model.triangles.len()
                + sight
                    .pieces
                    .iter()
                    .map(|p| p.model.triangles.len())
                    .sum::<usize>();
            assert!(count < 24_000, "sight {index} has {count}");
            lands[biome(index as f32 * SPACING) as usize].push(count);
        }
        // not the same thing again and again
        for land in lands.iter_mut().filter(|land| land.len() > 6) {
            land.sort();
            land.dedup();
            assert!(land.len() > 3);
        }
    }

    #[test]
    fn all_of_them_can_be_built_and_seen_in_some_trip() {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            for index in [27, 45 + i as i32] {
                let sight = Sight::new(index, kind);
                let moving = sight.pieces.iter().map(|p| p.model.triangles.len());
                let count = sight.model.triangles.len() + moving.sum::<usize>();
                let someone = !sight.figures.is_empty() || sight.crowd.is_some();
                assert!(count > 0 || someone, "{kind:?} is empty");
                assert!(count < 24_000, "{kind:?} has {count}");
            }
            let somewhere =
                kind == Kind::Broken || biome::ALL.iter().any(|&land| kinds(land).contains(&kind));
            assert!(somewhere, "{kind:?} is never there");
        }
        for land in biome::ALL {
            // they are taken seven by seven
            assert!(!kinds(land).len().is_multiple_of(7));
        }
    }

    /// one of the endings can't be reached without it
    #[test]
    fn every_trip_has_a_pier_with_water() {
        for seed in 0..80 {
            set_seed(seed);
            let has_pier = |&index: &i32| kind_at(index) == Kind::Pier;
            let piers: Vec<i32> = (19..28).filter(has_pier).collect();
            assert!(!piers.is_empty(), "trip {seed}");
            assert!(piers.into_iter().all(|index| shore(index).is_some()));
        }
    }

    /// the wrong way has negative numbers
    #[test]
    fn there_is_also_something_behind_the_start() {
        for index in -12..0 {
            Sight::new(index, Kind::Bus);
            Sight::new(index, Kind::Hitchers);
        }
    }

    /// what is as high as you and has nothing solid around
    #[test]
    fn nothing_can_be_walked_through() {
        for kind in Kind::ALL {
            let sight = Sight::new(31, kind);
            let mut free = std::collections::BTreeMap::new();
            for corner in sight.model.triangles.iter().flat_map(|t| t.corners) {
                let (mut x, mut z) = (sight.at.x + corner.x, sight.at.z + corner.z);
                let own = (corner.x, corner.y, corner.z);
                if (0.35..1.5).contains(&corner.y)
                    && !crate::walls::stay_out(&sight.walls, &mut x, &mut z, 0.32)
                {
                    let key = ((own.0 * 2.0).round() as i32, (own.2 * 2.0).round() as i32);
                    *free.entry(key).or_insert(0) += 1;
                }
            }
            // clothes are not going to stop you, and an antenna neither
            let thin = free.values().sum::<i32>() < 20;
            assert!(thin || kind == Kind::Laundry, "{kind:?} {free:?}");
        }
    }
}
