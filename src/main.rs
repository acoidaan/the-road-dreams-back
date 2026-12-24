// on windows the released game does not open a console behind it
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ambience;
mod audio;
mod barriers;
mod biome;
mod body;
mod camera;
mod car;
mod cast;
mod color;
mod crows;
mod dreams;
mod furniture;
mod game;
mod giants;
mod grass;
mod ground;
mod icon;
mod input;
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

use std::time::{SystemTime, UNIX_EPOCH};

const WIDTH: usize = 384;
const HEIGHT: usize = 216;

fn main() {
    // the same number always gives the same trip: cargo run -- 1234
    let seed = std::env::args()
        .nth(1)
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            now.map_or(1, |time| time.subsec_nanos() ^ time.as_secs() as u32)
        });
    println!("trip {seed}");

    cast::paint_everyone();
    let sound = synth::Shared::new(seed);
    let mut speakers = audio::Speakers::new(sound.clone());

    let mut game = game::Game::new(WIDTH, HEIGHT, seed, sound, dreams::load());
    game.settings = settings::load();
    let mut remembered = game.dreams().len();
    let mut settings = game.settings;
    // everything inside runs once per frame, dt is how long the last one took in seconds
    window::run(
        "the road dreams back",
        WIDTH,
        HEIGHT,
        vec![0; WIDTH * HEIGHT],
        move |pixels, input, dt| {
            game.frame(pixels, input, dt);
            speakers.check(dt);
            if game.dreams().len() != remembered {
                dreams::save(game.dreams(), remembered);
                remembered = game.dreams().len();
            }
            if game.settings != settings {
                settings = game.settings;
                settings::save(&settings);
            }
            game.next()
        },
    );
}
