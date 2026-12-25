// on windows the released game does not open a console behind it
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ambience;
mod around;
mod audio;
mod barriers;
mod biome;
mod body;
mod camera;
mod car;
mod cast;
mod color;
mod crew;
mod crows;
mod dreams;
mod furniture;
mod game;
mod giants;
mod grass;
mod ground;
mod icon;
mod input;
mod labels;
#[cfg(target_os = "linux")]
mod launcher;
mod light;
mod matches;
mod mood;
mod music;
mod oddities;
mod oncoming;
mod palette;
mod parts;
mod people;
mod places;
mod player;
mod poles;
mod posts;
mod random;
mod road;
mod scarecrows;
mod settings;
mod shapes;
mod sights;
mod sky;
mod snacks;
mod spanish;
mod sprite;
mod story;
mod surface;
mod synth;
mod television;
mod text;
mod trees;
mod triangles;
mod vec3;
mod walls;
mod weather;
mod window;

use game::speed::Test;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use winit::keyboard::KeyCode;

const WIDTH: usize = 384;
const HEIGHT: usize = 216;

fn main() {
    let asked = std::env::args().nth(1);
    #[cfg(target_os = "linux")]
    if asked.as_deref() == Some("install") {
        match launcher::install() {
            Ok(file) => println!(
                "the game is in the list of programs now: {}",
                file.display()
            ),
            Err(error) => eprintln!("it couldn't be done: {error}"),
        }
        return;
    }
    let alone = asked.as_deref() == Some("speed");
    // the same number always gives the same trip: cargo run -- 1234
    let seed = asked
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            now.map_or(1, |time| time.subsec_nanos() ^ time.as_secs() as u32)
        });
    println!("trip {seed}");

    // painting takes a moment, so it is done before anyone has to be seen. One after another,
    // the other cores have to draw
    std::thread::spawn(|| {
        cast::paint_everyone();
        snacks::print_everything();
    });
    let sound = synth::Shared::new(seed);
    let mut speakers = audio::Speakers::new(sound.clone());

    let mut settings = settings::load();
    // the signs are written when the world is built
    spanish::choose(settings.spanish);
    let mut game = game::Game::new(WIDTH, HEIGHT, seed, sound.clone(), dreams::load());
    game.settings = settings;
    let mut kept = dreams::load_kept();
    game.bring_back(kept.clone());
    game.wait_at_the_stop();
    let mut test = alone.then(|| Test::new(sound.clone(), settings, true));
    let mut remembered = game.dreams().len();
    let full = Rc::new(Cell::new(settings.full));
    // everything inside runs once per frame, dt is how long the last one took in seconds
    window::run(
        "the road dreams back",
        WIDTH,
        HEIGHT,
        vec![0; WIDTH * HEIGHT],
        full.clone(),
        move |pixels, input, dt| {
            if input.was_pressed(KeyCode::F11) {
                game.settings.full = !game.settings.full;
                full.set(game.settings.full);
            }
            if let Some(running) = &mut test {
                speakers.check(dt);
                if let Some(next) = running.frame(pixels, input, dt) {
                    return next;
                }
                test = None;
                game.after_test(pixels);
                return game.next();
            }
            game.frame(pixels, input, dt);
            speakers.check(dt);
            if game.has_forgotten() {
                dreams::forget();
                remembered = 0;
            }
            if game.kept() != kept {
                kept = game.kept();
                dreams::save_kept(&kept);
            }
            if game.dreams().len() != remembered {
                dreams::save(game.dreams(), remembered);
                remembered = game.dreams().len();
            }
            if game.settings != settings {
                settings = game.settings;
                full.set(settings.full);
                settings::save(&settings);
            }
            if game.wants_test() {
                test = Some(Test::new(sound.clone(), settings, false));
            }
            game.next()
        },
    );
}
