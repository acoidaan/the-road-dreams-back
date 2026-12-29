use crate::body;
use crate::camera::View;
use crate::cast::{self, Figure, Who};
use crate::furniture;
use crate::light::Light;
use crate::parts::Part;
use crate::people::Crowd;
use crate::random::{noise, salted};
use crate::road::{PLACE_EVERY, STRETCH, road_center, road_height};
use crate::shapes::Model;
use crate::snacks::{self, GOLD, GREEN};
use crate::spanish::said;
use crate::story::Ending;
use crate::surface::{BOARDS, BRICK, CONCRETE, PLASTER, RUSTY, SHEET, TILES};
use crate::television::Television;
use crate::triangles::{GLOW, PAINT, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use crate::walls::{self, Wall};

use std::f32::consts::{PI, TAU};

/// distance between one place and the next, in meters
pub const APART: f32 = STRETCH * PLACE_EVERY as f32;
/// a place is built when it is closer than this, in meters
pub const NEAR: f32 = 190.0;

const WALL: u32 = 0x00585464;
const DIRTY: u32 = 0x003E3A44;
const METAL: u32 = 0x00747080;
/// it shines when a light is close
const PUDDLE: u32 = crate::triangles::GLASS | 0x00182830;
const WOOD: u32 = 0x004A3224;
const RUST: u32 = 0x007A4A1E;
const RED: u32 = 0x00802424;
const PAPER: u32 = 0x00E8E4D8;
const BLACK: u32 = 0x00100E14;
const OLD: u32 = 0x00868070;
const FLOOR: u32 = 0x00484450;
const BRICKS: u32 = 0x006A4840;
const ROOF: u32 = 0x00483040;
const DOOR: u32 = 0x00386058;
const CURTAIN: u32 = 0x00784438;
const WALLPAPER: u32 = 0x00706850;
const STAIN: u32 = 0x00201E28;
const WARM: u32 = 0x00F6DC96;
const LAMP: Vec3 = vec3(1.15, 0.95, 0.58);
const COLD: Vec3 = vec3(0.75, 1.0, 1.05);
const BLOOD: Vec3 = vec3(1.5, 0.25, 0.2);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// where you wake up
    Shelter,
    /// the same shelter, reached by driving the wrong way
    Before,
    /// the number says which visit it is
    GasStation(i32),
    Phone,
    Motel,
    Toll,
    House,
    Crash,
}

/// things that can be found and kept, they are needed to remember
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Memory {
    Tape,
    Voice,
    Photo,
    Receipt,
    Name,
    Drawing,
}
pub const MEMORIES: usize = 6;

impl Memory {
    pub const ALL: [Memory; MEMORIES] = [
        Memory::Tape,
        Memory::Voice,
        Memory::Photo,
        Memory::Receipt,
        Memory::Name,
        Memory::Drawing,
    ];
}

/// what happens when using something
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    Take(Memory),
    /// it only says something
    Look(&'static [&'static str]),
    /// it says something too, and what moves there stops while you look at it
    Hold(&'static [&'static str]),
    /// look at the water from the end of the pier
    Lean,
    /// sleep in the bed that was in the road
    Lie,
    /// push or open what is in the middle of the road, the number says which one
    Move(usize),
    /// fill the can that you carry
    Pump(i32),
    /// change what is on a television, the number says which one
    Television(i32),
    /// sit at the table of the toll
    Sit,
    /// sit down for a while: where to look, and what comes to your mind
    Rest(f32, &'static [&'static str]),
    /// the other door with a 4, someone answers
    Knock,
    /// what comes from under that door
    Key,
    /// the door of the room
    Room,
    /// the bell of a counter
    Bell,
    /// the keys of a piano
    Keys,
    /// take the empty can, the number says which visit it is
    Can(i32),
    /// a piece that goes to your car, or what you need to take it
    Part(Part),
    /// the driver of the crashed car
    Driver,
    /// yourself, asleep
    Sleeper,
}

#[derive(Clone)]
pub struct Thing {
    pub at: Vec3,
    pub action: Use,
    pub prompt: &'static str,
    /// drawn apart because it can be taken
    pub model: Model,
}

/// somewhere to stop, get out of the car and look around
pub struct Place {
    pub kind: Kind,
    pub index: i32,
    /// middle of the road in front of it
    pub center: Vec3,
    /// 1 if it is on the right side of the road, -1 on the left
    side: f32,
    pub model: Model,
    walls: Vec<Wall>,
    /// where there is something to step on, and how high it is
    floors: Vec<(Wall, f32)>,
    pub lights: Vec<Light>,
    pub things: Vec<Thing>,
    /// bar that closes the road, until someone opens it
    pub gate: Option<(Wall, Model)>,
    /// people who are part of the place
    pub figures: Vec<Figure>,
    /// someone lying down, where the feet are, and how
    pub asleep: Option<(Vec3, Basis)>,
    sleeper: Model,
    pub television: Option<Television>,
    /// people that make it a bad idea to stop here
    pub crowd: Option<Crowd>,
    /// chair of the player and direction to look at from it
    pub chair: Option<(Vec3, f32)>,
}

/// which place there is at every stop
fn kind_at(index: i32) -> Kind {
    match index {
        0 => Kind::Shelter,
        1 => Kind::GasStation(1),
        2 => Kind::Phone,
        3 => Kind::Motel,
        4 => Kind::GasStation(2),
        5 => Kind::Toll,
        6 => Kind::House,
        7 => Kind::GasStation(3),
        8 => Kind::Crash,
        i if i < 0 => Kind::Before,
        // the road never ends, but it runs out of ideas
        i => match i % 3 {
            0 => Kind::GasStation(3),
            1 => Kind::Motel,
            _ => Kind::Crash,
        },
    }
}

/// the size of the squares of some letters, smaller if they are wider than their board
fn fit(text: &str, wide: f32, dot: f32) -> f32 {
    dot.min(wide / (said(text).chars().count() * 6 - 1) as f32)
}

impl Place {
    /// build the place of a stop, found says what the player already has,
    /// and last how the dream before this one ended
    pub fn new(index: i32, found: &[Memory], last: Option<Ending>) -> Place {
        let z = index as f32 * APART;
        let kind = kind_at(index);
        let mut place = Place {
            kind,
            index,
            center: vec3(road_center(z), road_height(z), z),
            side: if salted(index, 90) < 0.5 { -1.0 } else { 1.0 },
            model: Model::default(),
            walls: Vec::new(),
            floors: Vec::new(),
            lights: Vec::new(),
            things: Vec::new(),
            gate: None,
            figures: Vec::new(),
            asleep: None,
            sleeper: Model::default(),
            television: None,
            crowd: None,
            chair: None,
        };
        // the wrong way leads to the same side of the same shelter
        if kind == Kind::Before {
            place.side = if salted(0, 90) < 0.5 { -1.0 } else { 1.0 };
        }
        match kind {
            Kind::Shelter => place.shelter(false, last),
            Kind::Before => place.shelter(true, last),
            Kind::GasStation(visit) => place.gas_station(visit, last),
            Kind::Phone => place.phone(),
            Kind::Motel => place.motel(),
            Kind::Toll => place.toll(found.contains(&Memory::Name), last),
            Kind::House => place.house(),
            Kind::Crash => {
                // who remembers everything doesn't have to crash again
                let yours = last == Some(Ending::Keeper) && found.len() < MEMORIES;
                place.crash(yours);
                if last == Some(Ending::Crash) {
                    place.flowers();
                }
            }
        }
        place.things.retain(|thing| match thing.action {
            // the phone is still there, but it doesn't work
            Use::Take(Memory::Voice) => true,
            Use::Take(memory) => !found.contains(&memory),
            _ => true,
        });
        place
    }

    /// 1 if it is on the right side of the road, -1 on the left
    pub fn side(&self) -> f32 {
        self.side
    }

    /// next to the bench of the shelter
    pub fn bench(&self) -> Vec3 {
        self.point(7.2, 0.0, 1.0)
    }

    /// height of the floor at a point, if there is one
    pub fn floor_at(&self, x: f32, z: f32) -> Option<f32> {
        let under = self.floors.iter().filter(|floor| floor.0.has(x, z));
        under.map(|floor| floor.1).reduce(f32::max)
    }

    /// push a circle out of everything solid
    pub fn stay_out(&self, x: &mut f32, z: &mut f32, radius: f32) -> bool {
        let gate = self.gate.iter().map(|(wall, _)| wall);
        let mut touched = walls::stay_out(&self.walls, x, z, radius);
        for wall in gate {
            touched |= wall.stay_out(x, z, radius);
        }
        touched
    }

    // from here on, x is the distance from the middle of the road towards the place,
    // y the height, and z along the trip

