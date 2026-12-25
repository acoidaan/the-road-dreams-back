use crate::body::{Hand, Pose};
use crate::camera::{Camera, View};
use crate::car::{self, Car};
use crate::ground::ground_height;
use crate::input::Input;
use crate::random::smooth;
use crate::vec3::{Basis, Vec3, vec3};
use std::f32::consts::PI;
use winit::keyboard::KeyCode;

/// speeds on foot, in meters per second
const WALK_SPEED: f32 = 1.8;
const RUN_SPEED: f32 = 4.5;
/// how fast the legs reach the speed they want, higher is snappier
const LEGS_RESPONSE: f32 = 10.0;
/// upwards speed at the start of a jump, in meters per second
const JUMP_SPEED: f32 = 3.5;
/// speed gained per second while falling, in meters per second
const GRAVITY: f32 = 9.8;
/// how much you go down when you land, in meters, and for how long, in seconds
const LANDING: f32 = 0.11;
const LANDING_TIME: f32 = 0.34;
/// height of the eyes above the feet, in meters
pub const EYE_HEIGHT: f32 = 1.7;
/// the same when lying down
const LYING_HEIGHT: f32 = 0.6;
/// how long it takes to stand up after waking up, in seconds
pub const WAKE_TIME: f32 = 6.0;
/// how much the head goes up and down with each step, in meters
const BOB_SIZE: f32 = 0.011;
/// meters walked in each step, walking and running
const STEP_LENGTH: (f32, f32) = (0.95, 1.55);
/// how close you have to be to the side of the car to get in, in meters
const REACH: f32 = 1.0;
/// where you stand when getting out, from the middle of the car, in meters
const DOOR: f32 = 1.5;
/// how fast you walk away from something without wanting to, in meters per second
const RETREAT_SPEED: f32 = 1.5;
/// how fast the head turns to look at it
const RETREAT_LOOK: f32 = 3.0;
/// how much space the body takes, in meters
pub const RADIUS: f32 = 0.32;

/// the person you are, on foot or inside the car
pub struct Player {
    pub position: f32,
    pub offset: f32,
    /// height of the feet above the ground, in meters
    height: f32,
    /// current speed along each direction of the world, in meters per second
    position_speed: f32,
    offset_speed: f32,
    height_speed: f32,
    /// how high the floor is over the ground, it follows the real one
    lift: f32,
    /// how much the knees bend after a jump, from 0 to 1
    landing: f32,
    /// steps walked, it moves the head with them
    walked: f32,
    /// seconds since waking up
    awake: f32,
    driving: bool,
    /// what the legs are walking away from, and for how many seconds more
    retreat: Option<(Vec3, f32)>,
}

impl Player {
    /// start lying down somewhere
    pub fn new(offset: f32, position: f32) -> Player {
        Player {
            position,
            offset,
            height: 0.0,
            position_speed: 0.0,
            offset_speed: 0.0,
            height_speed: 0.0,
            lift: 0.0,
            landing: 0.0,
            walked: 0.0,
            awake: 0.0,
            driving: false,
            retreat: None,
        }
    }

    pub fn is_driving(&self) -> bool {
        self.driving
    }

    /// how open the eyes are, from 0 to 1, it takes a couple of blinks
    pub fn eyes_open(&self) -> f32 {
        let t = self.awake / WAKE_TIME * 2.0;
        (t - 0.5 * (t * 7.0).sin().max(0.0)).clamp(0.0, 1.0)
    }

    /// number of steps walked so far
    pub fn steps(&self) -> i32 {
        self.walked as i32
    }

    pub fn is_near(&self, car: &Car) -> bool {
        self.distance_to(car) < REACH
    }

    /// move the player one frame, dt is the duration of the frame in seconds
    pub fn update(&mut self, input: &Input, car: &mut Car, camera: &mut Camera, dt: f32) {
        self.awake += dt;
        if self.awake < WAKE_TIME * 0.6 {
            return;
        }

        if let Some((from, left)) = self.retreat {
            self.walk_away(from, camera, dt);
            self.stay_out_of(car);
            self.retreat = (left > dt).then_some((from, left - dt));
            return;
        }

        if input.was_pressed(KeyCode::KeyE) {
            if self.driving {
                self.get_out(car, camera);
            } else {
                self.get_in(car, camera);
            }
        }

        if self.driving {
            car.update(input, dt);
        } else {
            self.walk(input, camera.look, dt);
            self.stay_out_of(car);
        }
    }

