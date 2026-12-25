use crate::biome::{Biome, blend};
use crate::body::{Hand, Pose};
use crate::camera::{Camera, View};
use crate::ground::{ground_height, is_deep};
use crate::input::Input;
use crate::light::Light;
use crate::road::{ROAD_HALF_WIDTH, road_center, road_heading};
use crate::shapes::{Model, Slice};
use crate::spanish::said;
use crate::story::Ending;
use crate::triangles::{GLASS, GLOW, MIRROR, PAINT, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};
use std::f32::consts::TAU;
use winit::keyboard::KeyCode;

/// speed gained per second, in meters per second
const ACCELERATION: f32 = 1.4;
/// top speed, in meters per second
const MAX_SPEED: f32 = 9.0;
/// top speed outside the road
const GRASS_SPEED: f32 = 4.0;
/// top speed with the wheels in the water
const WATER_SPEED: f32 = 1.3;
/// top speed in reverse
const REVERSE_SPEED: f32 = 2.0;
/// speed lost per second when braking, in meters per second
const BRAKE: f32 = 5.0;
/// speed lost per second when no key is pressed, in meters per second
const FRICTION: f32 = 0.6;
/// how fast the car turns with the wheel fully turned, in radians per second
const STEERING: f32 = 0.5;
/// part of the speed that goes to the outside of a curve on the ice
const SLIDE: f32 = 0.16;
/// how fast the wheel follows the keys, higher is snappier
const WHEEL_RESPONSE: f32 = 3.0;
/// speed where the steering reaches its maximum, in meters per second
const FULL_GRIP_SPEED: f32 = 2.8;
/// how fast the car follows the slope of the ground, higher is stiffer
const SUSPENSION: f32 = 7.0;

/// below this speed the car can be parked, in meters per second
const PARKING_SPEED: f32 = 1.0;
/// size of the car, in meters
pub const WIDTH: f32 = 1.66;
pub const LENGTH: f32 = 3.95;
/// it touches things with three circles in a row, this is their size in meters
pub const RADIUS: f32 = 0.85;

/// half of the distance between the axles, in meters
const AXLE: f32 = 1.2;
/// where the eyes of the driver are, from the middle of the car
const SEAT: Vec3 = vec3(-0.36, 1.17, -0.16);
/// on the dashboard, next to the wheel
const RADAR_AT: Vec3 = vec3(0.03, 1.0, 0.54);
/// what the door of the driver turns around
const HINGE: Vec3 = vec3(-0.83, 0.0, 0.72);
pub const WHEEL_CENTER: Vec3 = vec3(-0.36, 0.735, 0.4);

const BODY: u32 = 0x00584C62;
/// the car that is always against the tree
pub const RED: u32 = 0x00902428;
const WINDOW: u32 = 0x00161420;
const CHROME: u32 = PAINT | 0x009A96A0;
const SEATS: u32 = 0x00503038;
const CARPET: u32 = 0x00201C24;
const TIRES: u32 = 0x00141218;
const TAIL_LIGHT: u32 = 0x00B02C2C;
const HEADLIGHT: u32 = 0x00F6DC96;
const PLASTIC: u32 = 0x003C3844;
const RIM: u32 = 0x005C5866;
const DIAL: u32 = 0x00C88A3A;
const BLACK: u32 = 0x00100E14;

/// the door of the driver, seen from outside
struct Door {
    /// how open it is, in radians
    angle: f32,
    leaf: Model,
    /// the car without it, with the seats inside
    hole: Model,
}

pub struct Car {
    pub position: f32,
    pub offset: f32,
    pub heading: f32,
    pub speed: f32,
    height: f32,
    slope: f32,
    /// how high the floor is over the ground, under the front and the back wheels
    lift: (f32, f32),
    wheel: f32,
    /// how full the tank is, from 0 to 1, only the needle uses it
    pub fuel: f32,
    /// what the radio says
    pub display: &'static str,
    /// the dots of the radar, if there is one, 1 is the edge of its screen
    pub radar: Option<Vec<(f32, f32)>>,
    /// lamps that see through the fog
    pub lamps: bool,
    /// without fuel it only rolls
    pub empty: bool,
    /// how fast it goes to the outside of the curve on the ice, in meters per second
    slide: f32,
    /// angle of what hangs from the mirror, and how fast it changes
    sway: f32,
    sway_speed: f32,
    outside: Model,
    inside: Model,
    /// only while it is open
    door: Option<Door>,
    /// what hangs from the mirror
    charm: Model,
}

impl Car {
    /// last is how the dream before this one ended
    pub fn new(last: Option<Ending>) -> Car {
        let color = paint(last);
        let mut car = Car {
            position: 0.0,
            offset: road_center(0.0) + 0.2,
            heading: 0.0,
            speed: 0.0,
            height: 0.0,
            slope: 0.0,
            lift: (0.0, 0.0),
            wheel: 0.0,
            fuel: 1.0,
            radar: None,
            lamps: false,
            empty: false,
            slide: 0.0,
            display: "FM 4.12",
            sway: 0.0,
            sway_speed: 0.0,
            outside: outside(color),
            inside: inside(color),
            door: None,
            charm: charm(last),
        };
        (car.height, car.slope) = car.resting();
        car
    }

    /// height and slope the ground gives to the car
    fn resting(&self) -> (f32, f32) {
        let (sin, cos) = self.heading.sin_cos();
        let under =
            |along: f32| ground_height(self.offset + sin * along, self.position + cos * along);
        let (front, back) = (under(AXLE) + self.lift.0, under(-AXLE) + self.lift.1);
        ((front + back) / 2.0, ((front - back) / (2.0 * AXLE)).atan())
    }

    /// where the front and the back wheels are
    pub fn axles(&self) -> [(f32, f32); 2] {
        let (sin, cos) = self.heading.sin_cos();
        [AXLE, -AXLE].map(|along| (self.offset + sin * along, self.position + cos * along))
    }