    pub fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.center + vec3(x * self.side, y, z)
    }

    fn block(&mut self, at: (f32, f32, f32), size: (f32, f32, f32), color: u32) {
        let at = self.point(at.0, at.1, at.2);
        self.model.block(at, vec3(size.0, size.1, size.2), color);
    }

    /// a flat block made of squares, because the land bends and the big ones would stay straight
    fn floor(&mut self, at: (f32, f32, f32), size: (f32, f32, f32), color: u32) {
        // the roofs are made in the same way, but nobody walks on them
        if at.1 < 0.5 {
            let top = self.center.y + at.1 + size.1;
            self.floors.push((self.wall(at, size), top));
        }
        let count = |long: f32| (long / 2.5).ceil();
        let (nx, nz) = (count(size.0), count(size.2));
        let (wide, long) = (size.0 / nx, size.2 / nz);
        for i in 0..(nx * nz) as i32 {
            let (column, row) = ((i % nx as i32) as f32, (i / nx as i32) as f32);
            let x = at.0 - size.0 / 2.0 + (column + 0.5) * wide;
            let z = at.2 - size.2 / 2.0 + (row + 0.5) * long;
            self.block((x, at.1, z), (wide, size.1, long), color);
        }
    }

    fn wall(&self, at: (f32, f32, f32), size: (f32, f32, f32)) -> Wall {
        Wall::new(self.point(at.0, at.1, at.2), size.0, size.2)
    }

    /// a block that can't be crossed
    fn solid(&mut self, at: (f32, f32, f32), size: (f32, f32, f32), color: u32) {
        self.block(at, size, color);
        let wall = self.wall(at, size);
        self.walls.push(wall);
    }

    fn lamp(&mut self, at: (f32, f32, f32), color: Vec3, reach: f32, haze: f32) {
        self.lights.push(Light {
            at: self.point(at.0, at.1, at.2),
            color,
            reach,
            beam: None,
            haze,
        });
    }

    fn thing(&mut self, at: (f32, f32, f32), action: Use, prompt: &'static str, model: Model) {
        self.things.push(Thing {
            at: self.point(at.0, at.1, at.2),
            action,
            prompt,
            model,
        });
    }

    /// something flat on a table, up says where its top looks
    fn lying_on(&self, memory: Memory, up: Vec3) -> Model {
        let up = up.normalized();
        let mut model = Model::default();
        let face = Basis {
            right: up.cross(UP),
            up,
            forward: UP,
        };
        model.add(&furniture::memory(memory), vec3(0.0, 0.012, 0.0), &face);
        model
    }

    /// a chair where you can rest
    fn seat(&mut self, at: (f32, f32, f32), look: (f32, f32), lines: &'static [&'static str]) {
        self.put_solid(&furniture::chair(), at, look, (0.42, 0.42));
        self.rest_at((at.0, at.1 + 0.45, at.2), look, lines);
    }

    fn rest_at(&mut self, at: (f32, f32, f32), look: (f32, f32), lines: &'static [&'static str]) {
        let heading = (look.0 * self.side).atan2(look.1);
        self.thing(at, Use::Rest(heading, lines), "sit down", Model::default());
    }

    fn look(&mut self, at: (f32, f32, f32), prompt: &'static str, lines: &'static [&'static str]) {
        self.thing(at, Use::Look(lines), prompt, Model::default());
    }

    /// letters read from the road
    fn sign_to_road(&mut self, text: &str, at: (f32, f32, f32), dot: f32, color: u32) {
        let text = said(text);
        let width = (text.chars().count() * 6 - 1) as f32 * dot;
        let right = vec3(0.0, 0.0, -self.side);
        let at = self.point(at.0, at.1, at.2) - right * (width / 2.0);
        let up = vec3(0.0, 1.0, 0.0);
        self.model.letters(text, at, right, up, dot, color);
    }

    /// letters read while arriving
    fn sign_to_driver(&mut self, text: &str, at: (f32, f32, f32), dot: f32, color: u32) {
        let text = said(text);
        let width = (text.chars().count() * 6 - 1) as f32 * dot;
        let right = vec3(1.0, 0.0, 0.0);
        let at = self.point(at.0, at.1, at.2) - right * (width / 2.0);
        let up = vec3(0.0, 1.0, 0.0);
        self.model.letters(text, at, right, up, dot, color);
    }

    /// you, on the bench, looking at the roof
    fn put_sleeper(&mut self) {
        let lying = Basis {
            right: vec3(-1.0, 0.0, 0.0),
            up: vec3(0.0, 0.0, 1.0),
            forward: UP,
        };
        self.sleeper = body::asleep();
        self.asleep = Some((self.point(7.72, 0.62, -0.95), lying));
    }

    /// where he sits at the toll, and where his eyes are
    pub fn other_chair(&self) -> (Vec3, f32) {
        (self.point(5.8, 1.24, 1.42), PI)
    }

    /// the way from your chair to the door of the car: how long it is, and where someone is after
    /// walking a part of it, from 0 to 1
    pub fn way_out(&self, door: Vec3, part: f32) -> (f32, Vec3) {
        let way = [self.point(5.3, 0.1, -1.0), self.point(3.2, 0.1, -1.3), door];
        let long = [way[1] - way[0], way[2] - way[1]].map(Vec3::length);
        let total = long[0] + long[1];
        let done = part.clamp(0.0, 1.0) * total;
        let i = (done > long[0]) as usize;
        let t = (done - i as f32 * long[0]) / long[i];
        (total, way[i].lerp(way[i + 1], t))
    }

    /// put someone here, only one at a time
    pub fn show(&mut self, who: Option<(Model, Vec3, Basis)>) {
        self.asleep = None;
        if let Some((model, at, basis)) = who {
            self.sleeper = model;
            self.asleep = Some((at, basis));
        }
    }

    /// the tree at the end of the road
    pub fn tree(&self) -> Vec3 {
        self.point(7.6, 0.0, 2.6)
    }

    pub fn draw_people(&self, screen: &mut Screen, view: &View) {
        for figure in &self.figures {
            figure.draw(screen, view);
        }
        if let Some((at, basis)) = &self.asleep {
            screen.model(view, &self.sleeper, *at, basis);
        }
    }

    /// a piece of furniture looking at a direction, (-1, 0) is the road
    fn put(&mut self, piece: &Model, at: (f32, f32, f32), look: (f32, f32)) {
        let at = self.point(at.0, at.1, at.2);
        let turn = Basis::new((look.0 * self.side).atan2(look.1), 0.0);
        self.model.add(piece, at, &turn);
    }

    /// the same, but nothing goes through it, size is how much it takes along x and z
    fn put_solid(
        &mut self,
        piece: &Model,
        at: (f32, f32, f32),
        look: (f32, f32),
        size: (f32, f32),
    ) {
        self.put(piece, at, look);
        let wall = self.wall(at, (size.0, 0.0, size.1));
        self.walls.push(wall);
    }

    fn street_lamp(&mut self, x: f32, z: f32, color: Vec3) {
        self.put_solid(
            &furniture::street_lamp(),
            (x, 0.0, z),
            (-1.0, 0.0),
            (0.22, 0.22),
        );
        self.lamp((x - 1.3, 4.8, z), color, 15.0, 1.7);
    }

    fn shelter(&mut self, before: bool, last: Option<Ending>) {
        self.street_lamp(6.2, 4.5, LAMP);
        self.block((6.8, 0.0, 0.0), (3.6, 0.08, 6.0), DIRTY);
        // three walls and a roof, open to the road
        self.floor((7.3, 0.0, 0.0), (2.3, 0.05, 4.5), CONCRETE | FLOOR);
        self.solid((8.2, 0.0, 0.0), (0.12, 0.9, 4.0), BRICK | BRICKS);
        self.block((8.2, 0.9, 0.0), (0.06, 1.5, 4.0), BOARDS | WALL);
        for z in [-2.0, 2.0] {
            self.solid((7.4, 0.0, z), (1.6, 0.9, 0.12), BRICK | BRICKS);
            self.block((7.4, 0.9, z), (1.6, 1.5, 0.05), BOARDS | WALL);
            for x in [6.6, 8.2] {
                self.block((x, 0.0, z), (0.12, 2.42, 0.14), WOOD);
            }
        }
        for z in [-1.0, 0.0, 1.0] {
            self.block((8.15, 0.9, z), (0.08, 1.5, 0.08), WOOD);
        }
        self.block((7.25, 2.4, 0.0), (2.3, 0.1, 4.5), SHEET | RUST);
        self.block((6.12, 2.34, 0.0), (0.05, 0.2, 4.5), WOOD);
        self.put(&furniture::bench(3.0), (7.8, 0.0, 0.0), (-1.0, 0.0));
        let wall = self.wall((7.9, 0.0, 0.0), (0.45, 0.0, 3.0));
        self.walls.push(wall);
        if !before {
            self.rest_at(
                (7.75, 0.45, 0.0),
                (-1.0, 0.0),
                &[
                    "you wait for the bus.",
                    "there has never been a bus. there is only a bench.",
                ],
            );
        }
        let times = furniture::poster(&["LINE 23", "4:12", "4:12", "4:12"], 0.5, PAPER);
        self.put(&times, (8.1, 1.35, 1.45), (-1.0, 0.0));
        // it depends on where you think you are
        let state = if last == Some(Ending::Awake) {
            self.look(
                (7.5, 1.3, 1.9),
                "read",
                &[
                    "the photo is from tomorrow.",
                    "you are in a bed. you look well.",
                ],
            );
            "FOUND"
        } else {
            "MISSING"
        };
        let missing = furniture::poster(&[state, "YOU"], 0.36, OLD);
        self.put(&missing, (7.5, 1.3, 1.95), (0.0, -1.0));
        self.put_solid(&furniture::bin(), (6.3, 0.0, 2.45), (-1.0, 0.0), (0.4, 0.4));
        self.solid((5.6, 0.0, -3.2), (0.08, 2.75, 0.08), RUSTY | METAL);
        // in front of the pole, not through it
        self.block((5.6, 2.1, -3.27), (0.7, 0.5, 0.04), PAPER);
        self.block((5.6, 2.08, -3.265), (0.76, 0.54, 0.02), METAL);

        if before {
            self.sign_to_driver("YOU", (5.6, 2.25, -3.3), 0.03, BLACK);
            // asleep on the bench, too tall for it
            self.put_sleeper();
            let sleeper = Model::default();
            self.thing((7.6, 0.7, 0.3), Use::Sleeper, "wake them up", sleeper);
            self.lamp((7.4, 2.2, 0.0), COLD, 6.0, 0.3);
        } else {
            self.sign_to_driver("23", (5.6, 2.2, -3.3), 0.045, BLACK);
            self.look(
                (5.6, 1.9, -3.2),
                "read",
                &[
                    "line 23. last stop.",
                    "someone scratched out where it goes.",
                ],
            );
            if last == Some(Ending::Snow) {
                let snowman = crate::oddities::snowman(0);
                self.put_solid(&snowman, (4.7, 0.0, 2.9), (-0.9, -0.4), (0.8, 0.8));
                let lines = &["it is not cold here.", "it doesn't melt. it is sweating."];
                self.look((4.7, 1.2, 2.9), "touch its face", lines);
            }
            if last == Some(Ending::Seat) {
                let mut toy = Model::default();
                crate::oddities::toy_car(&mut toy, Vec3::default());
                self.put(&toy, (7.65, 0.5, -0.9), (-1.0, 0.3));
                let lines = &[
                    "a toy car. it is parked very carefully.",
                    "someone small has waited here. they got tired.",
                ];
                self.look((7.6, 0.8, -0.9), "look", lines);
            }
            if last == Some(Ending::Water) {
                // from the bench to the road
                for i in 0..9 {
                    let random = |k: i32| salted(i, 870 + k);
                    let long = 0.25 + random(0) * 0.4;
                    let x = 7.5 - i as f32 * 0.16;
                    let z = -0.9 + (random(1) - 0.5) * 0.9;
                    let wide = long * (0.6 + random(2) * 0.5);
                    let at = self.point(x, 0.082 + i as f32 * 0.001, z);
                    self.model
                        .ball(at, vec3(long * 0.6, 0.004, wide * 0.6), 10, PUDDLE);
                }
                let lines = &[
                    "it is wet, but it hasn't rained.",
                    "the steps come from the road. they only come.",
                ];
                self.look((7.2, 0.3, -0.9), "touch the floor", lines);
            }
            if last == Some(Ending::Garden) {
                // all around, and one of them on your side of the bench
                for i in 0..16 {
                    let random = |k: i32| salted(i, 840 + k);
                    let z = -4.2 + i as f32 * 0.55;
                    let x = 8.9 + random(0) * 1.6;
                    let turn = (random(1) - 0.8, random(2) - 0.5);
                    self.put(&crate::grass::flower(i), (x, 0.0, z), turn);
                }
                self.put(&crate::grass::flower(3), (7.95, 0.42, -0.9), (-1.0, 0.1));
                let lines = &["it has grown where you were lying.", "it is still warm."];
                self.look((7.9, 1.2, -0.9), "smell it", lines);
            }
            if last == Some(Ending::Back) {
                self.put_sleeper();
                let lines = &[
                    "they have your shoes on.",
                    "they breathe out when you breathe in.",
                ];
                self.look((7.6, 0.6, 0.3), "look", lines);
            } else {
                self.look((7.8, 0.6, 0.8), "look", &["the bench is still warm."]);
            }
        }
    }

    fn gas_station(&mut self, visit: i32, last: Option<Ending>) {
        // the third time everything has grown
        let k = if visit >= 3 { 1.45 } else { 1.0 };
        self.floor((13.0, 0.0, 0.0), (17.0, 0.06, 24.0), CONCRETE | FLOOR);

        // the second one belongs to a dinosaur
        let dino = visit == 2;
        let (pillar, edge) = if dino {
            (PAINT | GREEN, PAPER)
        } else {
            (RUSTY | METAL, PLASTER | OLD)
        };
        let (low, high) = if dino {
            (GOLD, PAINT | GREEN)
        } else {
            (GLOW | RED, GLOW | WARM)
        };

        // roof over the pumps
        let roof = 4.4 * k;
        for z in [-5.0, 5.0] {
            self.solid((9.0, 0.0, z), (0.3, roof, 0.3), pillar);
            self.block((9.0, 0.06, z), (0.55, 0.5, 0.55), CONCRETE | WALL);
            self.block((9.0, roof - 0.25, z), (5.5, 0.25, 0.14), RUSTY | METAL);
        }
        self.floor((9.0, roof, 0.0), (7.0, 0.14, 15.0), SHEET | WALL);
        for (x, wide) in [(5.48, 0.08), (12.52, 0.08)] {
            self.block((x, roof - 0.04, 0.0), (wide, 0.72, 15.0), edge);
        }
        for z in [-7.5, 7.5] {
            self.block((9.0, roof - 0.04, z), (7.1, 0.72, 0.08), edge);
        }
        self.block((5.42, roof + 0.02, 0.0), (0.05, 0.09, 15.1), low);
        let top = if dino { 0.64 } else { 0.52 };
        self.block((5.42, roof + top, 0.0), (0.05, 0.05, 15.1), high);
        if dino {
            self.put(&snacks::name(1.25), (5.3, roof + 0.02, 1.4), (-1.0, 0.0));
            self.put(&snacks::dino(2.9), (5.2, roof - 0.1, -3.9), (-1.0, 0.0));
        } else {
            self.sign_to_road("LAST GAS", (5.4, roof + 0.2, 0.0), 0.036, RED);
        }
        for z in [-4.0, 0.0, 4.0] {
            let broken = visit == 2 && z == 0.0;
            self.block((9.0, roof - 0.06, z), (0.7, 0.08, 2.6), METAL);
            for x in [-0.16, 0.16] {
                let tube = if broken { DIRTY } else { GLOW | WARM };
                self.block((9.0 + x, roof - 0.1, z), (0.07, 0.05, 2.4), tube);
            }
        }
        let color = [LAMP, COLD, BLOOD][(visit - 1).clamp(0, 2) as usize];
        self.lamp((9.0, roof - 0.4, 3.0), color, 17.0, 2.2);
        self.lamp((9.0, roof - 0.4, -4.0), color * 0.8, 13.0, 1.6);

        let number = if visit == 1 { "0.00" } else { "4:12" };
        let pump = furniture::pump(number, k);
        self.block((9.0, 0.06, 0.0), (1.3, 0.12, 7.0), CONCRETE | WALL);
        for z in [-2.2, 2.2] {
            self.put_solid(&pump, (9.0, 0.16, z), (-1.0, 0.0), (0.6, 1.0));
        }
        for z in [-3.7, 3.7] {
            self.put_solid(
                &furniture::bollard(),
                (9.0, 0.06, z),
                (-1.0, 0.0),
                (0.15, 0.15),
            );
        }
        // oil that nobody cleaned, and lines to park
        for (x, z, size) in [(7.3, 1.2, 1.1), (7.8, -3.0, 0.7), (11.0, 2.8, 0.9)] {
            let at = self.point(x, 0.064, z);
            // it went where the ground is lower
            let edge = |i: i32| {
                let (sin, cos) = (i as f32 / 18.0 * TAU).sin_cos();
                let far = noise(cos * 1.7 + x, sin * 1.7 + z, 187);
                at + vec3(cos * 1.25, 0.0, sin) * (size * (0.25 + far * 0.95))
            };
            for i in 0..18 {
                self.model.triangle([at, edge(i + 1), edge(i)], STAIN);
            }
        }
        for z in [7.4, 9.4, 11.4] {
            self.block((13.2, 0.055, z), (3.6, 0.012, 0.1), PAPER);
        }

        if visit < 3 {
            for z in [-2.2, 2.2] {
                let action = Use::Pump(visit);
                self.thing((8.9, 1.2, z), action, "use the pump", Model::default());
            }
            // on the ground, turned as someone left it
            let mut can = Model::default();
            can.add(
                &furniture::can(),
                Vec3::default(),
                &Basis::new(self.side * 0.7, 0.0),
            );
            self.thing((8.0, 0.46, -3.3), Use::Can(visit), "take the can", can);
        }
        self.shop(visit);
        self.solid((5.4, 0.0, -10.5), (0.22, 6.0 * k, 0.22), RUSTY | METAL);
        self.solid((5.4, 0.0, -10.5), (0.8, 0.5, 0.8), BRICK | BRICKS);
        self.block(
            (5.4, 6.0 * k, -10.5),
            (3.4, 1.5, 0.24),
            if dino { GLOW | 0x00B8BCB0 } else { OLD },
        );
        for (y, high) in [(5.94, 0.08), (7.46, 0.08)] {
            self.block((5.4, y * k, -10.5), (3.56, high, 0.34), low);
        }
        if dino {
            self.put(&snacks::name(0.68), (5.4, 6.4, -10.68), (0.0, -1.0));
        } else {
            let brand = ["GAS", "", "YOU"][(visit - 1).clamp(0, 2) as usize];
            self.sign_to_driver(brand, (5.4, 6.25 * k, -10.64), 0.15, GLOW | WARM);
        }
        self.block((5.4, 4.7 * k, -10.5), (2.2, 0.9, 0.14), BLACK);
        self.sign_to_driver("OIL 4.12", (5.4, 4.98 * k, -10.59), 0.038, GLOW | WARM);

        match visit {
            1 => {
                let mut tape = Model::default();
                // it looks at the one who comes in
                let turn = Basis::new((0.35 * self.side).atan2(-1.0), 0.0);
                tape.add(&furniture::tape(), Vec3::default(), &turn);
                self.thing(
                    (18.0, 1.056, 3.86),
                    Use::Take(Memory::Tape),
                    "take the tape",
                    tape,
                );
            }
            2 => {
                let receipt = self.lying_on(Memory::Receipt, vec3(0.3, 0.0, 1.0));
                let action = Use::Take(Memory::Receipt);
                self.thing((18.2, 1.02, 4.0), action, "take the receipt", receipt);
                // your car, already parked there
                let car = crate::car::outside(crate::car::paint(last));
                let at = self.point(11.6, 0.06, 0.6);
                self.model.add(&car, at, &Basis::new(0.0, 0.0));
                let wall = self.wall((11.6, 0.0, 0.6), (1.7, 1.4, 3.9));
                self.walls.push(wall);
                self.look(
                    (11.6, 1.0, 0.6),
                    "look inside",
                    &[
                        "it is your car.",
                        "the engine is cold. it has been here for years.",
                    ],
                );
            }
            _ => {
                // everyone is here
                let mut members = Vec::new();
                for i in 0..13 {
                    let at = |salt| salted(i + self.index * 50, salt);
                    let (x, z) = (15.9 + at(92) * 4.4, -5.2 + at(93) * 8.2);
                    members.push(Figure {
                        who: cast::ALL[(at(95) * (cast::NORMAL as f32 - 0.01)) as usize],
                        at: self.point(x, 0.08, z),
                        height: 1.55 + at(94) * 0.5,
                        looking: Some(self.point(0.0, 0.0, 0.0)),
                    });
                }
                let crowd = Crowd {
                    center: self.point(17.0, 0.0, 0.0),
                    members,
                };
                self.walls.extend(crowd.walls());
                self.crowd = Some(crowd);
            }
        }
    }

    /// the shop of a gas station, with the door open
    fn shop(&mut self, visit: i32) {
        let dino = visit == 2;
        let bricks = if dino {
            PLASTER | PAPER
        } else {
            BRICK | BRICKS
        };
        let (left, right) = (-6.0, 6.0);
        self.floor((18.0, 0.0, 0.0), (6.0, 0.08, 12.0), TILES | OLD);
        self.solid((21.0, 0.0, 0.0), (0.2, 3.2, 12.0), bricks);
        self.solid((18.0, 0.0, left), (6.0, 3.2, 0.2), bricks);
        self.solid((18.0, 0.0, right), (6.0, 3.2, 0.2), bricks);
        for z in [-3.4, 3.4] {
            self.solid((15.0, 0.0, z), (0.2, 0.9, 5.2), bricks);
            self.block((14.98, 0.9, z), (0.3, 0.06, 5.2), WOOD);
        }
        for z in [-6.0, -3.4, 3.4, 6.0] {
            self.block((15.0, 0.9, z), (0.12, 1.7, 0.12), RUSTY | METAL);
        }
        for z in [-0.82, 0.82] {
            self.block((15.0, 0.0, z), (0.2, 2.6, 0.12), RUSTY | METAL);
        }
        let front = if dino { PAPER } else { PLASTER | OLD };
        self.block((15.0, 2.6, 0.0), (0.2, 0.6, 12.0), front);
        if dino {
            self.put(&snacks::name(1.0), (14.5, 3.42, 0.0), (-1.0, 0.0));
        }
        // a roof that goes out over the windows, with a gutter
        self.floor((17.8, 3.2, 0.0), (6.9, 0.14, 12.5), SHEET | DIRTY);
        self.block((14.32, 3.12, 0.0), (0.12, 0.14, 12.5), RUSTY | METAL);
        self.block((14.32, 0.1, 6.1), (0.09, 3.1, 0.09), RUSTY | METAL);
        self.put(&furniture::air_box(), (17.0, 3.34, 3.0), (-1.0, 0.0));
        // cloth over the windows, red and white
        for i in 0..20 {
            let z = -5.7 + i as f32 * 0.6;
            let color = if i % 2 == 1 {
                PAPER
            } else if dino {
                GOLD
            } else {
                RED
            };
            let p = |x: f32, y: f32, z: f32| self.point(x, y, z);
            let (high, low) = (2.98, 2.62);
            let cloth = [
                p(14.9, high, z),
                p(14.9, high, z + 0.6),
                p(14.1, low, z + 0.6),
                p(14.1, low, z),
            ];
            self.model.quad(cloth, color);
            self.block((14.1, low - 0.13, z + 0.3), (0.02, 0.14, 0.58), color);
        }
        self.lamp((18.0, 2.8, 0.0), COLD, 9.0, 0.0);
        for z in [-3.4, 0.4] {
            self.block((18.0, 3.1, z), (0.34, 0.07, 2.4), METAL);
            for x in [-0.08, 0.08] {
                self.block((18.0 + x, 3.06, z), (0.05, 0.05, 2.3), GLOW | PAPER);
            }
        }
        for (x, z, look, long) in [
            (20.88, 0.0, (-1.0, 0.0), 11.8),
            (18.0, right - 0.12, (0.0, -1.0), 5.8),
            (18.0, left + 0.12, (0.0, 1.0), 5.8),
        ] {
            let wall = furniture::inside_wall(long, 3.1, WALLPAPER);
            self.put(&wall, (x, 0.08, z), look);
        }

        // someone still fills the shelves
        self.put_solid(
            &furniture::counter(3.2),
            (18.6, 0.06, 4.0),
            (0.0, -1.0),
            (3.2, 0.7),
        );
        // the one who works here was eating
        self.put(&snacks::ambrosia(), (18.1, 1.056, 3.8), (0.25, -1.0));
        for (z, salt) in [(-4.2, 1), (-1.9, 20)] {
            let shelf = furniture::shelf(3.4, salt + visit * 7);
            self.put_solid(&shelf, (18.4, 0.08, z), (0.0, 1.0), (3.4, 0.5));
        }
        self.put_solid(
            &furniture::fridge(3),
            (20.5, 0.08, 0.6),
            (-1.0, 0.0),
            (0.72, 2.4),
        );
        self.lamp((19.7, 1.2, 0.6), COLD * 0.5, 3.5, 0.0);
        self.put_solid(
            &furniture::drawers(0.9, 0.95, 3),
            (20.6, 0.08, -3.0),
            (-1.0, 0.0),
            (0.5, 0.9),
        );
        self.put(
            &furniture::coffee_machine(),
            (20.6, 1.03, -3.0),
            (-1.0, 0.0),
        );
        self.look(
            (20.5, 1.2, -3.0),
            "take a coffee",
            if visit == 1 {
                &[
                    "better not.",
                    "it is fresh. there is nobody here to make it.",
                ]
            } else {
                &["better not.", "the last one is still in your lap."]
            },
        );
        self.put(&furniture::clock(), (20.84, 2.45, -3.0), (-1.0, 0.0));
        self.put_solid(
            &snacks::stand(),
            (16.2, 0.08, 5.6),
            (0.0, -1.0),
            (1.24, 0.45),
        );
        self.look(
            (16.2, 1.2, 5.45),
            "take a snack",
            if dino {
                &[
                    "everything here is from the island.",
                    "you have never told anyone about the island.",
                ]
            } else {
                &["it tastes like the beach.", "the bag was already empty."]
            },
        );
        if visit < 3 {
            // the bell is on the counter
            let bell = (18.6 + 3.2 * 0.06 * self.side, 1.08, 3.8);
            self.thing(bell, Use::Bell, "ring the bell", Model::default());
        }
        if visit == 1 {
            // someone left it on the window
            let tool = furniture::screwdriver();
            let action = Use::Part(Part::Screwdriver);
            self.thing((15.04, 0.99, 2.6), action, "take the screwdriver", tool);
        }
        self.put_solid(
            &furniture::magazines(),
            (15.35, 0.08, 1.9),
            (1.0, 0.0),
            (0.36, 0.95),
        );
        self.look(
            (15.4, 1.1, 1.9),
            "read one",
            &["every face has the eyes cut out.", "the date is next week."],
        );
        self.put_solid(
            &furniture::boxes(4, visit),
            (20.3, 0.08, 5.3),
            (0.0, -1.0),
            (1.05, 0.6),
        );
        let posters: [&[&str]; 3] = [
            &["MISSING", "SINCE", "4:12"],
            &["MISSING", "THIS ONE", "TOO"],
            &["FOUND"],
        ];
        let poster = furniture::poster(posters[(visit - 1).clamp(0, 2) as usize], 0.5, PAPER);
        self.put(&poster, (14.88, 1.2, -1.15), (-1.0, 0.0));
        self.put(&poster, (17.2, 1.5, 5.82), (0.0, -1.0));

        // the wall outside
        self.put_solid(
            &furniture::ice_box(),
            (14.45, 0.06, 4.6),
            (-1.0, 0.0),
            (0.75, 1.6),
        );
        self.put_solid(
            &furniture::drinks_machine(),
            (14.45, 0.06, -4.9),
            (-1.0, 0.0),
            (0.75, 0.95),
        );
        self.lamp((13.6, 1.4, -4.9), COLD * 0.5, 4.5, 0.4);
        self.put_solid(
            &furniture::bin(),
            (14.5, 0.06, 1.5),
            (-1.0, 0.0),
            (0.4, 0.4),
        );
        for (z, color) in [(-7.1, 0x00404C70), (-7.8, RUST)] {
            self.put_solid(
                &furniture::barrel(color),
                (15.8, 0.06, z),
                (-1.0, 0.0),
                (0.56, 0.56),
            );
        }
        self.put_solid(
            &furniture::tires(4),
            (16.7, 0.06, -7.2),
            (-1.0, 0.0),
            (0.64, 0.64),
        );

        // the sign says something else each time
        let name = ["OPEN", "OPEN", "NEPO"][(visit - 1).clamp(0, 2) as usize];
        self.block((14.86, 2.06, -2.6), (0.03, 0.46, 1.5), BLACK);
        self.sign_to_road(name, (14.82, 2.14, -2.6), fit(name, 1.4, 0.045), GLOW | RED);
    }

    fn phone(&mut self) {
        let x = 5.6;
        self.put(&furniture::booth(), (x, 0.0, 0.0), (-1.0, 0.0));
        for (dx, dz) in [(-0.53, -0.53), (0.53, -0.53), (0.53, 0.53), (-0.53, 0.53)] {
            let wall = self.wall((x + dx, 0.0, dz), (0.1, 0.0, 0.1));
            self.walls.push(wall);
        }
        for (dx, dz, wide, long) in [
            (0.53, 0.0, 0.06, 1.0),
            (0.0, -0.53, 1.0, 0.06),
            (0.0, 0.53, 1.0, 0.06),
        ] {
            let wall = self.wall((x + dx, 0.0, dz), (wide, 0.0, long));
            self.walls.push(wall);
        }
        self.lamp((x, 2.3, 0.0), COLD * 1.2, 9.0, 1.3);
        let action = Use::Take(Memory::Voice);
        self.thing((x + 0.25, 1.4, 0.0), action, "answer", Model::default());
        // the wire goes up and there is nothing holding it
        let (low, high) = (self.point(x, 2.7, 0.0), self.point(x + 2.0, 40.0, 9.0));
        self.model.stick(low, high, (0.05, 0.2), 3, BLACK);
    }

    fn motel(&mut self) {
        self.floor((10.0, 0.0, 0.0), (9.0, 0.05, 30.0), CONCRETE | FLOOR);
        self.street_lamp(6.0, -13.0, LAMP);
        self.solid((5.2, 0.0, 12.5), (0.2, 5.6, 0.2), RUSTY | METAL);
        self.solid((5.2, 0.0, 12.5), (0.9, 0.45, 0.9), BRICK | BRICKS);
        self.block((5.2, 4.0, 12.5), (3.6, 1.4, 0.2), BLACK);
        for y in [3.94, 5.38] {
            self.block((5.2, y, 12.5), (3.76, 0.07, 0.3), GLOW | RED);
        }
        self.sign_to_driver("MOTEL", (5.2, 4.55, 12.38), 0.1, GLOW | RED);
        self.sign_to_driver("NO VACANCY", (5.2, 4.18, 12.38), 0.04, GLOW | WARM);
        self.lamp((5.2, 4.4, 11.5), BLOOD, 11.0, 1.6);
        // an arrow of bulbs that points at the ground
        for i in 0..5 {
            let at = self.point(5.2, 3.75 - i as f32 * 0.16, 12.36);
            self.model
                .ball(at, vec3(0.045, 0.045, 0.045), 5, GLOW | WARM);
            if i < 3 {
                for x in [-1.0, 1.0] {
                    let at = at + vec3(x * (0.13 + i as f32 * 0.13), -0.64 + i as f32 * 0.3, 0.0);
                    self.model
                        .ball(at, vec3(0.045, 0.045, 0.045), 5, GLOW | WARM);
                }
            }
        }

        // five rooms in a row, the fourth is the open one
        let (front, back) = (14.5, 20.0);
        self.solid((back, 0.0, 0.0), (0.2, 3.0, 25.0), PLASTER | OLD);
        self.floor((17.5, 3.0, 0.0), (7.0, 0.2, 25.8), SHEET | RUST);
        self.floor((13.0, 2.86, 0.0), (2.4, 0.16, 25.8), BOARDS | WOOD);
        self.block((11.82, 2.8, 0.0), (0.06, 0.26, 25.8), WOOD);
        // a walk with posts in front of the doors
        self.floor((13.2, 0.0, 0.0), (2.6, 0.08, 25.4), BOARDS | WOOD);
        for z in [-12.4, -7.5, -2.5, 2.5, 7.5, 12.4] {
            self.solid((12.0, 0.0, z), (0.13, 2.86, 0.13), WOOD);
        }
        for i in 0..6 {
            let z = -12.5 + i as f32 * 5.0;
            self.solid(
                ((front + back) / 2.0, 0.0, z),
                (back - front, 3.0, 0.2),
                PLASTER | OLD,
            );
        }
        for i in 0..5 {
            let z = -10.0 + i as f32 * 5.0;
            // wall with a window on the left and the door on the right
            self.solid((front, 0.0, z - 1.3), (0.2, 1.0, 2.4), BRICK | BRICKS);
            self.block((front, 2.2, z - 1.3), (0.2, 0.8, 2.4), PLASTER | OLD);
            self.solid((front, 0.0, z + 1.85), (0.2, 3.0, 1.3), PLASTER | OLD);
            self.block((front, 2.2, z + 0.55), (0.2, 0.8, 1.3), PLASTER | OLD);
            self.block((front - 0.06, 0.97, z - 1.3), (0.24, 0.07, 2.5), WOOD);
            self.block((front - 0.06, 2.2, z - 1.3), (0.16, 0.08, 2.5), WOOD);
            self.block((front - 0.04, 1.0, z - 1.3), (0.08, 1.2, 0.05), WOOD);
            self.put(
                &furniture::air_box(),
                (front - 0.2, 0.25, z - 1.3),
                (-1.0, 0.0),
            );
            // a small lamp next to each door, some of them still work
            let lit = i == 3 || salted(i + self.index * 9, 332) < 0.5;
            let at = self.point(front - 0.16, 1.95, z + 1.45);
            let bulb = if lit { GLOW | WARM } else { DIRTY };
            self.model.ball(at, vec3(0.07, 0.1, 0.07), 7, bulb);
            if lit {
                self.lamp((front - 0.35, 1.9, z + 1.45), LAMP * 0.4, 4.0, 0.3);
            }
            let number = ["1", "2", "3", "4", "4"][i as usize];
            if i == 3 {
                // this one can be opened, `turn_room` puts the door
                self.sign_to_road(number, (front - 0.12, 1.6, z + 1.75), 0.03, PAPER);
                continue;
            }
            // closed curtains, and in one of them someone looks out
            self.block((front + 0.06, 1.0, z - 1.3), (0.04, 1.2, 2.4), BLACK);
            let cloth = furniture::curtains(2.1, 1.18, CURTAIN);
            self.put(&cloth, (front + 0.02, 1.02, z - 1.3), (-1.0, 0.0));
            self.put(
                &furniture::door(DOOR, number),
                (front, 0.02, z + 0.55),
                (-1.0, 0.0),
            );
            let wall = self.wall((front, 0.0, z + 0.55), (0.16, 0.0, 1.3));
            self.walls.push(wall);
        }
        self.put_solid(
            &furniture::drinks_machine(),
            (13.9, 0.08, -4.9),
            (-1.0, 0.0),
            (0.75, 0.95),
        );
        self.lamp((13.0, 1.4, -4.9), COLD * 0.5, 4.5, 0.4);
        self.put_solid(
            &furniture::ice_box(),
            (13.9, 0.08, 9.5),
            (-1.0, 0.0),
            (0.75, 1.6),
        );
        self.seat(
            (13.7, 0.08, 1.5),
            (-1.0, 0.2),
            &[
                "from here the car can be seen.",
                "someone has sat here every night to look at it.",
            ],
        );
        self.put_solid(
            &furniture::bin(),
            (13.9, 0.08, -7.6),
            (-1.0, 0.0),
            (0.4, 0.4),
        );
        let knock = (front - 0.2, 1.1, 10.5);
        self.thing(knock, Use::Knock, "knock", Model::default());
        self.look(
            (front - 0.2, 1.1, -4.5),
            "listen",
            &[
                "a television, turned low.",
                "it is describing this parking lot.",
            ],
        );

        // the room
        let z = 5.0;
        self.floor((17.2, 0.0, z), (5.4, 0.08, 4.8), BOARDS | WOOD);
        self.put(&furniture::rug(1.8, 2.6), (16.4, 0.08, z + 0.6), (0.0, 1.0));
        self.floor((17.2, 2.9, z), (5.4, 0.06, 4.8), PLASTER | OLD);
        for (x, zed, look, long) in [
            (17.2, z - 2.38, (0.0, 1.0), 5.3),
            (17.2, z + 2.38, (0.0, -1.0), 5.3),
            (19.88, z, (-1.0, 0.0), 4.8),
        ] {
            let paper = furniture::inside_wall(long, 2.9, WALLPAPER);
            self.put(&paper, (x, 0.06, zed), look);
        }
        let cloth = furniture::curtains(2.2, 1.2, CURTAIN);
        self.put(&cloth, (front + 0.1, 1.0, z - 1.3), (1.0, 0.0));
        self.lamp((19.2, 1.3, z + 1.7), LAMP, 6.5, 0.25);
        self.put_solid(
            &furniture::drawers(0.5, 0.62, 2),
            (19.5, 0.08, z + 1.75),
            (-1.0, 0.0),
            (0.5, 0.5),
        );
        self.put(&furniture::table_lamp(), (19.5, 0.7, z + 1.75), (-1.0, 0.0));
        self.put_solid(&furniture::bed(), (18.75, 0.08, z), (-1.0, 0.0), (2.2, 1.6));
        self.put(&furniture::picture(3), (19.82, 1.55, z), (-1.0, 0.0));
        self.put(&furniture::picture(2), (17.3, 1.5, z + 2.32), (0.0, -1.0));
        self.put(&furniture::clock(), (17.6, 2.0, z - 2.32), (0.0, 1.0));
        self.put_solid(
            &furniture::drawers(1.1, 0.7, 2),
            (15.6, 0.0, z - 2.0),
            (0.0, 1.0),
            (1.1, 0.5),
        );
        self.seat(
            (19.2, 0.08, z - 1.7),
            (-1.0, 0.6),
            &[
                "you watch the bed for a while.",
                "the shape under the blanket breathes with you.",
            ],
        );
        let at = self.point(15.6, 0.7, z - 2.0);
        let television = Television::new(10_000 + self.index, &mut self.model, at, 0.0);
        self.things.push(television.thing());
        self.television = Some(television);
        let photo = self.lying_on(Memory::Photo, vec3(self.side, 0.0, 0.25));
        let action = Use::Take(Memory::Photo);
        self.thing((17.9, 0.64, z - 0.35), action, "take the photograph", photo);
        self.turn_room(false);
    }

    fn toll(&mut self, open: bool, last: Option<Ending>) {
        // booth next to the road, with a table and two chairs
        self.floor((5.8, 0.0, 0.0), (5.0, 0.1, 6.0), CONCRETE | FLOOR);
        self.solid((8.2, 0.0, 0.0), (0.15, 2.8, 5.0), BRICK | BRICKS);
        self.solid((5.7, 0.0, 2.5), (5.0, 2.8, 0.15), BRICK | BRICKS);
        self.solid((7.0, 0.0, -2.5), (2.4, 2.8, 0.15), BRICK | BRICKS);
        self.solid((3.3, 0.0, 1.3), (0.15, 1.0, 2.4), BRICK | BRICKS);
        self.block((3.26, 1.0, 1.3), (0.3, 0.07, 2.5), WOOD);
        for z in [0.1, 1.3] {
            self.block((3.3, 1.0, z), (0.08, 1.8, 0.08), WOOD);
        }
        self.block((3.3, 0.0, -2.4), (0.14, 2.8, 0.14), RUSTY | METAL);
        self.block((5.7, 2.8, 0.0), (5.8, 0.1, 5.8), SHEET | RUST);
        self.block((5.7, 2.72, -2.85), (5.8, 0.26, 0.06), WOOD);
        self.block((2.84, 2.72, 0.0), (0.06, 0.26, 5.8), WOOD);
        for (x, z, look, long) in [
            (8.1, 0.0, (-1.0, 0.0), 4.8),
            (5.8, 2.4, (0.0, -1.0), 4.7),
            (7.0, -2.4, (0.0, 1.0), 2.3),
        ] {
            let wall = furniture::inside_wall(long, 2.7, WALLPAPER);
            self.put(&wall, (x, 0.1, z), look);
        }
        self.block((4.6, 2.32, -2.68), (1.36, 0.5, 0.05), BLACK);
        self.block((4.6, 2.79, -2.68), (0.05, 0.1, 0.03), METAL);
        let dot = fit("TOLL", 1.26, 0.05);
        self.sign_to_driver("TOLL", (4.6, 2.4, -2.72), dot, GLOW | RED);
        self.block((6.9, 2.04, -2.57), (2.2, 0.28, 0.03), BLACK);
        let rule = "ONE FACE PER CAR";
        self.sign_to_driver(rule, (6.9, 2.1, -2.6), fit(rule, 2.1, 0.022), PAPER);
        self.put(&furniture::clock(), (5.8, 2.15, 2.34), (0.0, -1.0));
        let faces = [(4.2, 3), (7.2, 1)];
        for (x, people) in faces {
            self.put(&furniture::picture(people), (x, 1.45, 2.34), (0.0, -1.0));
        }
        let rules = furniture::poster(&["DO NOT", "WAKE", "THE", "DRIVER"], 0.5, OLD);
        self.put(&rules, (8.04, 1.2, 0.2), (-1.0, 0.0));
        self.put_solid(
            &furniture::drawers(1.0, 1.1, 4),
            (7.8, 0.1, -1.6),
            (-1.0, 0.0),
            (0.5, 1.0),
        );
        self.put_solid(
            &furniture::boxes(3, 5),
            (7.5, 0.1, 1.8),
            (-1.0, 0.0),
            (0.6, 1.0),
        );

        let table = furniture::table(vec3(1.5, 0.74, 0.9));
        self.put_solid(&table, (5.8, 0.0, 0.4), (0.0, 1.0), (1.5, 0.9));
        self.lamp((5.8, 2.1, 0.4), LAMP * 0.75, 6.0, 0.8);
        self.put(&furniture::hanging_lamp(0.6), (5.8, 2.22, 0.4), (0.0, 1.0));
        for (z, look) in [(-0.75, 1.0), (1.5, -1.0)] {
            self.put_solid(
                &furniture::chair(),
                (5.8, 0.1, z),
                (0.0, look),
                (0.45, 0.45),
            );
        }
        // he has been waiting for a while
        // if you lost the last time, it is you who has been waiting
        let (who, low) = if last == Some(Ending::Chair) {
            (Who::You, -0.42)
        } else {
            // low enough to have the arms on the table
            (Who::Keeper, -0.24)
        };
        self.figures.push(Figure {
            who,
            at: self.point(5.8, low, 0.98),
            height: 1.8,
            looking: None,
        });
        let wall = self.wall((5.8, 0.0, 1.3), (0.4, 1.8, 0.6));
        self.walls.push(wall);
        self.chair = Some((self.point(5.8, 1.22, -0.72), 0.0));

        // the machine of the barrier, and where the arm rests on the other side
        self.solid((3.6, 0.0, 3.2), (0.36, 1.12, 0.42), PAINT | 0x00A08038);
        self.block((3.6, 1.12, 3.2), (0.42, 0.05, 0.48), RUSTY | METAL);
        let lamp = self.point(3.6, 1.24, 3.2);
        self.model.ball(lamp, vec3(0.07, 0.09, 0.07), 7, GLOW | RED);
        self.solid((-3.1, 0.0, 3.2), (0.14, 0.86, 0.14), RUSTY | METAL);
        for z in [-0.11, 0.11] {
            self.block((-3.1, 0.86, 3.2 + z), (0.14, 0.24, 0.05), RUSTY | METAL);
        }
        if open {
            self.open_gate();
        } else {
            self.thing((5.8, 0.8, -0.6), Use::Sit, "sit down", Model::default());
            let wall = self.wall((0.3, 0.95, 3.2), (6.4, 0.14, 0.14));
            self.gate = Some((wall, self.arm(vec3(-self.side, 0.0, 0.0))));
        }
    }

    /// the arm of the barrier, from its machine towards a direction
    fn arm(&self, way: Vec3) -> Model {
        let mut bar = Model::default();
        let hinge = self.point(3.6, 0.95, 2.93);
        // the short end has the weight
        let heavy = hinge - way * 0.55;
        bar.stick(heavy, hinge, (0.05, 0.05), 6, METAL);
        bar.ball(heavy, vec3(0.13, 0.13, 0.11), 7, RUSTY | METAL);
        for i in 0..9 {
            let from = hinge + way * (i as f32 * 0.76);
            let color = if i % 2 == 0 { PAPER } else { RED };
            bar.stick(from, from + way * 0.76, (0.06, 0.06), 6, color);
        }
        bar.ball(hinge, vec3(0.1, 0.1, 0.09), 8, PAINT | METAL);
        bar
    }

    /// open or close the only room of the motel with something inside
    pub fn turn_room(&mut self, open: bool) {
        let (front, z) = (14.5, 5.0);
        self.things.retain(|thing| thing.action != Use::Room);
        let mut door = Model::default();
        let wall = if open {
            let leaf = furniture::leaf(DOOR, "4");
            let hinge = self.point(front - 0.1, 0.05, z + 1.18);
            let turn = Basis::new(if self.side > 0.0 { PI } else { 0.0 }, 0.0);
            door.add(&leaf, hinge, &turn);
            self.wall((front - 0.55, 0.0, z + 1.2), (1.0, 0.0, 0.06))
        } else {
            let turn = Basis::new(-self.side * PI / 2.0, 0.0);
            let at = self.point(front, 0.02, z + 0.55);
            door.add(&furniture::door(DOOR, "4"), at, &turn);
            let handle = (front, 1.1, z + 0.55);
            self.thing(handle, Use::Room, "open the door", Model::default());
            self.wall((front, 0.0, z + 0.55), (0.16, 0.0, 1.3))
        };
        self.gate = Some((wall, door));
    }

    /// next to the bed
    pub fn inside_room(&self) -> Vec3 {
        self.point(16.6, 0.0, 5.4)
    }

    /// someone pushes it from the other side
    pub fn give_key(&mut self) {
        self.thing(
            (14.1, 0.1, 10.5),
            Use::Key,
            "take the key",
            furniture::key(),
        );
    }

    /// the arm goes up and the road is free
    pub fn open_gate(&mut self) {
        if self.kind != Kind::Toll {
            return;
        }
        self.gate = None;
        let up = vec3(-self.side * 0.12, 1.0, 0.0).normalized();
        let arm = self.arm(up);
        self.model.triangles.extend(arm.triangles);
        self.model.changed();
    }

    fn house(&mut self) {
        let x = 16.0;
        self.street_lamp(5.0, -9.0, LAMP * 0.6);
        // stones that go to the door
        for i in 0..9 {
            let random = |salt| salted(i, salt) - 0.5;
            let at = self.point(3.6 + i as f32 * 0.92, 0.0, random(333) * 0.35);
            let size = 0.36 + random(334) * 0.12;
            let stone = [(size, 0.0), (size, 0.03), (size * 0.8, 0.05), (0.0, 0.05)];
            self.model.turned(at, &stone, 7, CONCRETE | WALL);
        }
        self.solid((x + 4.0, 0.0, 0.0), (0.2, 3.0, 8.0), BOARDS | OLD);
        self.solid((x, 0.0, -4.0), (8.0, 3.0, 0.2), BOARDS | OLD);
        self.solid((x, 0.0, 4.0), (8.0, 3.0, 0.2), BOARDS | OLD);
        self.solid((x - 4.0, 0.0, -2.4), (0.2, 3.0, 3.4), BOARDS | OLD);
        self.solid((x - 4.0, 0.0, 2.4), (0.2, 3.0, 3.4), BOARDS | OLD);
        self.block((x - 4.0, 2.2, 0.0), (0.2, 0.8, 1.6), BOARDS | OLD);
        // corners, and the frame of a door that nobody has seen
        for (dx, dz) in [(-4.0, -4.0), (-4.0, 4.0), (4.0, -4.0), (4.0, 4.0)] {
            self.block((x + dx, 0.0, dz), (0.3, 3.0, 0.3), WOOD);
        }
        for z in [-0.75, 0.75] {
            self.block((x - 4.04, 0.0, z), (0.26, 2.24, 0.12), WOOD);
        }
        self.block((x - 4.04, 2.14, 0.0), (0.26, 0.12, 1.6), WOOD);
        for (z, on) in [(-2.4, true), (2.4, false)] {
            let color = if on { GLOW | WARM } else { BLACK };
            self.block((x - 4.1, 1.1, z), (0.05, 1.0, 1.1), color);
            for side in [-0.58, 0.58] {
                self.block((x - 4.14, 1.04, z + side), (0.07, 1.12, 0.08), WOOD);
            }
            for (y, high) in [(1.04, 0.07), (2.1, 0.08), (1.57, 0.04)] {
                self.block((x - 4.14, y, z), (0.08, high, 1.24), WOOD);
            }
            self.block((x - 4.14, 1.1, z), (0.05, 1.0, 0.04), WOOD);
            // flowers under the window, dry for a long time
            self.block((x - 4.26, 0.82, z), (0.24, 0.2, 1.1), BOARDS | WOOD);
            for i in 0..9 {
                let foot = self.point(x - 4.26, 1.0, z - 0.45 + i as f32 * 0.11);
                let bend = vec3(
                    -self.side * salted(i, 335) * 0.2,
                    0.1,
                    salted(i, 336) * 0.2 - 0.1,
                );
                self.model.stick(foot, foot + bend, (0.008, 0.003), 3, RUST);
            }
        }
        self.floor((x, 0.0, 0.0), (8.0, 0.06, 8.0), BOARDS | WOOD);
        // a roof too steep for a house this small
        let roof = self.point(x, 3.0, 0.0);
        self.model
            .wedge(roof, vec3(9.0, 7.5, 9.0), 0.05, TILES | ROOF);
        self.block((x, 2.92, 0.0), (9.1, 0.12, 9.1), WOOD);
        self.block((x + 2.0, 4.0, -1.6), (0.7, 5.0, 0.7), BRICK | BRICKS);
        self.block((x + 2.0, 9.0, -1.6), (0.86, 0.16, 0.86), CONCRETE | WALL);

        for (dx, z, look, long) in [
            (3.88, 0.0, (-1.0, 0.0), 7.8),
            (0.0, -3.88, (0.0, 1.0), 7.8),
            (0.0, 3.88, (0.0, -1.0), 7.8),
            (-3.88, -2.4, (1.0, 0.0), 3.2),
            (-3.88, 2.4, (1.0, 0.0), 3.2),
        ] {
            let wall = furniture::inside_wall(long, 2.9, WALLPAPER);
            self.put(&wall, (x + dx, 0.06, z), look);
        }
        self.put(&furniture::hanging_lamp(0.75), (x, 2.18, 0.4), (0.0, 1.0));
        self.lamp((x, 2.1, 0.4), LAMP * 1.3, 11.0, 0.5);
        self.lamp((x - 4.6, 1.6, -2.4), LAMP * 0.7, 6.0, 0.7);
        // table for three, and a chair on the wall
        self.put(&furniture::rug(3.0, 2.6), (x + 0.4, 0.06, 0.4), (0.0, 1.0));
        let table = furniture::table(vec3(1.8, 0.75, 1.1));
        self.put_solid(&table, (x + 0.6, 0.0, 0.4), (0.0, 1.0), (1.8, 1.1));
        for (dx, dz, look) in [
            (-1.2, 0.4, (1.0, 0.0)),
            (0.6, -0.7, (0.0, 1.0)),
            (0.6, 1.5, (0.0, -1.0)),
        ] {
            self.seat(
                (x + dx, 0.06, dz),
                look,
                &["it is your place at the table.", "the plate is still warm."],
            );
        }
        let turn = Basis {
            right: vec3(0.0, 0.0, 1.0),
            up: vec3(-self.side, 0.0, 0.0),
            forward: vec3(0.0, self.side, 0.0),
        };
        let at = self.point(x + 3.84, 1.7, -2.0);
        self.model.add(&furniture::chair(), at, &turn);
        let wall = self.wall((x + 3.4, 0.0, -2.0), (1.0, 0.0, 0.5));
        self.walls.push(wall);
        for dz in [-0.1, 0.5] {
            let at = self.point(x + 0.6, 0.75, dz);
            let plate = [
                (0.07, 0.0),
                (0.13, 0.02),
                (0.125, 0.024),
                (0.06, 0.008),
                (0.0, 0.008),
            ];
            self.model.turned(at, &plate, 14, PAINT | PAPER);
        }
        self.put_solid(
            &furniture::stove(),
            (x + 3.5, 0.06, 3.3),
            (-1.0, 0.0),
            (0.6, 0.62),
        );
        self.put_solid(
            &furniture::drawers(1.5, 0.92, 3),
            (x + 3.6, 0.06, 2.1),
            (-1.0, 0.0),
            (0.5, 1.5),
        );
        self.put_solid(
            &furniture::drawers(1.2, 1.1, 4),
            (x - 0.4, 0.06, -3.6),
            (0.0, 1.0),
            (1.2, 0.5),
        );
        self.put(&furniture::table_lamp(), (x - 0.7, 1.16, -3.6), (0.0, 1.0));
        self.put(&furniture::clock(), (x + 1.0, 2.0, 3.82), (0.0, -1.0));
        for (dx, people) in [(-1.3, 4), (-0.4, 3), (0.5, 2), (1.4, 1)] {
            // each picture has one less
            self.put(
                &furniture::picture(people),
                (x + dx, 1.62, -3.82),
                (0.0, 1.0),
            );
        }
        // the drawings of the walls, all of them the same road
        for i in 0..7 {
            let random = |salt| salted(i, salt) - 0.5;
            let at = (x - 3.0 + i as f32 * 0.42, 1.2 + random(337) * 0.5, 3.82);
            self.put(&road_drawing(i), at, (0.0, -1.0));
        }
        let drawing = self.lying_on(Memory::Drawing, vec3(self.side, 0.0, -0.3));
        let action = Use::Take(Memory::Drawing);
        self.thing((x + 0.2, 0.78, 0.7), action, "take the drawing", drawing);
        self.look(
            (x + 3.6, 1.6, -2.0),
            "look",
            &[
                "there is a chair on the wall.",
                "from there, this would be the floor.",
            ],
        );

        // a swing without anything above it
        for z in [7.0, 7.5] {
            let (low, high) = (self.point(10.0, 0.5, z), self.point(10.4, 22.0, z));
            self.model.stick(low, high, (0.02, 0.05), 3, METAL);
        }
        self.solid((10.0, 0.45, 7.25), (0.3, 0.05, 0.6), WOOD);
        self.look(
            (10.0, 0.6, 7.25),
            "push it",
            &["it takes a long time to come back."],
        );
    }

    fn crash(&mut self, yours: bool) {
        // the red car against the only tree. If you are driving it, it isn't there yet
        let at = self.point(6.4, 0.12, 0.0);
        let turn = Basis::new(0.55 * self.side, -0.06);
        if !yours {
            self.wreck(at, &turn);
        }
        let trunk = self.point(7.6, -0.2, 2.6);
        let top = trunk + vec3(0.4, 9.0, 0.5);
        self.model.stick(trunk, top, (0.5, 0.3), 7, WOOD);
        for i in 0..9 {
            let from = trunk.lerp(top, 0.45 + i as f32 * 0.065);
            let angle = i as f32 * 2.4;
            let to = from + vec3(angle.cos() * 3.4, 1.7, angle.sin() * 3.4);
            self.model.stick(from, to, (0.14, 0.02), 4, WOOD);
        }
        let wall = self.wall((7.6, 0.0, 2.6), (0.9, 9.0, 0.9));
        self.walls.push(wall);
        // the marks of the wheels start in the middle of the road
        for i in 0..14 {
            let t = i as f32 / 14.0;
            let x = 0.6 + 5.0 * t * t;
            for side in [-0.6, 0.6] {
                self.block(
                    (x + side, 0.005, -11.0 + t * 10.0),
                    (0.2, 0.025, 0.75),
                    BLACK,
                );
            }
        }
        if yours {
            // whoever waits here can see who comes
            self.figures.push(Figure {
                who: Who::You,
                at: self.point(0.4, 0.0, 1.0),
                height: 1.75,
                looking: None,
            });
        }
    }

    /// someone remembers what happened here
    fn flowers(&mut self) {
        let base = self.point(5.2, 0.12, 3.4);
        for i in 0..11 {
            let random = |k: i32| salted(i, 820 + k) - 0.5;
            let from = base + vec3(random(0) * 0.16, 0.0, random(1) * 0.16);
            let to = from + vec3(random(2) * 0.4, 0.3 + random(3) * 0.14, random(4) * 0.4);
            self.model.stick(from, to, (0.007, 0.005), 4, 0x00305030);
            let color = [0x00B8B0A8, 0x00983040, 0x00C0A050][i as usize % 3];
            self.model.ball(to, vec3(0.045, 0.035, 0.045), 6, color);
        }
        for (x, z, high) in [(4.85, 3.15, 0.16), (4.8, 3.5, 0.1), (5.0, 3.8, 0.2)] {
            let at = self.point(x, 0.12, z);
            let top = at + vec3(0.0, high, 0.0);
            self.model.stick(at, top, (0.035, 0.032), 8, 0x00C8C0B0);
            let flame = top + vec3(0.0, 0.035, 0.0);
            self.model
                .ball(flame, vec3(0.012, 0.028, 0.012), 6, GLOW | WARM);
        }
        let photo = furniture::poster(&["4:12", "YOU"], 0.26, OLD);
        self.put(&photo, (5.45, 0.14, 3.45), (-1.0, 0.0));
        self.lamp((4.7, 0.6, 3.4), vec3(1.0, 0.6, 0.25), 5.0, 0.4);
        self.look(
            (5.2, 0.45, 3.4),
            "read the card",
            &["'drive carefully'.", "it is your handwriting."],
        );
    }

    fn wreck(&mut self, at: Vec3, turn: &Basis) {
        let car = crate::car::outside(crate::car::RED);
        self.model.add(&car, at, turn);
        for along in [-1.4, -0.7, 0.0, 0.7, 1.4] {
            let part = at + turn.forward * along;
            self.walls.push(Wall::new(part, 1.7, 1.2));
        }
        // there is no light under the car
        let under = at + turn.apply(vec3(0.0, 0.02, 0.0));
        self.model.block(under, vec3(1.1, 0.34, 2.2), BLACK);
        self.figures.push(Figure {
            who: Who::You,
            at: at + turn.apply(vec3(-0.36, -0.6, -0.25)),
            height: 1.75,
            looking: None,
        });

        self.lights.push(Light {
            at: at + turn.apply(vec3(0.0, 0.75, 1.6)),
            color: vec3(1.8, 1.7, 1.3),
            reach: 26.0,
            beam: Some((turn.forward, 0.75)),
            haze: 0.6,
        });
        self.lamp((6.0, 2.4, -1.0), BLOOD * 0.7, 9.0, 0.0);
        self.thing(
            (5.6, 1.0, -0.3),
            Use::Driver,
            "look at the driver",
            Model::default(),
        );
    }
}