    /// what the player sees
    pub fn view(&self, car: &Car, camera: &Camera) -> View {
        if self.driving {
            return car.view(camera);
        }

        // standing still the head stays still
        let effort = (self.position_speed.hypot(self.offset_speed) / WALK_SPEED).min(1.0);
        let bob = (self.walked * std::f32::consts::TAU).sin() * BOB_SIZE * effort;

        // getting up is slow at first
        let up = smooth((self.awake / WAKE_TIME - 0.45) / 0.55);
        let eye = LYING_HEIGHT + (EYE_HEIGHT - LYING_HEIGHT) * up;
        let ground = ground_height(self.offset, self.position);
        View {
            eye: vec3(
                self.offset,
                ground + self.lift + self.height + eye + bob - self.dip(),
                self.position,
            ),
            basis: Basis::new(camera.look, camera.pitch + (1.0 - up) * 0.5),
            bend: 0.0,
        }
    }

    /// be somewhere else, standing still
    pub fn put(&mut self, offset: f32, position: f32) {
        (self.offset, self.position) = (offset, position);
        (self.offset_speed, self.position_speed) = (0.0, 0.0);
        (self.height, self.height_speed, self.landing) = (0.0, 0.0, 0.0);
    }

    /// next to the left door of the car
    pub fn stand_by(&mut self, car: &Car) {
        let (sin, cos) = car.heading.sin_cos();
        self.put(car.offset - cos * DOOR, car.position + sin * DOOR);
    }

    /// inside the car, without opening any door
    pub fn sit_in_car(&mut self) {
        self.driving = true;
        self.awake = self.awake.max(WAKE_TIME);
        self.retreat = None;
    }

    /// the knees take the hit, and then they stretch
    fn dip(&self) -> f32 {
        (self.landing * PI).sin() * LANDING
    }

    /// say how high the floor is here, over the ground
    pub fn step_on(&mut self, lift: f32, dt: f32) {
        self.lift += (lift - self.lift) * (LEGS_RESPONSE * 1.5 * dt).min(1.0);
    }

    /// walk behind something heavy until it is this close
    pub fn follow(&mut self, point: Vec3, close: f32, dt: f32) {
        let (dx, dz) = (point.x - self.offset, point.z - self.position);
        let far = dx.hypot(dz);
        let step = (far - close).clamp(0.0, RUN_SPEED * dt);
        if step > 0.0 {
            self.offset += dx / far * step;
            self.position += dz / far * step;
            self.walked += step / STEP_LENGTH.0;
        }
    }

    /// go back to where you were, as if there was a wall
    pub fn stop_at(&mut self, offset: f32, position: f32) {
        (self.offset, self.position) = (offset, position);
    }

    /// someone else after this many steps, an effort of 0 is standing still
    pub fn walking(steps: f32, effort: f32) -> Pose {
        let mut other = Player::new(0.0, 0.0);
        (other.walked, other.position_speed) = (steps, WALK_SPEED * effort);
        other.pose(0.0)
    }

    /// standing or walking, with both hands free, measured from the ground
    pub fn pose(&self, look: f32) -> Pose {
        let speed = self.position_speed.hypot(self.offset_speed);
        let effort = (speed / WALK_SPEED).min(1.0);
        let hurry = smooth((speed - WALK_SPEED) / (RUN_SPEED - WALK_SPEED));
        // where the legs go, seen from the body
        let way = vec3(self.offset_speed, 0.0, self.position_speed).normalized();
        let way = Basis::new(look, 0.0).undo(way);
        // each leg is on the ground during one step and in the air during the next one
        let (sin, cos) = (self.walked * PI).sin_cos();
        // in the air one leg goes in front and the other one hangs behind
        let air = smooth(self.height / 0.3);
        let falling = smooth(0.5 - self.height_speed / JUMP_SPEED * 0.5);
        let dip = self.dip();
        let foot = |side: f32| {
            let reach = way * (side * sin * effort * (0.24 + 0.12 * hurry));
            let lift = (side * cos).max(0.0) * effort * (0.07 + 0.12 * hurry);
            let jump = if side > 0.0 {
                vec3(0.0, 0.17, 0.15).lerp(vec3(0.0, 0.05, 0.13), falling)
            } else {
                vec3(0.0, 0.03, -0.12).lerp(vec3(0.0, 0.06, 0.02), falling)
            };
            // the body goes down when it lands, but not the shoes
            let ground = vec3(side * 0.095, lift + dip, -0.03) + reach * (1.0 - air);
            ground + jump * air
        };
        let hand = |side: f32| {
            // the arms go against the legs, and bend to run
            let swing = -side * sin * effort * (0.13 + 0.1 * hurry) * way.z;
            let open = air * 0.1 + dip * 0.6;
            let low = vec3(side * (0.235 + open), 0.83 + open, -0.04 + swing);
            let bent = vec3(side * 0.2, 1.12, 0.2 + swing);
            let thumb = vec3(0.0, 0.25 * hurry, 1.0);
            let back = vec3(side, 0.0, 0.15);
            let mut hand = Hand::around(low.lerp(bent, hurry), thumb, back, side < 0.0);
            hand.closed = 0.2 + 0.6 * hurry;
            hand
        };
        Pose {
            neck: vec3(0.0, 1.45, -0.13 + 0.05 * hurry),
            hips: vec3(0.0, 1.0, -0.12),
            hands: [hand(-1.0), hand(1.0)],
            feet: [foot(-1.0), foot(1.0)],
        }
    }

