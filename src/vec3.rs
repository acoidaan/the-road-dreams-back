use std::ops::{Add, AddAssign, Mul, Neg, Sub};

/// a point, a direction or a color, depending on who uses it
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// to the right of the road
    pub x: f32,
    /// upwards
    pub y: f32,
    /// along the trip
    pub z: f32,
}

pub const UP: Vec3 = vec3(0.0, 1.0, 0.0);

pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub fn dot(self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// a direction perpendicular to both
    pub fn cross(self, other: Vec3) -> Vec3 {
        vec3(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// the same direction with length 1, or zero if it has none
    pub fn normalized(self) -> Vec3 {
        let length = self.length();
        if length < 1e-6 {
            return Vec3::default();
        }
        self * (1.0 / length)
    }

    /// multiply each part with its partner, light on a color works like this
    pub fn times(self, other: Vec3) -> Vec3 {
        vec3(self.x * other.x, self.y * other.y, self.z * other.z)
    }

    pub fn lerp(self, other: Vec3, t: f32) -> Vec3 {
        self + (other - self) * t
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, other: Vec3) -> Vec3 {
        vec3(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, other: Vec3) {
        *self = *self + other;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, other: Vec3) -> Vec3 {
        vec3(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        vec3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        self * -1.0
    }
}

/// three perpendicular directions: how something is turned
#[derive(Clone, Copy, Debug)]
pub struct Basis {
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
}

impl Basis {
    /// heading turns to the right and pitch looks up, both in radians
    pub fn new(heading: f32, pitch: f32) -> Basis {
        let (sin, cos) = heading.sin_cos();
        let (pitch_sin, pitch_cos) = pitch.sin_cos();
        Basis {
            right: vec3(cos, 0.0, -sin),
            up: vec3(-sin * pitch_sin, pitch_cos, -cos * pitch_sin),
            forward: vec3(sin * pitch_cos, pitch_sin, cos * pitch_cos),
        }
    }

    /// from its own directions to the ones of the world
    pub fn apply(&self, local: Vec3) -> Vec3 {
        self.right * local.x + self.up * local.y + self.forward * local.z
    }

    /// from the directions of the world to its own
    pub fn undo(&self, world: Vec3) -> Vec3 {
        vec3(
            world.dot(self.right),
            world.dot(self.up),
            world.dot(self.forward),
        )
    }

    /// something turned inside something that is already turned
    pub fn turn(&self, inner: &Basis) -> Basis {
        Basis {
            right: self.apply(inner.right),
            up: self.apply(inner.up),
            forward: self.apply(inner.forward),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_basis_can_be_undone() {
        let basis = Basis::new(0.7, -0.3);
        let point = vec3(1.0, 2.0, 3.0);
        assert!((basis.undo(basis.apply(point)) - point).length() < 1e-5);
        // the right hand side stays on the right
        assert!((basis.up.cross(basis.forward) - basis.right).length() < 1e-5);
    }
}