/// what a child draws: a road that goes to the sky, and a yellow car getting bigger
fn road_drawing(number: i32) -> Model {
    let mut paper = Model::default();
    paper.block(Vec3::default(), vec3(0.32, 0.24, 0.006), PAPER);
    let ink = |x: f32, y: f32| vec3(x, y, 0.008);
    for side in [-1.0, 1.0] {
        paper.stick(
            ink(side * 0.12, 0.02),
            ink(side * 0.015, 0.17),
            (0.004, 0.004),
            3,
            BLACK,
        );
    }
    let size = 0.012 + number as f32 * 0.006;
    paper.block(ink(0.0, 0.05), vec3(size * 2.0, size, 0.004), RUST);
    // and someone next to it
    let foot = ink(0.1, 0.09);
    paper.stick(foot, foot + vec3(0.0, 0.07, 0.0), (0.005, 0.004), 3, BLACK);
    paper.ball(
        foot + vec3(0.0, 0.08, 0.0),
        vec3(0.012, 0.012, 0.003),
        6,
        BLACK,
    );
    paper
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_memory_is_somewhere_and_disappears_once_found() {
        let taken = |place: &Place| {
            let take = |thing: &Thing| match thing.action {
                Use::Take(memory) => Some(memory),
                _ => None,
            };
            place.things.iter().filter_map(take).collect::<Vec<_>>()
        };
        let mut found: Vec<Memory> = (0..9)
            .flat_map(|i| taken(&Place::new(i, &[], None)))
            .collect();
        // the name is not on the floor, it has to be won
        found.push(Memory::Name);
        assert_eq!(found.len(), MEMORIES);
        for i in 0..9 {
            // only the phone stays there, but nobody answers
            let left = taken(&Place::new(i, &found, None));
            assert!(left.iter().all(|&memory| memory == Memory::Voice));
        }
    }

    /// what is as high as you and has nothing solid around
    #[test]
    fn nothing_can_be_walked_through() {
        for index in -1..9 {
            let place = Place::new(index, &[], None);
            let mut free = std::collections::BTreeMap::new();
            for corner in place.model.triangles.iter().flat_map(|t| t.corners) {
                let own = corner - place.center;
                let (mut x, mut z) = (corner.x, corner.z);
                if (0.4..1.5).contains(&own.y) && !place.stay_out(&mut x, &mut z, 0.32) {
                    let key = (
                        (own.x * place.side * 2.0).round() as i32,
                        (own.z * 2.0).round() as i32,
                    );
                    *free.entry(key).or_insert(0) += 1;
                }
            }
            // you have to be able to get into the telephone box, and to touch the dry flowers
            let allowed = free.is_empty() || matches!(place.kind, Kind::Phone | Kind::House);
            assert!(allowed, "{:?} {free:?}", place.kind);
        }
    }
}