    /// true when you are completely up
    pub fn is_standing(&self) -> bool {
        self.awake >= WAKE_TIME
    }

    fn walk(&mut self, input: &Input, heading: f32, dt: f32) {
        // 1, 0 or -1 depending on which of the two keys is down
        let axis = |plus, minus| {
            input.is_key_down(plus) as i32 as f32 - input.is_key_down(minus) as i32 as f32
        };
        let ahead = axis(KeyCode::KeyW, KeyCode::KeyS);
        let right = axis(KeyCode::KeyD, KeyCode::KeyA);
        let speed = if input.is_key_down(KeyCode::ShiftLeft) {
            RUN_SPEED
        } else {
            WALK_SPEED
        };
        // walking diagonally is not faster
        let speed = speed / ahead.hypot(right).max(1.0);

        let (sin, cos) = heading.sin_cos();
        let wanted = (
            (ahead * cos - right * sin) * speed,
            (ahead * sin + right * cos) * speed,
        );
        self.step(wanted, input.is_key_down(KeyCode::Space), dt);
    }

    /// stop controlling the legs for a while, they go away from a point
    pub fn retreat_from(&mut self, from: Vec3, seconds: f32) {
        self.retreat = Some((from, seconds));
    }

    pub fn is_retreating(&self) -> bool {
        self.retreat.is_some()
    }

    /// walk backwards, without losing sight of it
    fn walk_away(&mut self, from: Vec3, camera: &mut Camera, dt: f32) {
        let (dx, dz) = (from.x - self.offset, from.z - self.position);
        let far = dx.hypot(dz).max(0.01);
        let turn = dx.atan2(dz) - camera.look;
        // the short way around
        let turn = turn.sin().atan2(turn.cos());
        camera.look += turn * (RETREAT_LOOK * dt).min(1.0);
        camera.pitch -= camera.pitch * (RETREAT_LOOK * dt).min(1.0);
        let wanted = (-dz / far * RETREAT_SPEED, -dx / far * RETREAT_SPEED);
        self.step(wanted, false, dt);
    }

    /// move the body, wanted is the speed along the trip and to the side
    fn step(&mut self, wanted: (f32, f32), jump: bool, dt: f32) {
        // the legs reach that speed little by little
        let blend = (LEGS_RESPONSE * dt).min(1.0);
        self.position_speed += (wanted.0 - self.position_speed) * blend;
        self.offset_speed += (wanted.1 - self.offset_speed) * blend;
        self.position += self.position_speed * dt;
        self.offset += self.offset_speed * dt;

        let on_ground = self.height <= 0.0;
        if on_ground {
            let speed = self.position_speed.hypot(self.offset_speed);
            let hurry = smooth((speed - WALK_SPEED) / (RUN_SPEED - WALK_SPEED));
            let length = STEP_LENGTH.0 + (STEP_LENGTH.1 - STEP_LENGTH.0) * hurry;
            self.walked += speed * dt / length;
            if jump {
                self.height_speed = JUMP_SPEED;
            }
        }
        self.height_speed -= GRAVITY * dt;
        self.height += self.height_speed * dt;
        self.landing = (self.landing - dt / LANDING_TIME).max(0.0);
        if self.height <= 0.0 {
            if !on_ground {
                self.landing = 1.0;
                // both feet at the same time, and it sounds like a step
                self.walked = self.walked.floor() + 1.0;
            }
            self.height = 0.0;
            self.height_speed = 0.0;
        }
    }

    fn get_in(&mut self, car: &Car, camera: &mut Camera) {
        if self.is_near(car) {
            self.driving = true;
            // face the windshield
            camera.look = 0.0;
        }
    }

    pub fn leave_car(&mut self, car: &mut Car, camera: &mut Camera) {
        car.speed = 0.0;
        self.get_out(car, camera);
    }

    fn get_out(&mut self, car: &mut Car, camera: &mut Camera) {
        // nobody jumps out of a moving car
        if !car.park() {
            return;
        }
        self.driving = false;
        // keep looking at the same place, now without the car
        camera.look += car.heading;

        self.stand_by(car);
    }