    /// say how high the floor is under the front and the back wheels
    pub fn step_on(&mut self, front: f32, back: f32) {
        self.lift = (front, back);
    }

    /// the front wheels are in a pond, the puddles of the road don't count
    pub fn in_water(&self) -> bool {
        let x = self.offset + self.heading.sin() * AXLE;
        let z = self.position + self.heading.cos() * AXLE;
        is_deep(x, z)
    }

    /// where a car would be on the road, and its heading
    pub fn resting_on_road(z: f32) -> (Vec3, f32) {
        let x = road_center(z);
        (vec3(x, ground_height(x, z), z), road_heading(z))
    }

    /// move the car one frame, dt is the duration of the frame in seconds
    pub fn update(&mut self, input: &Input, dt: f32) {
        // the keys change the speed, S brakes first and then goes backwards
        let before = self.speed;
        let ice = blend(self.position).mix(|land| (land == Biome::Frost) as i32 as f32);
        let brake = BRAKE * (1.0 - 0.55 * ice);
        if input.is_key_down(KeyCode::KeyW) && !self.empty {
            let push = if self.speed < 0.0 {
                BRAKE
            } else {
                ACCELERATION
            };
            self.speed += push * dt;
        } else if input.is_key_down(KeyCode::KeyS) {
            let push = if self.speed > 0.0 {
                brake
            } else {
                ACCELERATION
            };
            self.speed -= push * dt;
        } else {
            let stop = (FRICTION * dt).min(self.speed.abs());
            self.speed -= stop * self.speed.signum();
        }

        let side = (self.offset - road_center(self.position)).abs();
        if side > ROAD_HALF_WIDTH + 1.0 && self.speed > GRASS_SPEED {
            self.speed -= BRAKE * 0.6 * dt;
        }
        if self.in_water() && self.speed > WATER_SPEED {
            self.speed -= BRAKE * dt;
        }
        self.speed = self.speed.clamp(-REVERSE_SPEED, MAX_SPEED);

        // where the keys want the wheel to be
        let key = |key| input.is_key_down(key) as i32 as f32;
        let target = key(KeyCode::KeyD) - key(KeyCode::KeyA);

        // the wheel moves there little by little
        self.wheel += (target - self.wheel) * (WHEEL_RESPONSE * dt).min(1.0);

        // a stopped car can't turn, and past a certain speed it doesn't turn any faster
        let grip = (self.speed / FULL_GRIP_SPEED).clamp(-1.0, 1.0);
        self.heading += self.wheel * STEERING * grip * dt;

        // a pendulum pushed by the curves
        let push = self.wheel * STEERING * grip * self.speed * 0.9 + (self.speed - before) * 0.2;
        self.sway_speed += (-self.sway * 55.0 - self.sway_speed * 1.6 - push * 6.0) * dt;
        self.sway = (self.sway + self.sway_speed * dt).clamp(-1.0, 1.0);

        // move towards where the car is looking, even with no key pressed
        self.position += self.speed * self.heading.cos() * dt;
        self.offset += self.speed * self.heading.sin() * dt;
        // the ice doesn't want to turn, and it takes a while to change its mind
        let out = -self.wheel * grip * self.speed * SLIDE * ice;
        self.slide += (out - self.slide) * (1.6 * dt).min(1.0);
        self.offset += self.slide * dt;

        let (height, slope) = self.resting();
        let follow = (SUSPENSION * dt).min(1.0);
        self.height += (height - self.height) * follow;
        self.slope += (slope - self.slope) * follow;
    }

    /// stop the car completely, only if it is almost stopped already
    pub fn park(&mut self) -> bool {
        if self.speed.abs() > PARKING_SPEED {
            return false;
        }
        self.speed = 0.0;
        self.wheel = 0.0;
        true
    }

    /// put the car somewhere else of the road, already resting on the ground
    pub fn put(&mut self, position: f32) {
        self.position = position;
        self.offset = road_center(position);
        self.heading = road_heading(position);
        self.lift = (0.0, 0.0);
        self.slide = 0.0;
        (self.height, self.slope) = self.resting();
    }

    /// middle of the three circles, from the front to the back
    pub fn circles(&self) -> [(f32, f32); 3] {
        let (sin, cos) = self.heading.sin_cos();
        let end = LENGTH / 2.0 - RADIUS;
        [end, 0.0, -end].map(|along| (self.offset + sin * along, self.position + cos * along))
    }

    pub fn at(&self) -> Vec3 {
        vec3(self.offset, self.height, self.position)
    }

    pub fn basis(&self) -> Basis {
        Basis::new(self.heading, self.slope)
    }

    /// what the driver sees
    pub fn view(&self, camera: &Camera) -> View {
        let basis = self.basis();
        View {
            eye: self.at() + basis.apply(SEAT),
            // the head turns on its own, it doesn't change where the car goes
            basis: basis.turn(&Basis::new(camera.look, camera.pitch)),
            bend: 0.0,
        }
    }

    pub fn headlights(&self) -> Light {
        let basis = self.basis();
        Light {
            at: self.at() + basis.apply(vec3(0.0, 0.75, 1.7)),
            color: if self.lamps {
                vec3(2.9, 2.4, 1.2)
            } else {
                vec3(2.3, 2.1, 1.5)
            },
            reach: if self.lamps { 74.0 } else { 52.0 },
            beam: Some((basis.apply(vec3(0.0, -0.05, 1.0)).normalized(), 0.8)),
            haze: 0.0,
        }
    }

    /// red light behind the car, stronger when braking
    pub fn tail_light(&self) -> Light {
        Light {
            at: self.at() + self.basis().apply(vec3(0.0, 0.7, -2.1)),
            color: vec3(0.9, 0.12, 0.1),
            reach: 7.0,
            beam: Some((-self.basis().forward, 0.1)),
            haze: 0.35,
        }
    }

