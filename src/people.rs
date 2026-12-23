use crate::camera::View;
use crate::cast::{self, Figure, Who};
use crate::ground::ground_height;
use crate::mood::strangeness;
use crate::random::salted;
use crate::road::{PLACE_EVERY, STRETCH, road_center};
use crate::triangles::Screen;
use crate::vec3::{Vec3, vec3};
use crate::walls::Wall;

/// there can be someone standing every so many meters
const SPACING: f32 = 38.0;
/// nobody waits before this point, in meters
const FIRST: f32 = 190.0;
/// how close you can get before they are gone, in meters
const SHY: f32 = 24.0;
/// further than this the fog hides them, in meters
const VISIBLE: f32 = 120.0;

/// how close a group lets you get before looking at you, in meters
const NOTICE: f32 = 45.0;

/// a group that notices you, nobody wants to be near them on foot
pub struct Crowd {
    pub center: Vec3,
    pub members: Vec<Figure>,
}

impl Crowd {
    pub fn walls(&self) -> impl Iterator<Item = Wall> {
        self.members.iter().map(|one| Wall::new(one.at, 0.4, 0.4))
    }

    /// all of them turn at once when you are close
    pub fn draw(&self, screen: &mut Screen, view: &View) {
        let noticed = self.distance(view.eye) < NOTICE;
        for one in &self.members {
            let looking = one.looking.filter(|_| !noticed);
            Figure { looking, ..*one }.draw(screen, view);
        }
    }

    /// distance along the ground
    pub fn distance(&self, from: Vec3) -> f32 {
        (self.center.x - from.x).hypot(self.center.z - from.z)
    }
}

struct Someone {
    index: i32,
    figure: Figure,
}

/// the ones who stand next to the road
#[derive(Default)]
pub struct People {
    /// the ones who have already noticed you
    met: Vec<(i32, Meeting)>,
}

/// what someone next to the road is doing, it only goes forward,
/// so walking back and forth doesn't make them blink
#[derive(Clone, Copy, PartialEq)]
enum Meeting {
    /// standing there, waiting for you to come
    Waiting,
    /// you came too close, and now there is nobody
    Gone,
    /// when you weren't looking, it walked to the middle of the road
    Following,
    /// it won't come back
    Never,
}

impl People {
    fn meeting(&self, index: i32) -> Meeting {
        let met = self.met.iter().find(|met| met.0 == index);
        met.map_or(Meeting::Waiting, |met| met.1)
    }

    /// draw the ones that are far enough
    pub fn draw(&self, screen: &mut Screen, view: &View) {
        self.each_near(view.eye.z, |someone, meeting| {
            if matches!(meeting, Meeting::Gone | Meeting::Never) {
                return;
            }
            let gap = view.eye - someone.figure.at;
            if (SHY..VISIBLE).contains(&gap.x.hypot(gap.z)) {
                someone.figure.draw(screen, view);
            }
        });
    }

    /// see who has noticed you, true when someone disappears in front of you
    pub fn update(&mut self, view: &View) -> bool {
        let mut left = false;
        let mut changes = Vec::new();
        self.each_near(view.eye.z, |someone, meeting| {
            let gap = someone.figure.at - view.eye;
            let distance = gap.x.hypot(gap.z);
            let ahead = gap.dot(view.basis.forward) > 0.0;
            let follows = strangeness(someone.figure.at.z) > 0.25;
            let next = match meeting {
                Meeting::Waiting if distance < SHY => Meeting::Gone,
                Meeting::Gone if follows && !ahead && distance > SHY + 3.0 => Meeting::Following,
                Meeting::Following if distance < SHY => Meeting::Never,
                _ => return,
            };
            left |= ahead && next != Meeting::Following;
            changes.push((someone.index, next));
        });
        for change in changes {
            self.met.retain(|met| met.0 != change.0);
            self.met.push(change);
        }
        left
    }

