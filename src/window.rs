use crate::crew;
use crate::icon::{ICON, icon};
use crate::input::Input;
use softbuffer::{Context, Surface};
use std::cell::Cell;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId};

/// how many times a second the screen changes, if nobody knows
const HERTZ: f32 = 60.0;
/// the game doesn't go faster than this, nobody would notice, nor slower to wait for the screen
const FASTEST: f32 = 165.0;
const SLOWEST: f32 = 45.0;
/// part of the time between two pictures that the work can take before one is skipped
const FULL: f32 = 0.92;
/// the wait ends this long before the screen changes, the rest is waited with the screen
const EARLY: Duration = Duration::from_millis(2);
/// longest step the game sees, so it doesn't jump after a pause, in seconds
const MAX_DT: f32 = 0.1;
/// how many screen pixels each game pixel takes when the window opens, if nobody knows the screen
const SCALE: f32 = 4.0;
/// how much of the screen the window can take
const ROOM: f32 = 0.85;
/// rows of the game that a core makes bigger each time
const ROWS: usize = 27;

/// what the game wants after each frame
#[derive(Clone, Copy, PartialEq)]
pub enum Next {
    Play,
    /// the same, without waiting for the screen
    Race,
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
    /// the game wants the whole screen, and if it already has it
    full: Rc<Cell<bool>>,
    is_full: bool,
    last_frame: Instant,
    next_frame: Instant,
    pace: Pace,
    screen: Option<Surface<Rc<Window>, Rc<Window>>>,
}

/// open the window and call frame once per frame until it is closed or the game wants to leave.
/// full says if it fills the whole screen, frame can change it
pub fn run(
    title: &'static str,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    full: Rc<Cell<bool>>,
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
        is_full: full.get(),
        full,
        last_frame: Instant::now(),
        next_frame: Instant::now(),
        pace: Pace::new(HERTZ),
        screen: None,
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}

/// when each picture has to come. If they don't come as regularly as the screen changes, turning
/// the head looks slow even with a lot of them
struct Pace {
    /// time between two changes of the screen, in seconds
    screen: f32,
    /// the game draws one picture for this many of them, 0 is as fast as it can
    turns: u32,
    /// what a picture takes lately, in seconds
    work: f32,
}

impl Pace {
    fn new(hertz: f32) -> Pace {
        let mut pace = Pace {
            screen: 1.0 / hertz,
            turns: 1,
            work: 0.0,
        };
        pace.learn(0.0);
        pace
    }

    /// a picture took this long, the slow ones are remembered for a while
    fn learn(&mut self, work: f32) {
        self.work = work.max(self.work + (work - self.work) * 0.02);
        let least = (1.0 / FASTEST / self.screen).ceil().max(1.0) as u32;
        let most = (1.0 / SLOWEST / self.screen) as u32;
        let fits = |turns: &u32| {
            // going back to a faster one needs more room, or it would be changing all the time
            let room = if *turns < self.turns { 0.8 } else { 1.0 };
            self.work < *turns as f32 * self.screen * FULL * room
        };
        self.turns = (least..=most.max(least)).find(fits).unwrap_or(0);
    }

    /// time between two pictures
    fn frame(&self) -> Duration {
        Duration::from_secs_f32(self.screen * self.turns as f32)
    }
}

/// wait until the screen changes, a clock on its own always ends drifting away from it.
/// If the system can't tell, the clock is still good
#[cfg(windows)]
fn wait_for_screen(clock: Duration) {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmFlush() -> i32;
    }
    // SAFETY: it has no arguments, and it can be called from any thread at any moment
    if unsafe { DwmFlush() } < 0 {
        std::thread::sleep(clock);
    }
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
    fn fill_screen(&mut self) {
        let wanted = self.full.get();
        if let Some(screen) = self.screen.as_ref().filter(|_| wanted != self.is_full) {
            self.is_full = wanted;
            screen.window().set_fullscreen(fullscreen(wanted));
        }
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
        self.fill_screen();
        let playing = next != Next::Wait;
        self.input.took.draw = self.last_frame.elapsed().as_secs_f32();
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
        let work = self.last_frame.elapsed().as_secs_f32();
        let took = &mut self.input.took;
        (took.show, took.window) = (work - took.draw, (size.width, size.height));
        self.pace.learn(work);
        let wait = match next {
            Next::Race => Duration::ZERO,
            // nothing moves fast in a menu
            Next::Wait => self.pace.frame().max(Duration::from_secs_f32(1.0 / HERTZ)),
            _ => self.pace.frame(),
        };
        self.next_frame = self.last_frame + wait;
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
        let hertz = monitor
            .as_ref()
            .and_then(|monitor| monitor.refresh_rate_millihertz());
        self.pace = Pace::new(hertz.map_or(HERTZ, |rate| (rate as f32 / 1000.0).max(HERTZ / 2.0)));
        let screen = monitor.map(|monitor| monitor.size());
        let scale = screen.map_or(SCALE, |size| fit((w, h), (size.width, size.height)));
        let attributes = Window::default_attributes()
            .with_title(self.title)
            .with_fullscreen(fullscreen(self.is_full))
            .with_window_icon(Icon::from_rgba(icon(), ICON as u32, ICON as u32).ok())
            .with_min_inner_size(PhysicalSize::new(w, h))
            .with_inner_size(PhysicalSize::new(w * scale, h * scale));
        #[cfg(target_os = "linux")]
        let attributes = {
            // it is the same name for wayland and for x11
            use winit::platform::wayland::WindowAttributesExtWayland;
            attributes.with_name(crate::launcher::NAME, crate::launcher::NAME)
        };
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
        // the system knows better when the screen changes, if the wait ends a bit before
        let early = if cfg!(windows) { EARLY } else { Duration::ZERO };
        let now = Instant::now();
        if now + early >= self.next_frame {
            #[cfg(windows)]
            if now < self.next_frame {
                wait_for_screen(self.next_frame - now);
            }
            // if the picture never comes, because the window is hidden, it asks again later
            self.next_frame = now + self.pace.frame().max(EARLY);
            if let Some(screen) = &self.screen {
                // what the mouse has done until now arrives before this
                screen.window().request_redraw();
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame - early));
    }
}