    /// the lamp of the roof, that comes on with the door
    pub fn roof_light(&self) -> Option<Light> {
        self.door.as_ref()?;
        Some(Light {
            at: self.at() + self.basis().apply(vec3(-0.2, 1.28, -0.1)),
            color: vec3(1.5, 1.05, 0.55),
            reach: 3.2,
            beam: None,
            haze: 0.0,
        })
    }

    /// open the door of the driver, an angle of 0 closes it
    pub fn open_door(&mut self, angle: f32) {
        if angle <= 0.0 {
            self.door = None;
            return;
        }
        let (outside, inside) = (&self.outside, &self.inside);
        let door = self.door.get_or_insert_with(|| {
            // behind the pillar of the windshield, that is not straight
            let planes = [
                (vec3(-1.0, 0.0, 0.0), 0.5),
                (vec3(0.0, 1.0, 0.0), 0.35),
                (vec3(0.0, -1.0, 0.0), -1.33),
                (vec3(0.0, 0.0, 1.0), -0.26),
                (vec3(0.0, 0.0, -1.0), -HINGE.z),
                (vec3(0.0, -1.3, -1.0), -1.3 * 0.86 - 0.74),
            ];
            let (mut leaf, mut hole) = outside.split(&planes);
            let (panel, seats) = inside.split(&planes);
            // the window is down
            leaf.triangles
                .retain(|triangle| triangle.color >> 24 != GLASS >> 24);
            leaf.triangles.extend(panel.triangles);
            hole.triangles.extend(seats.triangles);
            Door { angle, leaf, hole }
        });
        door.angle = angle;
    }

    /// where a point of the door is now, measured from the car
    pub fn on_door(&self, point: Vec3) -> Vec3 {
        let angle = self.door.as_ref().map_or(0.0, |door| door.angle);
        HINGE + Basis::new(angle, 0.0).apply(point - HINGE)
    }

    /// draw the car as seen from outside
    pub fn draw(&self, screen: &mut Screen, view: &View) {
        if let Some(door) = &self.door {
            let (at, basis) = (self.at(), self.basis());
            screen.model(view, &door.hole, at, &basis);
            let turn = basis.turn(&Basis::new(door.angle, 0.0));
            let at = at + basis.apply(HINGE) - turn.apply(HINGE);
            return screen.model(view, &door.leaf, at, &turn);
        }
        screen.model(view, &self.outside, self.at(), &self.basis());
    }

