use crate::vec3::{Vec3, vec3};

/// the three channels as numbers from 0 to 255
pub fn split(color: u32) -> Vec3 {
    vec3(
        ((color >> 16) & 0xFF) as f32,
        ((color >> 8) & 0xFF) as f32,
        (color & 0xFF) as f32,
    )
}

/// put the three channels back together
pub fn join(color: Vec3) -> u32 {
    let channel = |value: f32| value.clamp(0.0, 255.0) as u32;
    (channel(color.x) << 16) | (channel(color.y) << 8) | channel(color.z)
}