fn fullscreen(on: bool) -> Option<Fullscreen> {
    on.then_some(Fullscreen::Borderless(None))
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

    // where each pixel starts on the screen, and where the last one ends
    let start = |i: usize, count: usize, view: usize| (i * view).div_ceil(count);
    let columns: Vec<usize> = (0..=width).map(|x| start(x, width, view_w)).collect();
    let (above, rest) = screen.split_at_mut(top * screen_w);
    let (view, below) = rest.split_at_mut(view_h * screen_w);
    above.fill(0);
    below.fill(0);

    // each core takes some rows of the game, with all the lines of the screen that they fill
    let mut parts = Vec::new();
    let mut view = view;
    for first in (0..height).step_by(ROWS) {
        let last = (first + ROWS).min(height);
        let lines = start(last, height, view_h) - start(first, height, view_h);
        let (part, others) = std::mem::take(&mut view).split_at_mut(lines * screen_w);
        parts.push(Mutex::new((first..last, part)));
        view = others;
    }
    crew::share(parts.len(), &|i| {
        let (rows, part) = &mut *parts[i].lock().unwrap();
        let begin = start(rows.start, height, view_h);
        for y in rows.clone() {
            let from = (start(y, height, view_h) - begin) * screen_w;
            let to = (start(y + 1, height, view_h) - begin) * screen_w;
            if from == to {
                continue;
            }
            let line = &mut part[from..from + screen_w];
            line[..left].fill(0);
            line[left + view_w..].fill(0);
            for (x, &pixel) in pixels[y * width..][..width].iter().enumerate() {
                line[left + columns[x]..left + columns[x + 1]].fill(pixel);
            }
            // the other lines of the same row are the same
            for line in (from + screen_w..to).step_by(screen_w) {
                part.copy_within(from..from + screen_w, line);
            }
        }
    });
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
        // sizes that are not a multiple, each one has its pixel and the rest is black
        let small: Vec<u32> = (1..=384 * 216).collect();
        for (w, h) in [
            (1366, 768),
            (1000, 900),
            (384, 216),
            (200, 100),
            (2560, 1080),
        ] {
            let mut screen = vec![9; w * h];
            enlarge(&small, 384, 216, &mut screen, w, h);
            let scale = (w as f32 / 384.0).min(h as f32 / 216.0);
            let view = ((384.0 * scale) as usize, (216.0 * scale) as usize);
            let (left, top) = ((w - view.0) / 2, (h - view.1) / 2);
            for (i, &pixel) in screen.iter().enumerate() {
                let (x, y) = ((i % w).wrapping_sub(left), (i / w).wrapping_sub(top));
                let wanted = if x < view.0 && y < view.1 {
                    small[y * 216 / view.1 * 384 + x * 384 / view.0]
                } else {
                    0
                };
                assert_eq!(pixel, wanted, "{i} of {w} x {h}");
            }
        }
    }

    #[test]
    fn the_pictures_follow_the_screen() {
        let turns = |hertz: f32, work: f32| {
            let mut pace = Pace::new(hertz);
            (0..600).for_each(|_| pace.learn(work));
            pace.turns
        };
        assert_eq!((turns(60.0, 0.004), turns(60.0, 0.014)), (1, 1));
        // half of the pictures would be worse than some of them late
        assert_eq!(turns(60.0, 0.017), 0);
        assert_eq!((turns(144.0, 0.004), turns(144.0, 0.009)), (1, 2));
        assert_eq!((turns(240.0, 0.001), turns(500.0, 0.001)), (2, 4));
        // one slow picture is forgotten after a while
        let mut pace = Pace::new(60.0);
        pace.learn(0.05);
        assert_eq!(pace.turns, 0);
        (0..200).for_each(|_| pace.learn(0.005));
        assert_eq!(pace.turns, 1);
    }
}