    /// draw what the driver has around, kilometers is what the dashboard says
    pub fn draw_inside(&self, screen: &mut Screen, view: &View, kilometers: &str) {
        let basis = self.basis();
        screen.model(view, &self.inside, self.at(), &basis);

        // the steering wheel leans towards the driver
        let wheel = steering_wheel(self.wheel);
        let at = self.at() + basis.apply(WHEEL_CENTER);
        let turned = basis.turn(&Basis::new(0.0, -0.45));
        screen.model(view, &wheel, at, &turned);
        // the hands turn with it, but not all the way
        let hands = [-1.0, 1.0].map(|side| {
            let angle = -self.wheel * 0.7 + if side > 0.0 { 0.62 } else { 2.52 };
            let (sin, cos) = angle.sin_cos();
            let lean = Basis::new(0.0, -0.45);
            let rim = vec3(cos, sin, 0.0);
            Hand::around(
                WHEEL_CENTER + lean.apply(rim * 0.185),
                lean.apply(vec3(-sin, cos, 0.0) * side),
                lean.apply(rim - vec3(0.0, 0.0, 0.4)),
                side < 0.0,
            )
        });
        let you = Pose {
            neck: vec3(-0.36, 0.95, -0.23),
            hips: vec3(-0.36, 0.52, -0.3),
            hands,
            feet: [vec3(-0.47, 0.29, 0.5), vec3(-0.25, 0.29, 0.52)],
        };
        screen.model(view, &you.model(), self.at(), &basis);

        // the needle and the numbers
        let mut dial = Model::default();
        let angle = 2.6 - self.speed.abs() / MAX_SPEED * 2.0;
        let (center, tip) = (
            vec3(-0.47, 0.935, 0.575),
            vec3(angle.cos(), angle.sin(), 0.0) * 0.05,
        );
        dial.stick(center, center + tip, (0.004, 0.002), 3, GLOW | TAIL_LIGHT);
        let fuel = 0.15 + self.fuel * 2.8;
        let center = vec3(-0.215, 0.935, 0.572);
        let tip = vec3(-fuel.cos(), fuel.sin(), 0.0) * 0.028;
        dial.stick(center, center + tip, (0.003, 0.002), 3, GLOW | TAIL_LIGHT);
        // the charm of the mirror moves with the curves
        let (knot, down) = (
            vec3(0.0, 1.3, 0.35),
            vec3(self.sway.sin(), -self.sway.cos(), 0.0) * 0.13,
        );
        dial.stick(knot, knot + down, (0.002, 0.002), 3, CHROME);
        let paper = Basis {
            right: vec3(self.sway.cos(), self.sway.sin(), 0.0),
            up: -down.normalized(),
            forward: vec3(0.0, 0.0, 1.0),
        };
        dial.add(&self.charm, knot + down, &paper);

        let start = vec3(-0.405, 0.918, 0.575);
        let (right, up) = (vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
        dial.letters(kilometers, start, right, up, 0.0055, GLOW | DIAL);
        dial.letters(
            said(self.display),
            vec3(-0.055, 0.658, 0.523),
            right,
            up,
            0.0036,
            GLOW | DIAL,
        );
        if let Some(dots) = &self.radar {
            let turn = Basis::new(0.3, 0.0);
            let bigger = Basis {
                right: turn.right * 1.7,
                up: turn.up * 1.7,
                forward: turn.forward,
            };
            dial.add(&radar(dots), RADAR_AT, &bigger);
        }
        screen.model(view, &dial, self.at(), &basis);
    }
}

/// a round green screen that looks at -z, the front of the car is up
pub fn radar(dots: &[(f32, f32)]) -> Model {
    let mut m = Model::default();
    let green = 0x00A0F080;
    m.soft_block(
        vec3(0.0, -0.06, 0.02),
        vec3(0.13, 0.125, 0.05),
        0.012,
        PLASTIC,
    );
    m.stick(
        vec3(0.0, -0.1, 0.03),
        vec3(0.0, -0.05, 0.03),
        (0.02, 0.012),
        6,
        PLASTIC,
    );
    m.ball(
        vec3(0.0, 0.002, -0.004),
        vec3(0.052, 0.052, 0.004),
        14,
        GLOW | 0x0008100C,
    );
    for far in [0.024, 0.048] {
        ring(
            &mut m,
            vec3(0.0, 0.002, -0.009),
            far,
            0.0019,
            (0.0, 1.0),
            GLOW | 0x00487850,
        );
    }
    // you
    m.ball(
        vec3(0.0, 0.002, -0.011),
        vec3(0.003, 0.003, 0.002),
        5,
        GLOW | 0x00E8E4D8,
    );
    for &(x, y) in dots {
        let at = vec3(x * 0.05, y * 0.05 + 0.002, -0.011);
        m.ball(at, vec3(0.006, 0.006, 0.002), 5, GLOW | green);
    }
    m
}

/// each dream gives you a different car
pub fn paint(last: Option<Ending>) -> u32 {
    match last {
        None | Some(Ending::Back | Ending::Crash) => BODY,
        Some(Ending::Keeper) => RED,
        Some(Ending::Awake) => 0x00A8A090,
        Some(Ending::Chair) => 0x00302C38,
        Some(Ending::Field) => 0x00907038,
        Some(Ending::Bed) => 0x00305C98,
        Some(Ending::Stolen) => 0x00385040,
        Some(Ending::Snow) => 0x0088A0B8,
        Some(Ending::Garden) => 0x00904870,
        Some(Ending::Seat) => 0x00503C78,
        Some(Ending::Water) => 0x00206068,
    }
}

/// something small to remember the last dream, 0 is where the wire ends
fn charm(last: Option<Ending>) -> Model {
    let mut m = Model::default();
    let o = Vec3::default();
    match last {
        // a normal car, with the smell of a normal wood
        None => {
            for (y, wide) in [(-0.024, 0.036), (-0.042, 0.05), (-0.06, 0.064)] {
                let at = vec3(0.0, y, 0.0);
                m.wedge(at, vec3(wide, 0.026, 0.004), 0.05, 0x0058A060);
            }
            let trunk = vec3(0.0, -0.07, 0.0);
            m.block(trunk, vec3(0.008, 0.012, 0.003), 0x00A07048);
        }
        Some(Ending::Keeper) => {
            m.ball(o, vec3(0.028, 0.017, 0.005), 6, 0x00E8E4D8);
            m.ball(
                vec3(0.0, 0.0, -0.003),
                vec3(0.011, 0.011, 0.005),
                6,
                TAIL_LIGHT,
            );
            m.ball(vec3(0.0, 0.0, -0.006), vec3(0.005, 0.005, 0.004), 5, BLACK);
        }
        // a piece of mirror that has the sun inside
        Some(Ending::Awake) => {
            m.ball(
                vec3(0.0, -0.016, 0.0),
                vec3(0.018, 0.018, 0.004),
                10,
                GLOW | HEADLIGHT,
            );
            ring(
                &mut m,
                vec3(0.0, -0.016, 0.0),
                0.022,
                0.003,
                (0.0, 1.0),
                CHROME,
            );
        }
        // his box of matches, one is left
        Some(Ending::Chair) => {
            m.block(vec3(0.0, -0.034, 0.0), vec3(0.05, 0.032, 0.014), RED);
            m.block(vec3(0.0, -0.025, 0.0), vec3(0.03, 0.014, 0.016), 0x00E8E4D8);
            m.stick(
                vec3(0.018, -0.004, 0.0),
                vec3(0.032, 0.02, 0.0),
                (0.002, 0.002),
                4,
                DIAL,
            );
            m.ball(
                vec3(0.033, 0.022, 0.0),
                vec3(0.004, 0.005, 0.004),
                5,
                TAIL_LIGHT,
            );
        }
        // a doll made of straw
        Some(Ending::Field) => {
            let straw = 0x00B08840;
            m.ball(vec3(0.0, -0.008, 0.0), vec3(0.01, 0.011, 0.008), 6, straw);
            m.stick(
                vec3(0.0, -0.016, 0.0),
                vec3(0.0, -0.045, 0.0),
                (0.005, 0.011),
                6,
                straw,
            );
            m.stick(
                vec3(-0.026, -0.022, 0.0),
                vec3(0.026, -0.022, 0.0),
                (0.004, 0.004),
                5,
                straw,
            );
            for y in [-0.018, -0.034] {
                m.block(vec3(0.0, y, 0.0), vec3(0.018, 0.003, 0.016), RED);
            }
        }
        // the key of a car you already have
        Some(Ending::Back) => {
            ring(
                &mut m,
                vec3(0.0, -0.012, 0.0),
                0.011,
                0.003,
                (0.0, 1.0),
                DIAL,
            );
            m.stick(
                vec3(0.0, -0.022, 0.0),
                vec3(0.0, -0.058, 0.0),
                (0.003, 0.003),
                5,
                DIAL,
            );
            for y in [-0.044, -0.054] {
                m.block(vec3(0.007, y, 0.0), vec3(0.012, 0.005, 0.003), DIAL);
            }
        }
        // a hand with the thumb up
        Some(Ending::Stolen) => {
            let skin = 0x00A88470;
            m.soft_block(vec3(0.0, -0.05, 0.0), vec3(0.03, 0.026, 0.014), 0.005, skin);
            for i in 0..4 {
                let y = -0.047 + i as f32 * 0.0064;
                m.stick(
                    vec3(-0.016, y, -0.007),
                    vec3(0.004, y, -0.008),
                    (0.0032, 0.0032),
                    5,
                    skin,
                );
            }
            m.stick(
                vec3(0.006, -0.028, 0.0),
                vec3(0.002, -0.006, 0.0),
                (0.0048, 0.0036),
                6,
                skin,
            );
            m.stick(
                vec3(0.014, -0.038, 0.0),
                vec3(0.03, -0.042, 0.0),
                (0.009, 0.012),
                7,
                0x00404C60,
            );
        }
        // it doesn't melt
        Some(Ending::Snow) => {
            let snow = 0x00D8DCEC;
            m.ball(vec3(0.0, -0.044, 0.0), vec3(0.018, 0.017, 0.016), 7, snow);
            m.ball(vec3(0.0, -0.018, 0.0), vec3(0.012, 0.012, 0.011), 7, snow);
            m.block(vec3(0.0, -0.033, 0.0), vec3(0.024, 0.005, 0.024), RED);
            m.stick(
                vec3(0.0, -0.018, -0.01),
                vec3(0.002, -0.02, -0.026),
                (0.003, 0.0005),
                5,
                DIAL,
            );
        }
        // somebody has dried it between the pages of a book
        Some(Ending::Garden) => {
            for i in 0..5 {
                let (sin, cos) = (i as f32 / 5.0 * std::f32::consts::TAU).sin_cos();
                let at = vec3(sin * 0.014, cos * 0.014 - 0.02, 0.0);
                m.ball(at, vec3(0.0105, 0.0105, 0.003), 6, 0x00D060A0);
            }
            m.ball(vec3(0.0, -0.02, -0.003), vec3(0.007, 0.007, 0.004), 6, DIAL);
            m.stick(
                vec3(0.0, -0.03, 0.0),
                vec3(0.004, -0.07, 0.0),
                (0.002, 0.0015),
                4,
                0x00305030,
            );
        }
        // a shoe that fits in your hand
        Some(Ending::Seat) => {
            let shoe = 0x00C8B070;
            m.block(vec3(0.0, -0.05, 0.0), vec3(0.046, 0.005, 0.02), 0x00E8E4D8);
            m.ball(vec3(-0.01, -0.04, 0.0), vec3(0.015, 0.011, 0.01), 7, shoe);
            m.soft_block(
                vec3(0.011, -0.045, 0.0),
                vec3(0.022, 0.026, 0.02),
                0.005,
                shoe,
            );
            m.block(vec3(0.011, -0.02, 0.0), vec3(0.014, 0.003, 0.014), BLACK);
            m.block(vec3(-0.002, -0.034, 0.0), vec3(0.007, 0.004, 0.021), RED);
        }
        // a fish of silver, it always looks at the water
        Some(Ending::Water) => {
            let silver = 0x0098B8C0;
            m.ball(vec3(0.0, -0.03, 0.0), vec3(0.011, 0.024, 0.006), 9, silver);
            for side in [-1.0, 1.0] {
                m.stick(
                    vec3(0.0, -0.01, 0.0),
                    vec3(side * 0.013, 0.004, 0.0),
                    (0.003, 0.006),
                    5,
                    silver,
                );
            }
            m.ball(
                vec3(0.0, -0.042, -0.005),
                vec3(0.0035, 0.0035, 0.003),
                5,
                BLACK,
            );
        }
        // the moon of a cradle
        Some(Ending::Bed) => {
            let moon: Vec<(Vec3, f32)> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let (sin, cos) = ((t - 0.5) * 3.8).sin_cos();
                    let thick = 0.009 * (t * std::f32::consts::PI).sin() + 0.0008;
                    (vec3(-cos * 0.02, sin * 0.02 - 0.02, 0.0), thick)
                })
                .collect();
            m.pipe(&moon, 7, HEADLIGHT);
        }
        // a small red car, broken
        Some(Ending::Crash) => {
            m.block(vec3(0.0, -0.022, 0.0), vec3(0.05, 0.012, 0.016), RED);
            m.wedge(vec3(0.004, -0.01, 0.0), vec3(0.028, 0.011, 0.014), 0.7, RED);
            for x in [-0.015, 0.016] {
                m.ball(vec3(x, -0.023, -0.008), vec3(0.006, 0.006, 0.003), 7, BLACK);
            }
        }
    }
    m
}

