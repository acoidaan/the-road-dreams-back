use crate::shapes::{Model, Slice};
use crate::vec3::{Basis, UP, Vec3, vec3};

const SKIN: u32 = 0x00A88470;
/// between the fingers and under the knuckles
const CREASE: u32 = 0x00583830;
const NAIL: u32 = 0x00C8A898;
const COAT: u32 = 0x00586450;
/// the edges of the coat
const CUFF: u32 = 0x00404A3C;
const SHIRT: u32 = 0x00908C88;
const TROUSERS: u32 = 0x002C303C;
const SHOES: u32 = 0x00141218;
const SOLE: u32 = 0x00403C48;

/// from the wrist, the middle of what a closed hand holds
const GRIP: Vec3 = vec3(0.0, -0.024, 0.092);
/// and where the thumb of an open hand presses
const THUMB: Vec3 = vec3(-0.068, -0.026, 0.094);
/// upper arm and forearm, thigh and shin, in meters
const ARM: (f32, f32) = (0.29, 0.27);
const LEG: (f32, f32) = (0.47, 0.47);

/// where a hand is and what it does
#[derive(Clone, Copy)]
pub struct Hand {
    /// the middle of what it holds
    pub at: Vec3,
    /// the fingers go forward, and the back of the hand looks up
    pub turn: Basis,
    /// from 0 (open) to 1 (a fist around something thin)
    pub closed: f32,
}

/// all of you, measured from the same point
pub struct Pose {
    pub neck: Vec3,
    pub hips: Vec3,
    /// first the left one
    pub hands: [Hand; 2],
    /// heels, first the left one
    pub feet: [Vec3; 2],
}

impl Hand {
    /// a hand around a bar, thumb is the way the thumb points along it, and back is
    /// where the back of the hand looks
    pub fn around(at: Vec3, thumb: Vec3, back: Vec3, left: bool) -> Hand {
        let thumb = thumb.normalized();
        let right = if left { thumb } else { -thumb };
        let up = (back - right * back.dot(right)).normalized();
        Hand {
            at,
            turn: Basis {
                right,
                up,
                forward: right.cross(up),
            },
            closed: 1.0,
        }
    }

    /// the right hand with something flat between the thumb, at a point, and the
    /// fingers, that go behind it
    pub fn pinching(at: Vec3, fingers: Vec3, back: Vec3) -> Hand {
        let mut hand = Hand::around(at, fingers.cross(back), back, false);
        hand.at = at + hand.turn.apply(GRIP - THUMB);
        hand.closed = 0.0;
        hand
    }

    /// where the arm ends
    fn wrist(&self) -> Vec3 {
        self.at - self.turn.apply(GRIP)
    }
}

/// the joint in the middle of an arm or a leg, bent towards a direction
fn joint(from: Vec3, to: Vec3, (first, second): (f32, f32), towards: Vec3) -> Vec3 {
    let gap = to - from;
    let long = gap.length().clamp(0.05, (first + second) * 0.999);
    let way = gap.normalized();
    // how far along the straight line the joint is, and how far from it
    let along = (first * first - second * second + long * long) / (2.0 * long);
    let out = (first * first - along * along).max(0.0).sqrt();
    let side = (towards - way * towards.dot(way)).normalized();
    from + way * along + side * out
}

impl Pose {
    pub fn model(&self) -> Model {
        let mut model = Model::default();
        self.torso(&mut model);
        for (i, side) in [(0, -1.0), (1, 1.0)] {
            self.arm(&mut model, side, &self.hands[i]);
            self.leg(&mut model, side, self.feet[i]);
        }
        model
    }

    /// the same, as someone else sees it
    pub fn whole(&self) -> Model {
        let mut model = self.model();
        head(&mut model, self.neck + vec3(0.0, 0.17, 0.02));
        model
    }

    /// everything moved to somewhere else
    pub fn moved(mut self, by: Vec3) -> Pose {
        self.neck += by;
        self.hips += by;
        for hand in &mut self.hands {
            hand.at += by;
        }
        self.feet = self.feet.map(|foot| foot + by);
        self
    }

    /// take a hand to a point, or as close as the arm gets
    pub fn reach(&mut self, hand: usize, to: Vec3) {
        let side = hand as f32 * 2.0 - 1.0;
        let shoulder = self.neck + vec3(side * 0.182, -0.065, 0.0);
        let gap = to - shoulder;
        let long = gap.length().min(ARM.0 + ARM.1 + 0.05);
        self.hands[hand].at = shoulder + gap.normalized() * long;
    }

