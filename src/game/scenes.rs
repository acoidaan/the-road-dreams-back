use super::*;

// moments when the game takes the control for a while: pushing something heavy,
// losing at the toll and the end of the red car

/// seconds of pushing that something heavy needs, and how long each breath is
const PUSH_TIME: f32 = 2.0;
const PUSH_BREATH: f32 = 1.3;
/// losing at the toll: when he strikes a match, when the chairs change, and how long he walks
pub(super) const LOST_DARK: f32 = 3.4;
pub(super) const LOST_SWAP: f32 = 7.0;
pub(super) const LOST_WALK: f32 = 4.6;
/// the red car turns the wheel this far from the end, in meters
const SWERVE_AT: f32 = 34.0;

/// how close you are to what you push, in meters
const PUSH_CLOSE: f32 = 1.1;

impl Game {
    /// something heavy only moves while you push it, true if it is happening
    pub(super) fn push(&mut self, input: &Input, dt: f32) -> bool {
        let target = self.target().map(|target| target.action);
        let Some(Use::Move(number)) = target else {
            self.effort = 0.0;
            return false;
        };
        let barrier = &mut self.barriers[number];
        if self.player.is_driving() || !barrier.heavy || !input.is_key_down(KeyCode::KeyE) {
            self.effort = 0.0;
            return false;
        }
        let before = barrier.done_part;
        // the hands don't leave it
        let here = vec3(self.player.offset, 0.0, self.player.position);
        self.player.follow(barrier.closest(here), PUSH_CLOSE, dt);
        // it gives up a bit each time, like the breath
        let breath = (self.effort * TAU / PUSH_BREATH).sin().max(0.0);
        if self.effort % PUSH_BREATH < dt {
            self.sound.play(Event::Drag);
        }
        self.effort += dt;
        self.shake = self.shake.max(breath * 0.35);
        if barrier.push(breath * dt / PUSH_TIME) {
            self.sound.play(Event::Bump);
            self.story.tell(barrier.done);
        } else if before == 0.0 {
            self.story.say(&[barrier.pushing]);
        } else {
            // the words of someone who is alone and pushes a tree
            let now = barrier.done_part;
            for (part, line) in [
                (0.38, "a bit more. i can do it."),
                (0.74, "almost. almost."),
            ] {
                if before < part && now >= part {
                    self.story.say(&[line]);
                }
            }
        }
        true
    }

    /// the red car knows where it goes, and who is in the road
    pub(super) fn meet_yourself(&mut self) {
        let red = self.dreams.last() == Some(&Ending::Keeper) && !self.story.remembers_everything();
        let gap = 8.0 * APART - self.car.position;
        if red && self.player.is_driving() && (0.0..SWERVE_AT).contains(&gap) {
            self.swerve = Some(0.0);
            self.sound.play(Event::Skid);
            self.story.say(&["there is someone in the road."]);
        }
    }

    pub(super) fn crash(&mut self, dt: f32) {
        let Some(time) = &mut self.swerve else { return };
        *time += dt;
        let time = *time;
        let tree = self.places.iter().find(|place| place.index == 8);
        let Some(tree) = tree.map(Place::tree) else {
            return;
        };
        let (dx, dz) = (tree.x - self.car.offset, tree.z - self.car.position);
        let wanted = dx.atan2(dz);
        self.car.heading += (wanted - self.car.heading) * (dt * 1.6 * time).min(1.0);
        self.car.speed += (8.5 - self.car.speed) * dt;
        self.car.update(&Input::default(), dt);
        self.shake = self.shake.max(0.3);
        if dx.hypot(dz) < 2.9 || time > 12.0 {
            self.sound.play(Event::Bump);
            self.sound.play(Event::Splash);
            self.shake = 1.0;
            // there is nothing to see after this
            self.fade = 0.97;
            self.finish(Ending::Crash);
        }
    }

    /// the last candle goes out, and you see from the other chair how he leaves
    pub(super) fn lose(&mut self, dt: f32) {
        let Some(time) = &mut self.lost else { return };
        let before = *time;
        *time += dt;
        let now = *time;
        let at = |moment: f32| before < moment && now >= moment;
        if at(1.4) {
            self.story.say(&["the last candle."]);
        }
        if at(LOST_DARK) {
            self.sound.play(Event::Strike);
            self.story
                .say(&["he stands up. you find out that you can't."]);
        }
        if at(LOST_SWAP - 0.5) {
            self.sound.play(Event::Gone);
        }
        let toll = self.places.iter_mut().find(|p| p.kind == Kind::Toll);
        let Some(toll) = toll else {
            return self.finish(Ending::Chair);
        };
        if at(LOST_DARK) {
            // he is next to you, and he is wearing your clothes
            let (chair, _) = toll.chair.unwrap_or_default();
            toll.figures.clear();
            toll.figures.push(Figure {
                who: Who::You,
                at: vec3(chair.x - 0.75, chair.y - 1.15, chair.z + 0.55),
                height: 1.82,
                looking: None,
            });
        }
        if at(LOST_SWAP) {
            self.sound.play(Event::CarDoor);
            self.story.say(&["your coat fits him."]);
            (self.camera.look, self.camera.pitch) = (0.0, -0.05);
            toll.gate = None;
        }
        let walk = now - LOST_SWAP;
        if walk > 0.0 {
            let eye = toll.other_chair();
            toll.figures.clear();
            let spot = if walk < LOST_WALK {
                let at = toll.way_out(walk);
                toll.figures.push(Figure {
                    who: Who::You,
                    at,
                    height: 1.75,
                    looking: Some(toll.way_out(walk + 0.4)),
                });
                if (walk * 1.7).fract() < dt * 1.7 {
                    self.sound.play(Event::Step(Surface::Road));
                }
                at
            } else {
                self.car.at()
            };
            // the eyes are the only thing that still moves, until he is far
            let follow = if walk < LOST_WALK + 2.6 { 1.5 } else { 0.0 };
            let gap = spot - eye.0;
            let wanted = gap.x.atan2(gap.z) - eye.1;
            let wanted = (wanted + PI).rem_euclid(TAU) - PI;
            self.camera.look += (wanted - self.camera.look) * (dt * follow).min(1.0);
        }
        if at(LOST_SWAP + LOST_WALK) {
            self.sound.play(Event::CarDoor);
            self.story.say(&["he knows how to drive it."]);
        }
        if walk > LOST_WALK + 0.8 {
            let car = &mut self.car;
            car.speed = (car.speed + 2.2 * dt).min(8.0);
            let ahead = road_center(car.position + 6.0) - car.offset;
            car.heading += (ahead.atan2(6.0) - car.heading) * (dt * 2.0).min(1.0);
            car.update(&Input::default(), dt);
        }
        if walk > LOST_WALK + 5.5 {
            self.finish(Ending::Chair);
        }
    }
}
