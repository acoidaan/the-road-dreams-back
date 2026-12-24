use crate::input::Input;
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId};

/// time between frames, 60 per second
const FRAME: Duration = Duration::from_micros(16_667);
/// longest step the game sees, so it doesn't jump after a pause, in seconds
const MAX_DT: f32 = 0.1;
/// how many screen pixels each game pixel takes when the window opens, if nobody knows the screen
const SCALE: f32 = 4.0;
/// how much of the screen the window can take
const ROOM: f32 = 0.85;
/// size of the picture of the window, in pixels
const ICON: usize = 32;

/// what the game wants after each frame
#[derive(Clone, Copy, PartialEq)]
pub enum Next {
    Play,
    /// it is paused, and the mouse is free
    Wait,
    Leave,
}

struct App<F> {
    title: &'static str,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    frame: F,
    input: Input,
    captured: bool,
    /// the game wants the mouse, it doesn't while it is paused
    playing: bool,
    last_frame: Instant,
    next_frame: Instant,
    screen: Option<Surface<Rc<Window>, Rc<Window>>>,
}

/// open the window and call frame once per frame until it is closed or the game wants to leave
pub fn run(
    title: &'static str,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    frame: impl FnMut(&mut [u32], &Input, f32) -> Next,
) {
    let mut app = App {
        title,
        width,
        height,
        pixels,
        frame,
        input: Input::default(),
        captured: false,
        playing: true,
        last_frame: Instant::now(),
        next_frame: Instant::now(),
        screen: None,
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}

impl<F: FnMut(&mut [u32], &Input, f32) -> Next> App<F> {
    /// hide the mouse and keep it inside the window, or let it go
    fn capture(&mut self, on: bool) {
        let Some(screen) = &self.screen else { return };
        let window = screen.window();
        let result = if on {
            // not every system can lock the mouse in place
            window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            window.set_cursor_grab(CursorGrabMode::None)
        };
        if let Err(error) = result {
            eprintln!("could not change the mouse capture: {error}");
        }
        window.set_cursor_visible(!on);
        self.captured = on;
    }

    /// fill the whole screen, or go back to the window
    fn toggle_fullscreen(&self) {
        let Some(screen) = &self.screen else { return };
        let window = screen.window();
        window.set_fullscreen(match window.fullscreen() {
            Some(_) => None,
            None => Some(Fullscreen::Borderless(None)),
        });
    }

    fn draw(&mut self, event_loop: &ActiveEventLoop) {
        if self.screen.is_none() {
            return;
        }
        let dt = self.last_frame.elapsed().as_secs_f32().min(MAX_DT);
        self.last_frame = Instant::now();
        let next = (self.frame)(&mut self.pixels, &self.input, dt);
        if next == Next::Leave {
            return event_loop.exit();
        }
        let playing = next == Next::Play;
        self.input.mouse_x = 0.0;
        self.input.mouse_y = 0.0;
        self.input.pressed.clear();
        self.input.away = false;
        if playing != self.playing {
            self.playing = playing;
            self.capture(playing);
        }

        let Some(screen) = &mut self.screen else {
            return;
        };
        let size = screen.window().inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        screen.resize(w, h).unwrap();
        let mut buffer = screen.buffer_mut().unwrap();
        enlarge(
            &self.pixels,
            self.width,
            self.height,
            &mut buffer,
            size.width as usize,
            size.height as usize,
        );
        buffer.present().unwrap();
    }
}

impl<F: FnMut(&mut [u32], &Input, f32) -> Next> ApplicationHandler for App<F> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        let (w, h) = (self.width as f32, self.height as f32);
        let monitor = event_loop.primary_monitor();
        let monitor = monitor.or_else(|| event_loop.available_monitors().next());
        let screen = monitor.map(|monitor| monitor.size());
        let scale = screen.map_or(SCALE, |size| fit((w, h), (size.width, size.height)));
        let attributes = Window::default_attributes()
            .with_title(self.title)
            .with_window_icon(Icon::from_rgba(icon(), ICON as u32, ICON as u32).ok())
            .with_min_inner_size(PhysicalSize::new(w, h))
            .with_inner_size(PhysicalSize::new(w * scale, h * scale));
        let window = Rc::new(event_loop.create_window(attributes).unwrap());
        let context = Context::new(window.clone()).unwrap();
        self.screen = Some(Surface::new(&context, window).unwrap());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw(event_loop),
            WindowEvent::Focused(focused) => {
                // a key released outside the window would stay pressed forever
                self.input.keys.clear();
                self.input.away |= !focused && self.captured;
                self.capture(focused && self.playing);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } => self.capture(self.playing),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state.is_pressed() {
                        self.input.keys.insert(key);
                        // holding a key repeats it, that is not pressing it again
                        if !event.repeat {
                            self.input.pressed.insert(key);
                        }
                    } else {
                        self.input.keys.remove(&key);
                    }
                    if key == KeyCode::F11 && event.state.is_pressed() && !event.repeat {
                        self.toggle_fullscreen();
                    }
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.captured
        {
            self.input.mouse_x += delta.0 as f32;
            self.input.mouse_y += delta.1 as f32;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            self.next_frame = (self.next_frame + FRAME).max(now);
            if let Some(screen) = &self.screen {
                screen.window().request_redraw();
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}

/// how big the pixels are when the window opens. A whole number, so all of them are the same
fn fit((w, h): (f32, f32), (screen_w, screen_h): (u32, u32)) -> f32 {
    let most = (screen_w as f32 / w).min(screen_h as f32 / h);
    if most > 0.0 {
        (most * ROOM).floor().max(1.0)
    } else {
        SCALE
    }
}

/// copy the small image to the screen as big as it fits, with black bars around it
fn enlarge(
    pixels: &[u32],
    width: usize,
    height: usize,
    screen: &mut [u32],
    screen_w: usize,
    screen_h: usize,
) {
    let scale = (screen_w as f32 / width as f32).min(screen_h as f32 / height as f32);
    let view_w = ((width as f32 * scale) as usize).clamp(1, screen_w);
    let view_h = ((height as f32 * scale) as usize).clamp(1, screen_h);
    let left = (screen_w - view_w) / 2;
    let top = (screen_h - view_h) / 2;

    screen.fill(0);
    for y in 0..view_h {
        let start = (top + y) * screen_w + left;
        let row = y * height / view_h;
        if y > 0 && row == (y - 1) * height / view_h {
            // same game row as the line above, copying it is much faster
            screen.copy_within(start - screen_w..start - screen_w + view_w, start);
            continue;
        }
        for x in 0..view_w {
            screen[start + x] = pixels[row * width + x * width / view_w];
        }
    }
}

/// the moon with its eye open, four numbers for each pixel
fn icon() -> Vec<u8> {
    let middle = ICON as f32 / 2.0;
    let paint = |i: usize| {
        let x = (i % ICON) as f32 + 0.5 - middle;
        let y = (i / ICON) as f32 + 0.5 - middle;
        // the lids are two big circles
        let open = x.hypot(y.abs() + 9.0) < 14.5;
        let color: u32 = match x.hypot(y) {
            far if far > 14.5 => return [0; 4],
            far if open && far < 2.0 => 0x0010_0E14,
            far if open && far < 4.6 => 0x00B0_2C2C,
            _ if open => 0x00E8_E4D8,
            _ => 0x00C8_8A3A,
        };
        let [_, red, green, blue] = color.to_be_bytes();
        [red, green, blue, 255]
    };
    (0..ICON * ICON).flat_map(paint).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_fits_in_every_screen() {
        let scale = |w, h| fit((384.0, 216.0), (w, h));
        assert_eq!(scale(1366, 768), 3.0);
        assert_eq!(scale(1920, 1080), 4.0);
        assert_eq!(scale(3840, 2160), 8.0);
        assert_eq!((scale(320, 200), scale(0, 0)), (1.0, SCALE));
    }

    #[test]
    fn enlarge_repeats_pixels_and_adds_bars() {
        let mut screen = [9; 6 * 2];
        enlarge(&[1, 2], 2, 1, &mut screen, 6, 2);
        assert_eq!(screen, [0, 1, 1, 2, 2, 0, 0, 1, 1, 2, 2, 0]);
    }
}