    fn torso(&self, model: &mut Model) {
        let slice = |t: f32, wide: f32, deep: f32| Slice {
            at: self.hips.lerp(self.neck, t),
            half: (wide, deep),
        };
        let ahead = vec3(0.0, 0.0, 1.0);
        let coat = [
            slice(-0.1, 0.178, 0.115),
            slice(0.12, 0.17, 0.112),
            slice(0.45, 0.172, 0.112),
            slice(0.75, 0.192, 0.118),
            slice(0.92, 0.178, 0.095),
            slice(1.0, 0.09, 0.07),
        ];
        model.body(&coat, ahead, 0.35, 18, COAT);
        let front = |t: f32, x: f32, out: f32| self.hips.lerp(self.neck, t) + vec3(x, 0.0, out);
        // the zip, open at the top, where the shirt can be seen
        let zip = [
            (front(-0.1, 0.0, 0.114), 0.004),
            (front(0.45, 0.0, 0.112), 0.004),
            (front(0.86, 0.0, 0.106), 0.004),
        ];
        model.pipe(&zip, 4, SOLE);
        model.triangle(
            [
                front(0.86, 0.0, 0.108),
                front(0.97, 0.034, 0.088),
                front(0.97, -0.034, 0.088),
            ],
            SHIRT,
        );
        for side in [-1.0, 1.0] {
            let collar = [
                (front(0.85, side * 0.004, 0.108), 0.008),
                (front(0.96, side * 0.045, 0.09), 0.015),
                (front(1.0, side * 0.085, 0.0), 0.017),
                (front(1.0, side * 0.03, -0.07), 0.015),
            ];
            model.pipe(&collar, 6, CUFF);
            // a pocket
            model.stick(
                front(0.08, side * 0.06, 0.11),
                front(0.22, side * 0.115, 0.093),
                (0.005, 0.005),
                4,
                CUFF,
            );
        }
        let belt = self.hips.lerp(self.neck, -0.1);
        model.ball(belt, vec3(0.172, 0.09, 0.12), 8, TROUSERS);
    }

    fn arm(&self, model: &mut Model, side: f32, hand: &Hand) {
        let shoulder = self.neck + vec3(side * 0.182, -0.065, 0.0);
        let wrist = hand.wrist();
        let elbow = joint(shoulder, wrist, ARM, vec3(side * 0.55, -1.0, -0.35));
        let cuff = wrist.lerp(elbow, 0.12);
        let sleeve = [
            (shoulder - vec3(side * 0.05, -0.015, 0.0), 0.05),
            (shoulder, 0.066),
            (shoulder.lerp(elbow, 0.5), 0.057),
            (shoulder.lerp(elbow, 0.92), 0.052),
            (elbow.lerp(wrist, 0.08), 0.052),
            (elbow.lerp(wrist, 0.3), 0.048),
            (elbow.lerp(wrist, 0.62), 0.04),
            (cuff, 0.034),
        ];
        model.pipe(&sleeve, 10, COAT);
        // folds where it bends, and the cuff
        for t in [0.03, 0.14] {
            let at = elbow.lerp(wrist, t);
            let along = (wrist - elbow).normalized() * 0.012;
            model.pipe(
                &[(at - along, 0.05), (at, 0.056), (at + along, 0.05)],
                10,
                COAT,
            );
        }
        let ring = |t: f32| wrist.lerp(elbow, t);
        model.pipe(
            &[
                (ring(0.21), 0.038),
                (ring(0.13), 0.038),
                (ring(0.1), 0.033),
                (ring(0.1), 0.02),
            ],
            10,
            CUFF,
        );
        model.pipe(
            &[
                (ring(0.16), 0.026),
                (wrist, 0.0255),
                (wrist + hand.turn.forward * 0.02, 0.026),
            ],
            8,
            SKIN,
        );
        fingers_and_palm(model, side, hand);
    }

