use crate::input::Input;
use crate::vec3::{Basis, Vec3};

/// how much the head turns with the mouse, higher is more sensitive
const SENSITIVITY: f32 = 0.002;
/// how far the head can tilt up or down, in radians
const MAX_PITCH: f32 = 1.45;

/// where the head points
pub struct Camera {
    /// to the sides, in radians, relative to the car while driving
    pub look: f32,
    /// up (positive) or down (negative), in radians
    pub pitch: f32,
}

impl Camera {
    pub fn new() -> Camera {
        Camera {
            look: 0.0,
            pitch: 0.0,
        }
    }

    /// turn the head with the mouse
    pub fn update(&mut self, input: &Input) {
        self.look += input.mouse_x * SENSITIVITY;
        // the mouse counts down as positive
        self.pitch = (self.pitch - input.mouse_y * SENSITIVITY).clamp(-MAX_PITCH, MAX_PITCH);
    }
}

/// everything needed to draw the world from someone's eyes
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub basis: Basis,
    /// how much the world curls up (positive) or falls (negative) far away
    pub bend: f32,
}