/// a ring around the z axis, or a part of it, from and to go from 0 to 1
fn ring(model: &mut Model, at: Vec3, radius: f32, thick: f32, (from, to): (f32, f32), color: u32) {
    let path: Vec<(Vec3, f32)> = (0..=20)
        .map(|i| {
            let angle = (from + (to - from) * i as f32 / 20.0) * TAU;
            let out = vec3(angle.cos(), angle.sin(), 0.0);
            (at + out * radius, thick)
        })
        .collect();
    model.pipe(&path, 6, color);
}

/// slices of the car from the back to the front: z, height of the middle, and half of its size
fn slices<const N: usize>(list: [(f32, f32, f32, f32); N]) -> [Slice; N] {
    list.map(|(z, y, wide, high)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, high),
    })
}

pub fn outside(color: u32) -> Model {
    let mut model = Model::default();
    let paint = PAINT | color;

    let hull = slices([
        (-1.98, 0.56, 0.66, 0.14),
        (-1.9, 0.58, 0.77, 0.23),
        (-1.55, 0.6, 0.82, 0.28),
        (-0.8, 0.6, 0.83, 0.3),
        (0.4, 0.59, 0.83, 0.3),
        (1.1, 0.57, 0.82, 0.28),
        (1.7, 0.55, 0.8, 0.24),
        (1.92, 0.53, 0.75, 0.19),
        (1.98, 0.52, 0.66, 0.12),
    ]);
    model.body(&hull, UP, 0.8, 20, paint);

    // all the windows are one piece of glass, the roof and the pillars go over it
    let windows = slices([
        (-1.35, 0.86, 0.66, 0.02),
        (-0.95, 1.03, 0.66, 0.17),
        (-0.62, 1.12, 0.64, 0.25),
        (0.0, 1.13, 0.64, 0.26),
        (0.28, 1.09, 0.65, 0.22),
        (0.9, 0.86, 0.68, 0.02),
    ]);
    model.body(&windows, UP, 0.72, 16, GLASS | WINDOW);
    let roof = slices([
        (-0.82, 1.33, 0.5, 0.02),
        (-0.6, 1.375, 0.56, 0.03),
        (0.0, 1.39, 0.57, 0.03),
        (0.25, 1.34, 0.52, 0.02),
    ]);
    model.body(&roof, UP, 0.6, 12, paint);
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, z);
        let front = [(p(0.7, 0.86, 0.9), 0.03), (p(0.56, 1.36, 0.24), 0.028)];
        let back = [(p(0.68, 0.86, -1.32), 0.05), (p(0.55, 1.36, -0.78), 0.035)];
        let middle = [(p(0.69, 0.86, -0.3), 0.03), (p(0.58, 1.38, -0.3), 0.025)];
        for pillar in [front, back, middle] {
            model.pipe(&pillar, 6, paint);
        }
        // lines of the doors, handles, side mirror
        for z in [0.72, -0.3, -1.12] {
            model.block(p(0.826, 0.42, z), vec3(0.012, 0.42, 0.014), TIRES);
        }
        for z in [-0.14, -0.96] {
            model.ball(p(0.835, 0.74, z), vec3(0.02, 0.018, 0.07), 5, CHROME);
        }
        model.block(p(0.832, 0.52, -0.1), vec3(0.015, 0.03, 2.5), CHROME);
        model.stick(
            p(0.72, 0.9, 0.55),
            p(0.86, 0.95, 0.52),
            (0.015, 0.015),
            4,
            paint,
        );
        model.ball(p(0.9, 0.97, 0.52), vec3(0.09, 0.055, 0.045), 6, paint);

        for z in [-1.22, 1.2] {
            wheel(&mut model, p(0.755, 0.31, z), side);
            // the hole of the wheel, and the edge of the body around it
            let hole = [
                (p(0.5, 0.37, z), 0.35),
                (p(0.834, 0.37, z), 0.35),
                (p(0.834, 0.37, z), 0.0),
            ];
            model.pipe(&hole, 20, 0x000A080E);
            let edge: Vec<(Vec3, f32)> = (0..=12)
                .map(|i| {
                    let (sin, cos) = (-0.12 + i as f32 / 12.0 * 3.38).sin_cos();
                    (p(0.822, 0.37 + sin * 0.365, z + cos * 0.365), 0.026)
                })
                .collect();
            model.pipe(&edge, 6, paint);
        }

        // two round lamps in front and a long one behind
        for x in [0.42, 0.62] {
            model.ball(p(x, 0.58, 1.95), vec3(0.09, 0.09, 0.05), 7, CHROME);
            model.ball(
                p(x, 0.58, 1.975),
                vec3(0.07, 0.07, 0.045),
                7,
                GLOW | HEADLIGHT,
            );
        }
        model.soft_block(
            p(0.55, 0.54, -1.97),
            vec3(0.3, 0.11, 0.05),
            0.02,
            GLOW | TAIL_LIGHT,
        );
        model.soft_block(
            p(0.36, 0.54, -1.965),
            vec3(0.09, 0.1, 0.05),
            0.02,
            0x007A4A1E,
        );
        model.stick(
            p(0.45, 0.24, -1.6),
            p(0.45, 0.24, -2.02),
            (0.03, 0.03),
            7,
            TIRES,
        );
    }

    // grille, bumpers and plate
    for i in 0..5 {
        let y = 0.48 + i as f32 * 0.035;
        model.block(vec3(0.0, y, 1.965), vec3(0.62, 0.012, 0.03), CHROME);
    }
    for (z, out) in [(1.96, 0.1), (-1.96, -0.1)] {
        // rubber with a line of metal, and the ends go around the corners
        for (y, thick, color) in [(0.35, 0.062, PLASTIC), (0.4, 0.024, CHROME)] {
            let path = [
                (vec3(-0.83, y, z - out * 3.6), thick * 0.8),
                (vec3(-0.8, y, z - out), thick),
                (vec3(-0.66, y, z + out * 0.5), thick),
                (vec3(0.0, y, z + out), thick),
                (vec3(0.66, y, z + out * 0.5), thick),
                (vec3(0.8, y, z - out), thick),
                (vec3(0.83, y, z - out * 3.6), thick * 0.8),
            ];
            model.pipe(&path, 7, color);
        }
    }
    model.block(vec3(0.0, 0.5, -1.99), vec3(0.42, 0.12, 0.02), 0x00E8E4D8);
    let (right, up) = (vec3(1.0, 0.0, 0.0), UP);
    model.letters(
        "412 AM",
        vec3(-0.17, 0.525, -2.005),
        right,
        up,
        0.0098,
        TIRES,
    );
    model.stick(
        vec3(0.6, 0.85, 1.0),
        vec3(0.62, 1.7, 0.75),
        (0.007, 0.003),
        3,
        CHROME,
    );
    // wipers
    for x in [-0.45, 0.1] {
        model.stick(
            vec3(x, 0.89, 0.86),
            vec3(x + 0.42, 0.99, 0.7),
            (0.008, 0.006),
            3,
            TIRES,
        );
    }
    model
}