    fn each_near(&self, z: f32, mut each: impl FnMut(Someone, Meeting)) {
        let nearest = (z / SPACING).round() as i32;
        let around = (VISIBLE / SPACING) as i32 + 1;
        for index in nearest - around..=nearest + around {
            let meeting = self.meeting(index);
            if let Some(someone) = someone(index, meeting) {
                each(someone, meeting);
            }
        }
    }
}

/// who is at this point of the trip, if there is anyone
fn someone(index: i32, meeting: Meeting) -> Option<Someone> {
    let at_z = (index as f32 + salted(index, 80) * 0.5) * SPACING;
    let strange = strangeness(at_z);
    if at_z < FIRST || salted(index, 81) > 0.22 + strange * 0.6 {
        return None;
    }

    // the places have their own people
    let place = STRETCH * PLACE_EVERY as f32;
    if (at_z - (at_z / place).round() * place).abs() < 20.0 {
        return None;
    }

    // the ones you leave behind walk to the middle of the road
    let passed = matches!(meeting, Meeting::Following | Meeting::Never);
    // and later some of them wait for you there
    let blocking = salted(index, 87) < (strange - 0.45) * 0.4;
    let side = if passed || blocking {
        (salted(index, 82) - 0.5) * 2.0
    } else {
        let side = if salted(index, 83) < 0.5 { -1.0 } else { 1.0 };
        side * (3.4 + salted(index, 84) * 5.0)
    };
    let x = road_center(at_z) + side;
    let random = salted(index, 86) * 0.999;
    let (who, height) = if salted(index, 85) < strange * 1.2 - 0.2 {
        let strangers = [
            (Who::Long, 2.9),
            (Who::Headless, 1.85),
            (Who::Smile, 2.2),
            (Who::You, 1.8),
        ];
        strangers[(random * strangers.len() as f32) as usize]
    } else {
        let who = cast::ALL[(random * cast::NORMAL as f32) as usize];
        (who, 1.7 + salted(index, 88) * 0.2)
    };
    Some(Someone {
        index,
        figure: Figure {
            who,
            at: vec3(x, ground_height(x, at_z), at_z),
            height,
            looking: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Basis;

    fn view(eye: Vec3, heading: f32) -> View {
        View {
            eye,
            basis: Basis::new(heading, 0.0),
            bend: 0.0,
        }
    }

    #[test]
    fn people_are_gone_when_you_get_there_and_stay_gone() {
        let mut people = People::default();
        let mut count = 0;
        for index in 0..100 {
            let Some(first) = someone(index, Meeting::Waiting) else {
                continue;
            };
            count += 1;
            let from = |distance: f32| view(first.figure.at + vec3(0.0, 1.6, -distance), 0.0);
            people.update(&from(40.0));
            assert!(people.meeting(index) == Meeting::Waiting);
            people.update(&from(SHY - 1.0));
            assert!(people.meeting(index) == Meeting::Gone);

            // back and forth looking at the same point, nobody blinks
            for i in 0..50 {
                people.update(&from(SHY - 3.0 + (i % 7) as f32));
                assert!(people.meeting(index) == Meeting::Gone);
            }
        }
        assert!(count > 20);
    }

    #[test]
    fn they_follow_you_only_once() {
        let mut people = People::default();
        let index = (40..100)
            .find(|&index| someone(index, Meeting::Waiting).is_some())
            .unwrap();
        let at = someone(index, Meeting::Waiting).unwrap().figure.at;
        let from = |distance: f32, heading: f32| view(at + vec3(0.0, 1.6, distance), heading);
        people.update(&from(0.0, 0.0));
        people.update(&from(SHY + 5.0, 0.0));
        assert!(people.meeting(index) == Meeting::Following);
        for i in 0..50 {
            people.update(&from(i as f32, (i % 2) as f32 * 3.1));
            people.update(&from(50.0 - i as f32, (i % 2) as f32 * 3.1));
        }
        assert!(people.meeting(index) == Meeting::Never);
    }
}