    fn leg(&self, model: &mut Model, side: f32, heel: Vec3) {
        let hip = self.hips + vec3(side * 0.095, -0.04, 0.0);
        let ankle = heel + vec3(0.0, 0.08, 0.0);
        let knee = joint(hip, ankle, LEG, vec3(side * 0.08, 0.7, 1.0));
        let cloth = [
            (hip, 0.088),
            (hip.lerp(knee, 0.5), 0.08),
            (hip.lerp(knee, 0.93), 0.064),
            (knee.lerp(ankle, 0.08), 0.062),
            (knee.lerp(ankle, 0.5), 0.056),
            (ankle, 0.052),
            (ankle - vec3(0.0, 0.03, 0.0), 0.055),
        ];
        model.pipe(&cloth, 10, TROUSERS);
        let shoe = |z: f32, y: f32, wide: f32, high: f32| Slice {
            at: heel + vec3(0.0, y, z),
            half: (wide, high),
        };
        let leather = [
            shoe(-0.07, 0.045, 0.03, 0.03),
            shoe(-0.04, 0.05, 0.038, 0.042),
            shoe(0.05, 0.05, 0.041, 0.042),
            shoe(0.13, 0.038, 0.046, 0.029),
            shoe(0.19, 0.032, 0.036, 0.02),
        ];
        model.body(&leather, UP, 0.3, 10, SHOES);
        let sole = [
            shoe(-0.075, 0.01, 0.034, 0.01),
            shoe(0.05, 0.01, 0.041, 0.01),
            shoe(0.14, 0.01, 0.049, 0.01),
            shoe(0.2, 0.012, 0.034, 0.01),
        ];
        model.body(&sole, UP, 0.5, 8, SOLE);
        for i in 0..3 {
            let z = 0.055 + i as f32 * 0.025;
            let y = 0.094 - i as f32 * 0.011;
            let lace = |x: f32| heel + vec3(x, y, z);
            model.stick(lace(-0.018), lace(0.018), (0.003, 0.003), 3, SHIRT);
        }
    }
}

/// you with your eyes closed, standing on 0, someone else has to lay it down
pub fn asleep() -> Model {
    let hand = |side: f32| {
        let at = vec3(side * 0.045, 1.16 + side * 0.03, 0.13);
        let mut hand = Hand::around(
            at,
            vec3(-side * 0.2, 1.0, 0.0),
            vec3(0.0, 0.0, 1.0),
            side < 0.0,
        );
        hand.closed = 0.35;
        hand
    };
    let pose = Pose {
        neck: vec3(0.0, 1.45, 0.0),
        hips: vec3(0.0, 0.98, 0.0),
        hands: [hand(-1.0), hand(1.0)],
        feet: [vec3(-0.1, 0.02, 0.0), vec3(0.11, 0.04, 0.03)],
    };
    let mut model = pose.model();
    head(&mut model, vec3(0.0, 1.62, 0.02));
    model
}

/// your head, with the eyes closed, around a point
fn head(model: &mut Model, at: Vec3) {
    let hair = 0x00302420;
    let p = |x: f32, y: f32, z: f32| at + vec3(x, y, z);
    model.stick(
        p(0.0, -0.2, -0.02),
        p(0.0, -0.06, 0.0),
        (0.052, 0.05),
        9,
        SKIN,
    );
    model.ball(p(0.0, 0.0, 0.0), vec3(0.078, 0.115, 0.098), 12, SKIN);
    model.ball(p(0.0, -0.065, 0.03), vec3(0.052, 0.05, 0.058), 9, SKIN);
    model.ball(p(0.0, 0.032, -0.022), vec3(0.086, 0.105, 0.098), 12, hair);
    // the nose, the mouth, and the lids
    let nose = [(p(0.0, 0.03, 0.092), 0.007), (p(0.0, -0.014, 0.112), 0.013)];
    model.pipe(&nose, 6, SKIN);
    model.stick(
        p(-0.024, -0.05, 0.091),
        p(0.024, -0.05, 0.091),
        (0.004, 0.004),
        4,
        CREASE,
    );
    for side in [-1.0, 1.0] {
        let eye = [
            (p(side * 0.018, 0.018, 0.092), 0.003),
            (p(side * 0.032, 0.013, 0.09), 0.004),
            (p(side * 0.046, 0.018, 0.08), 0.003),
        ];
        model.pipe(&eye, 4, hair);
        let brow = [
            (p(side * 0.014, 0.04, 0.093), 0.004),
            (p(side * 0.05, 0.042, 0.08), 0.003),
        ];
        model.pipe(&brow, 4, hair);
        model.ball(p(side * 0.08, 0.0, 0.0), vec3(0.012, 0.028, 0.018), 6, SKIN);
    }
}