fn wheel(model: &mut Model, at: Vec3, side: f32) {
    let x = |out: f32| vec3(at.x + side * out, at.y, at.z);
    let tire = [
        (x(-0.1), 0.2),
        (x(-0.09), 0.29),
        (x(-0.04), 0.31),
        (x(0.05), 0.31),
        (x(0.09), 0.29),
        (x(0.1), 0.2),
    ];
    model.pipe(&tire, 16, TIRES);
    let disc = [
        (x(0.095), 0.2),
        (x(0.1), 0.17),
        (x(0.075), 0.15),
        (x(0.09), 0.0),
    ];
    model.pipe(&disc, 12, RIM);
    model.ball(x(0.09), vec3(0.014, 0.045, 0.045), 7, CHROME);
    for i in 0..5 {
        let (sin, cos) = (i as f32 / 5.0 * TAU).sin_cos();
        let hole = x(0.095) + vec3(0.0, sin, cos) * 0.11;
        model.ball(hole, vec3(0.012, 0.028, 0.028), 4, TIRES);
    }
}

/// everything around the driver, except what moves
fn inside(color: u32) -> Model {
    let mut model = Model::default();
    let paint = PAINT | color;
    // the hood shows where the car points when looking around
    let hood = slices([
        (0.78, 0.62, 0.8, 0.25),
        (1.1, 0.61, 0.8, 0.25),
        (1.6, 0.57, 0.78, 0.23),
        (1.9, 0.53, 0.72, 0.18),
    ]);
    model.body(&hood, UP, 0.8, 24, paint);
    let bulge = slices([
        (0.8, 0.86, 0.3, 0.03),
        (1.3, 0.84, 0.26, 0.035),
        (1.85, 0.72, 0.2, 0.02),
    ]);
    model.body(&bulge, UP, 0.3, 10, paint);
    // a little figure at the end, to know where the middle is
    model.turned(
        vec3(0.0, 0.73, 1.86),
        &[(0.03, 0.0), (0.008, 0.02), (0.012, 0.07), (0.0, 0.1)],
        6,
        CHROME,
    );
    for x in [-0.45, 0.1] {
        model.stick(
            vec3(x, 0.89, 0.85),
            vec3(x + 0.42, 0.9, 0.8),
            (0.008, 0.006),
            3,
            TIRES,
        );
    }

    // floor, tunnel, pedals and the wall under the dashboard
    model.block(vec3(0.0, 0.24, -0.4), vec3(1.62, 0.05, 2.6), CARPET);
    model.block(vec3(0.0, 0.24, 0.86), vec3(1.62, 0.6, 0.05), CARPET);
    model.soft_block(vec3(0.0, 0.28, -0.1), vec3(0.24, 0.16, 1.7), 0.05, PLASTIC);
    for x in [-0.5, -0.36, -0.22] {
        model.soft_block(vec3(x, 0.38, 0.72), vec3(0.08, 0.1, 0.03), 0.01, TIRES);
    }
    // gear stick
    model.turned(
        vec3(0.0, 0.44, 0.14),
        &[(0.07, 0.0), (0.05, 0.04), (0.015, 0.07)],
        8,
        TIRES,
    );
    model.stick(
        vec3(0.0, 0.5, 0.14),
        vec3(0.0, 0.66, 0.1),
        (0.01, 0.01),
        5,
        CHROME,
    );
    model.ball(vec3(0.0, 0.68, 0.1), vec3(0.03, 0.035, 0.03), 6, TIRES);

    // dashboard, with a round edge towards the seats
    let dash: Vec<Slice> = [
        (0.88, 0.8, 0.04),
        (0.7, 0.8, 0.09),
        (0.58, 0.79, 0.11),
        (0.54, 0.77, 0.08),
    ]
    .iter()
    .map(|&(z, y, high)| Slice {
        at: vec3(0.0, y, z),
        half: (0.8, high),
    })
    .collect();
    model.body(&dash, UP, 0.7, 16, PLASTIC);
    model.soft_block(vec3(0.0, 0.5, 0.68), vec3(1.6, 0.24, 0.26), 0.05, PLASTIC);
    // the box of the dials, its hood, and lines around the numbers
    model.soft_block(vec3(-0.34, 0.88, 0.64), vec3(0.44, 0.11, 0.12), 0.02, BLACK);
    model.soft_block(
        vec3(-0.34, 0.985, 0.61),
        vec3(0.48, 0.025, 0.17),
        0.01,
        PLASTIC,
    );
    ring(
        &mut model,
        vec3(-0.47, 0.935, 0.578),
        0.042,
        0.002,
        (-0.08, 0.58),
        GLOW | 0x007A4A1E,
    );
    ring(
        &mut model,
        vec3(-0.215, 0.935, 0.578),
        0.03,
        0.002,
        (0.0, 0.5),
        GLOW | 0x007A4A1E,
    );
    // radio, air and glove box
    model.soft_block(vec3(0.02, 0.6, 0.545), vec3(0.26, 0.1, 0.03), 0.008, BLACK);
    model.block(
        vec3(0.02, 0.655, 0.527),
        vec3(0.17, 0.025, 0.004),
        GLOW | 0x003A2414,
    );
    for x in [-0.08, 0.12] {
        let knob = [(vec3(x, 0.625, 0.53), 0.016), (vec3(x, 0.625, 0.51), 0.014)];
        model.pipe(&knob, 8, CHROME);
    }
    for i in 0..5 {
        let y = 0.735 + i as f32 * 0.013;
        model.block(vec3(0.02, y, 0.533), vec3(0.2, 0.005, 0.01), BLACK);
        model.block(vec3(0.68, y, 0.533), vec3(0.14, 0.005, 0.01), BLACK);
    }
    model.soft_block(
        vec3(0.42, 0.55, 0.55),
        vec3(0.42, 0.16, 0.03),
        0.01,
        0x004A4654,
    );
    model.ball(vec3(0.42, 0.69, 0.53), vec3(0.025, 0.01, 0.01), 5, CHROME);
    // the coffee
    let cup = [(0.028, 0.0), (0.036, 0.09), (0.038, 0.095), (0.0, 0.1)];
    model.turned(vec3(0.0, 0.44, -0.12), &cup, 10, 0x00E8E4D8);
    // steering column
    model.stick(
        vec3(-0.36, 0.72, 0.42),
        vec3(-0.36, 0.68, 0.62),
        (0.035, 0.05),
        8,
        PLASTIC,
    );
    model.stick(
        vec3(-0.4, 0.74, 0.47),
        vec3(-0.56, 0.78, 0.45),
        (0.008, 0.01),
        5,
        TIRES,
    );

    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, z);
        // windshield, side of the roof, back window, and the one in the middle
        let frame = [
            (p(0.8, 0.86, 0.84), 0.035),
            (p(0.7, 1.2, 0.42), 0.032),
            (p(0.62, 1.4, 0.12), 0.035),
            (p(0.62, 1.41, -0.5), 0.035),
            (p(0.61, 1.38, -0.95), 0.04),
            (p(0.74, 0.88, -1.45), 0.06),
        ];
        model.pipe(&frame, 7, PLASTIC);
        model.pipe(
            &[(p(0.63, 1.41, -0.42), 0.035), (p(0.79, 0.86, -0.42), 0.045)],
            6,
            PLASTIC,
        );
        // door: panel, arm rest, handle, window crank
        model.soft_block(p(0.8, 0.26, -0.3), vec3(0.09, 0.62, 2.3), 0.03, PLASTIC);
        model.soft_block(
            p(0.73, 0.58, -0.05),
            vec3(0.09, 0.05, 0.5),
            0.02,
            0x004A4654,
        );
        model.ball(p(0.745, 0.74, 0.2), vec3(0.012, 0.012, 0.05), 5, CHROME);
        model.stick(
            p(0.745, 0.52, 0.25),
            p(0.735, 0.56, 0.17),
            (0.008, 0.008),
            4,
            CHROME,
        );
        // sun visors
        model.soft_block(
            p(0.33, 1.38, 0.05),
            vec3(0.42, 0.015, 0.14),
            0.006,
            0x004A4654,
        );
    }
    let top = [
        (vec3(-0.62, 1.4, 0.12), 0.035),
        (vec3(0.62, 1.4, 0.12), 0.035),
    ];
    model.pipe(&top, 7, PLASTIC);
    model.soft_block(
        vec3(0.0, 1.41, -0.42),
        vec3(1.26, 0.03, 1.12),
        0.01,
        0x004A4654,
    );

    // seats: cushion, back and head rest
    for x in [-0.36, 0.36] {
        model.soft_block(vec3(x, 0.3, -0.24), vec3(0.5, 0.2, 0.54), 0.06, SEATS);
        let back = [
            (0.46, -0.47, 0.24, 0.07),
            (0.7, -0.52, 0.25, 0.075),
            (0.95, -0.57, 0.22, 0.06),
            (1.02, -0.58, 0.17, 0.04),
        ]
        .map(|(y, z, wide, deep)| Slice {
            at: vec3(x, y, z),
            half: (wide, deep),
        });
        model.body(&back, vec3(0.0, 0.0, 1.0), 0.6, 14, SEATS);
        model.soft_block(vec3(x, 1.05, -0.6), vec3(0.24, 0.13, 0.08), 0.03, SEATS);
    }
    model.soft_block(vec3(0.0, 0.3, -1.05), vec3(1.42, 0.2, 0.5), 0.06, SEATS);
    model.soft_block(vec3(0.0, 0.45, -1.34), vec3(1.42, 0.42, 0.16), 0.05, SEATS);
    let trunk = slices([
        (-1.95, 0.58, 0.76, 0.22),
        (-1.6, 0.6, 0.8, 0.26),
        (-1.42, 0.6, 0.8, 0.27),
    ]);
    model.body(&trunk, UP, 0.8, 16, paint);

    // rear mirror
    model.stick(
        vec3(0.0, 1.41, 0.14),
        vec3(0.0, 1.34, 0.36),
        (0.01, 0.01),
        4,
        PLASTIC,
    );
    let (low, high) = (1.26, 1.345);
    model.quad(
        [
            vec3(-0.14, low, 0.355),
            vec3(0.14, low, 0.355),
            vec3(0.14, high, 0.355),
            vec3(-0.14, high, 0.355),
        ],
        MIRROR,
    );
    model.soft_block(
        vec3(0.0, low - 0.012, 0.375),
        vec3(0.31, high - low + 0.024, 0.03),
        0.01,
        PLASTIC,
    );
    model
}

