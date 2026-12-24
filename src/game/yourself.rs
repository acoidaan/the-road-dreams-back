use super::*;
use crate::body::{Hand, Pose};
use crate::furniture;

// what you can see of yourself, and what you carry

/// where the handle of the can is, from the eyes
const CAN_AT: Vec3 = vec3(0.3, -0.36, 0.5);

/// the part of the phone that is next to your ear
fn handset() -> Model {
    let mut phone = Model::default();
    let black = PAINT | 0x00201C26;
    let bar = [
        (vec3(0.0, 0.085, 0.004), 0.017),
        (vec3(0.0, 0.05, -0.008), 0.0155),
        (vec3(0.0, 0.0, -0.012), 0.015),
        (vec3(0.0, -0.05, -0.008), 0.0155),
        (vec3(0.0, -0.085, 0.004), 0.017),
    ];
    phone.pipe(&bar, 10, black);
    for y in [-0.092, 0.092] {
        // the two round ends look at the ear and at the mouth
        let cup = [
            (vec3(0.0, y, -0.016), 0.004),
            (vec3(0.0, y, -0.012), 0.022),
            (vec3(0.0, y, 0.01), 0.03),
            (vec3(0.0, y, 0.03), 0.032),
            (vec3(0.0, y, 0.034), 0.027),
            (vec3(0.0, y, 0.03), 0.0),
        ];
        phone.pipe(&cup, 12, black);
    }
    phone
}

impl Game {
    /// true while you look at the last thing you have found
    pub(super) fn is_showing(&self) -> bool {
        let has_shape = !matches!(
            self.story.showing,
            None | Some(Memory::Voice | Memory::Name)
        );
        has_shape && self.story.is_reading()
    }

    /// your body, when you are not driving
    pub(super) fn draw_yourself(&self, screen: &mut Screen, view: &View) {
        if self.story.ending.is_some() || self.lost.is_some() || self.stop.is_some() {
            return;
        }
        if let Some(rest) = &self.resting {
            return self.draw_sitting(screen, view, rest.heading);
        }
        let chair = self.places.iter().find_map(|place| place.chair);
        if let (Some(_), Some((_, heading))) = (&self.table, chair) {
            return self.draw_sitting(screen, view, heading);
        }
        if !self.player.is_standing() {
            return;
        }

        let here = self.here();
        let tall = self.player.view(&self.car, &self.camera).eye.y - player::EYE_HEIGHT;
        let body = Basis::new(self.camera.look, 0.0);
        // the neck goes forward to look down, so the chest doesn't cover the legs
        let lean = (-self.camera.pitch).max(0.0).sin() * 0.17;
        let feet = vec3(here.x, tall, here.z) - body.forward * lean;
        let mut pose = self.player.pose(self.camera.look);
        // what the hands hold follows the eyes, so it has to be seen from the body
        let mut hold = |thing: &Model, at: Vec3, turn: &Basis, thumb: Vec3, back: Vec3| {
            screen.model(view, &thing.triangles, at, turn);
            pose.hands[1] = Hand::around(
                body.undo(at - feet),
                body.undo(turn.apply(thumb)),
                body.undo(turn.apply(back)),
                false,
            );
        };
        if let Some(memory) = self.story.showing.filter(|_| self.is_showing()) {
            // close enough to read it
            let at = view.eye + view.basis.apply(vec3(0.05, -0.05, 0.36));
            let turn = Basis {
                right: -view.basis.right,
                up: view.basis.up,
                forward: -view.basis.forward,
            };
            let thing = furniture::memory(memory);
            screen.model(view, &thing.triangles, at, &turn);
            // where the thumb is, on the front and next to the lower corner
            let thumb = match memory {
                Memory::Photo => vec3(0.094, -0.062, -0.008),
                Memory::Drawing => vec3(0.113, -0.056, -0.008),
                Memory::Receipt => vec3(0.046, -0.086, -0.008),
                _ => vec3(0.08, -0.034, -0.02),
            };
            pose.hands[1] = Hand::pinching(
                body.undo(at + view.basis.apply(thumb) - feet),
                body.undo(view.basis.apply(vec3(-0.6, 0.8, 0.1))),
                body.undo(view.basis.apply(vec3(0.62, 0.42, 0.66))),
            );
            return screen.model(view, &pose.model().triangles, feet, &body);
        }
        if self.on_phone {
            let at = view.eye + view.basis.apply(vec3(0.17, -0.09, 0.33));
            let turn = view.basis.turn(&Basis::new(-0.95, 0.12));
            hold(&handset(), at, &turn, UP, vec3(0.45, 0.0, -1.0));
        } else if self.can.is_some() {
            let swing = (self.player.steps() as f32 * PI + self.time).sin() * 0.03;
            // it hangs, it doesn't go up and down with the eyes as much as they do
            let eyes = Basis::new(self.camera.look, self.camera.pitch * 0.6);
            let at = view.eye + eyes.apply(CAN_AT);
            let turn = body.turn(&Basis::new(0.12, swing));
            hold(
                &furniture::can(),
                at,
                &turn,
                vec3(0.0, 0.0, 1.0),
                vec3(1.0, 0.35, 0.0),
            );
        }
        screen.model(view, &pose.model().triangles, feet, &body);
    }

    /// on a chair, resting or at the table of the toll
    fn draw_sitting(&self, screen: &mut Screen, view: &View, heading: f32) {
        let striking = matches!(
            self.table.as_ref().map(|table| &table.phase),
            Some(
                Phase::Strike { face: Side::You }
                    | Phase::Result {
                        face: Side::You,
                        ..
                    }
            )
        );
        let resting = |side: f32| Hand {
            at: vec3(side * 0.12, -0.61, 0.3),
            turn: Basis::new(-side * 0.35, -0.1),
            closed: 0.12,
        };
        let mut right = resting(1.0);
        if striking {
            // the match goes up from between the fingers
            let (thumb, back) = (vec3(-0.3, 1.0, 0.2), vec3(1.0, 0.2, -0.5));
            right = Hand::around(vec3(0.11, -0.2, 0.4), thumb, back, false);
            right.closed = 0.8;
        }
        let pose = Pose {
            neck: vec3(0.0, -0.25, -0.05),
            hips: vec3(0.0, -0.72, -0.14),
            hands: [resting(-1.0), right],
            feet: [vec3(-0.13, -1.2, 0.35), vec3(0.13, -1.2, 0.35)],
        };
        let turn = Basis::new(heading, 0.0);
        screen.model(view, &pose.model().triangles, view.eye, &turn);
    }
}
