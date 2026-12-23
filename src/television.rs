use crate::camera::View;
use crate::cast::{self, Who};
use crate::light::Light;
use crate::places::{Thing, Use};
use crate::random::salted;
use crate::shapes::Model;
use crate::surface::BOARDS;
use crate::triangles::{STATIC, Screen};
use crate::vec3::{Basis, UP, Vec3, vec3};

/// size of the glass, in meters
const GLASS: (f32, f32) = (0.54, 0.4);
const WOOD: u32 = 0x00583C28;
const PLASTIC: u32 = 0x00302C38;
const METAL: u32 = 0x00747080;

/// what is on the screen, it changes each time someone touches it
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Channel {
    Noise,
    /// someone standing in the noise
    Someone,
    /// you, seen from behind
    You,
    Off,
}

impl Channel {
    pub fn next(self) -> Channel {
        match self {
            Channel::Noise => Channel::Someone,
            Channel::Someone => Channel::You,
            _ => Channel::Off,
        }
    }

    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Channel::Noise => &[],
            Channel::Someone => &["the noise makes a shape."],
            Channel::You => &["it is a road at night.", "it is you, seen from behind."],
            Channel::Off => &["it was never plugged in."],
        }
    }
}

/// an old television, id is different for each one
#[derive(Clone, Copy)]
pub struct Television {
    pub id: i32,
    /// middle of the glass
    pub at: Vec3,
    /// where it looks
    turn: Basis,
}

impl Television {
    /// put a television on a model, at is the middle of its bottom
    pub fn new(id: i32, model: &mut Model, at: Vec3, heading: f32) -> Television {
        let turn = Basis::new(heading, 0.0);
        let mut case = Model::default();
        case.soft_block(
            vec3(0.0, 0.03, 0.0),
            vec3(0.86, 0.56, 0.4),
            0.03,
            BOARDS | WOOD,
        );
        // the back of the tube
        case.wedge(vec3(0.0, 0.1, -0.28), vec3(0.6, 0.4, 0.3), 0.75, PLASTIC);
        case.soft_block(
            vec3(-0.08, 0.07, 0.19),
            vec3(0.64, 0.48, 0.03),
            0.02,
            PLASTIC,
        );
        // two wheels, a grid for the sound, and the legs
        for y in [0.44, 0.33] {
            let wheel = [
                (vec3(0.33, y, 0.2), 0.036),
                (vec3(0.33, y, 0.23), 0.03),
                (vec3(0.33, y, 0.231), 0.0),
            ];
            case.pipe(&wheel, 10, METAL);
        }
        for i in 0..6 {
            case.block(
                vec3(0.33, 0.1 + i as f32 * 0.026, 0.2),
                vec3(0.11, 0.009, 0.01),
                PLASTIC,
            );
        }
        for x in [-0.33, 0.33] {
            case.block(vec3(x, 0.0, 0.0), vec3(0.04, 0.04, 0.3), PLASTIC);
        }
        for (x, tip) in [(-0.05, -0.36), (0.05, 0.3)] {
            let foot = vec3(x, 0.59, -0.05);
            case.stick(foot, vec3(tip, 1.12, -0.12), (0.007, 0.004), 4, METAL);
            case.ball(vec3(tip, 1.12, -0.12), vec3(0.011, 0.011, 0.011), 4, METAL);
        }
        model.add(&case, at, &turn);
        Television {
            id,
            at: at + turn.apply(vec3(-0.08, 0.31, 0.215)),
            turn,
        }
    }

    pub fn thing(&self) -> Thing {
        Thing {
            at: self.at,
            action: Use::Television(self.id),
            prompt: "touch the screen",
            model: Model::default(),
        }
    }

    pub fn moved(&self, shift: Vec3) -> Television {
        Television {
            at: self.at + shift,
            ..*self
        }
    }

    pub fn draw(&self, screen: &mut Screen, view: &View, channel: Channel) {
        let (w, h) = (GLASS.0 / 2.0, GLASS.1 / 2.0);
        let mut glass = Model::default();
        let color = if channel == Channel::Off {
            0x000C0A10
        } else {
            STATIC | 0x00B8C0C8
        };
        // the glass is a bit round
        let edge = 0.8;
        let corners = [
            (-w, -h * edge),
            (-w * edge, -h),
            (w * edge, -h),
            (w, -h * edge),
            (w, h * edge),
            (w * edge, h),
            (-w * edge, h),
            (-w, h * edge),
        ]
        .map(|(x, y)| vec3(x, y, 0.0));
        for i in 0..8 {
            let middle = vec3(0.0, 0.0, 0.025);
            glass.triangle([middle, corners[i], corners[(i + 1) % 8]], color);
        }
        screen.model(view, &glass.triangles, self.at, &self.turn);

        let picture = match channel {
            Channel::Someone => {
                let who = (salted(self.id, 300) * (cast::ALL.len() as f32 - 0.01)) as usize;
                cast::sprite(cast::ALL[who], false)
            }
            Channel::You => cast::sprite(Who::You, true),
            _ => return,
        };
        // a drawing 1.8 meters tall inside a glass
        let size = 0.19;
        let small = Basis {
            right: -self.turn.right * size,
            up: UP * size,
            forward: self.turn.forward,
        };
        let foot = self.at + self.turn.forward * 0.035 - UP * (h * 0.95);
        screen.sprite(view, picture, foot, &small);
    }

    /// the light of the screen on what it has in front, it never stays still
    pub fn light(&self, channel: Channel, time: f32) -> Option<Light> {
        if channel == Channel::Off {
            return None;
        }
        let blink = 0.75 + 0.25 * salted((time * 18.0) as i32, 301);
        Some(Light {
            at: self.at + self.turn.forward * 0.35,
            color: vec3(0.34, 0.4, 0.46) * blink,
            reach: 5.5,
            beam: None,
            haze: 0.7,
        })
    }
}
