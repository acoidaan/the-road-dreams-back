use std::collections::HashSet;
use winit::keyboard::KeyCode;

/// what the player is doing right now, filled by window.rs
#[derive(Clone, Default)]
pub struct Input {
    pub keys: HashSet<KeyCode>,
    /// keys that went down since the last frame
    pub pressed: HashSet<KeyCode>,
    /// the player has gone to another window
    pub away: bool,
    /// how much the mouse moved to the right since the last frame
    pub mouse_x: f32,
    /// the same, downwards
    pub mouse_y: f32,
    /// what the last picture needed
    pub took: Took,
}

/// how long the last picture took, in seconds
#[derive(Clone, Copy, Default)]
pub struct Took {
    /// to move and draw everything
    pub draw: f32,
    /// to make it as big as the window and give it to the system
    pub show: f32,
    /// size of the window, in pixels
    pub window: (u32, u32),
}

impl Input {
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys.contains(&key)
    }

    pub fn was_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key)
    }
}