fn fingers_and_palm(model: &mut Model, side: f32, hand: &Hand) {
    let mut flesh = Model::default();
    // the right hand has the thumb on the left
    let p = |x: f32, y: f32, z: f32| vec3(x * side, y, z);
    let palm = [
        (-0.004, 0.0, 0.026, 0.02),
        (0.02, 0.0, 0.032, 0.019),
        (0.05, 0.001, 0.041, 0.0165),
        (0.082, 0.001, 0.041, 0.0135),
        (0.094, -0.002, 0.037, 0.01),
    ]
    .map(|(z, y, wide, high)| Slice {
        at: vec3(0.0, y, z),
        half: (wide, high),
    });
    flesh.body(&palm, UP, 0.4, 14, SKIN);

    // how much each joint bends, an open hand is never completely flat
    let bend = [0.25, 0.3, 0.2].map(|rest| rest + hand.closed * (1.36 - rest));
    let bones = [0.45, 0.31, 0.24];
    for (x, long, thick) in [
        (-0.0305, 0.073, 0.0098),
        (-0.0105, 0.081, 0.0102),
        (0.0095, 0.076, 0.0098),
        (0.0285, 0.06, 0.0086),
    ] {
        let mut at = p(x, 0.002, 0.086);
        // they open a bit like a fan
        let fan = x * (1.0 - hand.closed) * 3.0;
        let mut path = vec![
            (at - vec3(0.0, 0.0, 0.012), thick * 0.95),
            (at, thick * 1.12),
        ];
        let mut angle = 0.0;
        for (i, (turn, bone)) in bend.into_iter().zip(bones).enumerate() {
            angle += turn;
            let way = vec3(fan * side, -angle.sin(), angle.cos());
            let next = at + way * (long * bone);
            path.push((at.lerp(next, 0.5), thick * (0.97 - i as f32 * 0.05)));
            path.push((next, thick * (1.03 - i as f32 * 0.1)));
            at = next;
        }
        let tip = path[path.len() - 1].0 - path[path.len() - 2].0;
        path.push((at + tip.normalized() * 0.005, thick * 0.45));
        flesh.pipe(&path, 8, SKIN);
        flesh.ball(p(x, 0.0075, 0.087), vec3(0.0095, 0.0075, 0.0105), 5, SKIN);
        // the nail is on the outside of the last bone
        let out = vec3(0.0, angle.cos(), angle.sin());
        flesh.ball(
            at + out * (thick * 0.72),
            vec3(0.0055, 0.0045, 0.0055),
            4,
            NAIL,
        );
    }

    // the shadow between one finger and the next one, and the bones of the back
    for x in [-0.0205, -0.0005, 0.019] {
        let line = [
            (p(x, 0.0085, 0.076), 0.001),
            (p(x, 0.0075, 0.09), 0.0028),
            (p(x, -0.002, 0.099), 0.0028),
        ];
        flesh.pipe(&line, 4, CREASE);
    }
    for x in [-0.03, -0.0105, 0.0095, 0.028] {
        let bone = [
            (p(x * 0.45, 0.0175, 0.03), 0.001),
            (p(x * 0.75, 0.0125, 0.06), 0.0034),
            (p(x, 0.0095, 0.084), 0.004),
        ];
        flesh.pipe(&bone, 5, SKIN);
    }

    let open = 1.0 - hand.closed;
    let thumb = [
        (p(-0.018, -0.004, 0.012), 0.0165),
        (p(-0.036, -0.01, 0.034), 0.0165),
        (p(-0.047 - open * 0.006, -0.02, 0.058), 0.0128),
        (
            p(-0.045 - open * 0.018, -0.036 + open * 0.014, 0.078),
            0.012,
        ),
        (
            p(-0.034 - open * 0.034, -0.046 + open * 0.022, 0.094),
            0.0105,
        ),
        (p(-0.03 - open * 0.04, -0.047 + open * 0.022, 0.099), 0.005),
    ];
    flesh.pipe(&thumb, 8, SKIN);
    model.add(&flesh, hand.wrist(), &hand.turn);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_reach_the_hands_and_keep_their_length() {
        let from = Vec3::default();
        for to in [
            vec3(0.1, -0.3, 0.3),
            vec3(0.4, 0.2, 0.1),
            vec3(0.0, -0.1, 0.1),
        ] {
            let elbow = joint(from, to, ARM, vec3(0.5, -1.0, 0.0));
            assert!((elbow.length() - ARM.0).abs() < 0.001);
            assert!(((to - elbow).length() - ARM.1).abs() < 0.001);
        }
        // the thumb and the back of the hand are where they were asked to be
        for left in [true, false] {
            let hand = Hand::around(from, UP, vec3(0.3, 0.2, -1.0), left);
            assert!(hand.turn.up.z < -0.9);
            let turn = &hand.turn;
            assert!((turn.right.cross(turn.up) - turn.forward).length() < 0.001);
        }
    }
}