/// steering wheel around its own center
fn steering_wheel(turned: f32) -> Model {
    let mut model = Model::default();
    let (sin, cos) = (-turned * 1.9).sin_cos();
    let spin = |x: f32, y: f32| vec3(x * cos - y * sin, x * sin + y * cos, 0.0);
    ring(&mut model, Vec3::default(), 0.185, 0.013, (0.0, 1.0), RIM);
    for angle in [0.05, 0.45, 0.75] {
        let angle: f32 = angle * TAU;
        let out = spin(angle.cos() * 0.18, angle.sin() * 0.18);
        model.pipe(&[(vec3(0.0, 0.0, 0.02), 0.022), (out, 0.012)], 6, RIM);
    }
    model.ball(vec3(0.0, 0.0, 0.015), vec3(0.06, 0.05, 0.03), 8, PLASTIC);

    model
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn drive(car: &mut Car, keys: &[KeyCode], frames: i32) {
        let input = Input {
            keys: keys.iter().copied().collect(),
            ..Input::default()
        };
        for _ in 0..frames {
            car.update(&input, DT);
        }
    }

    #[test]
    fn the_car_brakes_faster_than_it_starts_and_then_reverses() {
        let mut car = Car::new(None);
        drive(&mut car, &[KeyCode::KeyW], 120);
        let speed = car.speed;
        drive(&mut car, &[KeyCode::KeyS], 40);
        assert!(speed > 2.0 && car.speed <= 0.0);
        drive(&mut car, &[KeyCode::KeyS], 200);
        assert_eq!(car.speed, -REVERSE_SPEED);
        // without keys it ends up completely stopped
        drive(&mut car, &[], 400);
        assert_eq!(car.speed, 0.0);
    }
}