    /// where you are, seen from the middle of the car: to the right and ahead
    fn seen_from(&self, car: &Car) -> (f32, f32) {
        let (sin, cos) = car.heading.sin_cos();
        let (dx, dz) = (self.offset - car.offset, self.position - car.position);
        (dx * cos - dz * sin, dx * sin + dz * cos)
    }

    /// meters from its sides, not from its middle
    fn distance_to(&self, car: &Car) -> f32 {
        let (right, ahead) = self.seen_from(car);
        let side = (right.abs() - car::WIDTH / 2.0).max(0.0);
        side.hypot((ahead.abs() - car::LENGTH / 2.0).max(0.0))
    }

    /// push the player back to the closest side of the car when walking into it
    fn stay_out_of(&mut self, car: &Car) {
        let (sin, cos) = car.heading.sin_cos();
        let (mut right, mut ahead) = self.seen_from(car);
        let side = car::WIDTH / 2.0 + RADIUS - right.abs();
        let end = car::LENGTH / 2.0 + RADIUS - ahead.abs();
        if side <= 0.0 || end <= 0.0 {
            return;
        }
        if side < end {
            right += side * right.signum();
        } else {
            ahead += end * ahead.signum();
        }
        self.offset = car.offset + right * cos + ahead * sin;
        self.position = car.position + ahead * cos - right * sin;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// someone who got up a while ago, a few meters behind the car
    fn standing() -> Player {
        Player {
            awake: WAKE_TIME,
            ..Player::new(Car::new(None).offset, -6.0)
        }
    }

    fn hold(keys: &[KeyCode]) -> Input {
        Input {
            keys: keys.iter().copied().collect(),
            ..Input::default()
        }
    }

    fn press_e() -> Input {
        Input {
            pressed: [KeyCode::KeyE].into(),
            ..Input::default()
        }
    }

    #[test]
    fn walking_diagonally_is_not_faster() {
        let distance = |keys: &[KeyCode]| {
            let mut player = standing();
            for _ in 0..60 {
                player.walk(&hold(keys), 0.7, DT);
            }
            (player.position + 6.0).hypot(player.offset - Car::new(None).offset)
        };
        let straight = distance(&[KeyCode::KeyW]);
        let diagonal = distance(&[KeyCode::KeyW, KeyCode::KeyD]);
        assert!((straight - diagonal).abs() < 0.01);
        assert!(distance(&[KeyCode::KeyW, KeyCode::ShiftLeft]) > straight * 2.0);
    }

    #[test]
    fn a_jump_goes_up_and_comes_back() {
        let mut player = standing();
        player.walk(&hold(&[KeyCode::Space]), 0.0, DT);
        let mut highest: f32 = 0.0;
        for _ in 0..60 {
            player.walk(&Input::default(), 0.0, DT);
            highest = highest.max(player.height);
        }
        assert!(highest > 0.4 && highest < 0.8, "{highest}");
        assert_eq!(player.height, 0.0);
    }

    #[test]
    fn getting_in_and_out_of_the_car() {
        let (mut player, mut car, mut camera) = (standing(), Car::new(None), Camera::new());
        // too far away
        player.update(&press_e(), &mut car, &mut camera, DT);
        assert!(!player.is_driving());

        player.position = -2.0;
        player.update(&press_e(), &mut car, &mut camera, DT);
        assert!(player.is_driving());

        // it can't get out while the car is moving
        for _ in 0..180 {
            player.update(&hold(&[KeyCode::KeyW]), &mut car, &mut camera, DT);
        }
        player.update(&press_e(), &mut car, &mut camera, DT);
        assert!(player.is_driving());

        // S stops the car, holding it longer would drive backwards
        for _ in 0..48 {
            player.update(&hold(&[KeyCode::KeyS]), &mut car, &mut camera, DT);
        }
        player.update(&press_e(), &mut car, &mut camera, DT);
        assert!(!player.is_driving());
        assert!(player.distance_to(&car) < REACH);
    }

    #[test]
    fn the_car_is_solid_from_every_side() {
        let car = Car::new(None);
        for i in 0..64 {
            let angle = i as f32 / 64.0 * std::f32::consts::TAU;
            let mut player = standing();
            player.offset = car.offset + angle.sin() * 4.0;
            player.position = car.position + angle.cos() * 4.0;
            for _ in 0..400 {
                // walk straight to the middle of the car
                player.walk(&hold(&[KeyCode::KeyW]), angle + std::f32::consts::PI, DT);
                player.stay_out_of(&car);
                let side = (player.offset - car.offset).abs();
                let along = (player.position - car.position).abs();
                assert!(side > car::WIDTH / 2.0 || along > car::LENGTH / 2.0);
            }
        }
    }
}
