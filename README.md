# The Road Dreams Back

![Driving at night under a red sky, the moon has an eye and it is open](docs/screenshot.png)

You wake up at night in a place you don't know. There is a car, and a road that never ends. At first, everything looks almost normal.

Then there is a tree that shouldn't have that shape. Someone standing still by the roadside, gone by the time you get there. An empty gas station you swear you have already passed, except something about it has changed.

The further you go, the less it all adds up.

## The idea

- **An endless road**, generated as you drive.
- **Places along the way** where you leave the car and explore on foot.
- **Broken cars** with pieces that you can take and put in yours, like a radar.
- **Seven lands**, each with its own colours, sights and way of keeping you tense.
- **Landscape and music born from the same seed**, each shaping the other.
- **A story in ten chapters**, with someone who asks you questions from the back seat.
- **A hidden strangeness** that grows with distance and slowly warps shapes, colours, the road and the sound.
- **Low-resolution visuals**, with few colours, dense fog and silhouettes that are far too big.

No traffic, no mission list. The story is told by the places you find, and it can end in twelve ways. Each ending changes the next dream: the car you wake up next to, what hangs from its mirror, and who is waiting for you.

| | |
|---|---|
| ![A gas station with nobody inside, under a sky with an eye](docs/gas-station.png) | ![A man with a hat waits at a table with candles](docs/matches.png) |
| ![Giant hands come out of the red ground, and a woman as tall as a tower holds a street lamp](docs/giants.png) | ![An old motel next to the water](docs/motel.png) |
| ![The same gas station, but now it is under the snow](docs/snow.png) | ![Flowers open at night next to the road, and the moon looks at them](docs/flowers.png) |

## Progress

The whole trip can be played from the beginning to any of its endings, in around fifteen minutes. It is written in Rust, without a game engine: every pixel and every sound comes out of the code, there are no image or audio files.

- [x] Initial skeleton
- [x] Driving and walking
- [x] Procedural world
- [x] Props and decoration
- [x] Atmosphere and strangeness
- [x] Places to explore
- [x] Procedural music
- [x] Story and endings
- [ ] Polish and testing with players *(in progress)*

How it is made inside: [docs/how-it-works.md](docs/how-it-works.md).

## Running it

The easy way is to download it: [Releases](https://github.com/acoidaan/the-road-dreams-back/releases/latest) has a version for Linux and another for Windows, there is nothing to install.

On Linux, run it once as `./the-road-dreams-back install` to have it in the list of programs, with its icon. If you move the file later, do it again.

To build it yourself, with [Rust](https://www.rust-lang.org) installed:

```sh
cargo run --release
```

Every trip is different. The game prints its number when it starts, and `cargo run --release -- 1234` repeats the trip 1234.

The endings you have reached are kept in `~/.local/share/the-road-dreams-back/dreams.txt`, or in `%APPDATA%\the-road-dreams-back\dreams.txt` on Windows. What you remember is next to it, in `memory.txt`. Delete both files, or choose new game, to dream for the first time again. The settings are there too, in `settings.txt`.

To know how fast it goes in a computer, choose the speed test in the settings, or run `cargo run --release -- speed`. It takes less than a minute, and the results are added to `speed.txt`, in the same folder.

| System | What it needs before |
|---|---|
| Ubuntu, Debian | `sudo apt install build-essential pkg-config libasound2-dev` |
| Arch | `sudo pacman -S base-devel alsa-lib` |
| Windows | the C++ build tools of Visual Studio, the Rust installer offers them |

It is played and tested on Linux. The version for Windows has only been opened with Wine, so tell me if something fails there.

| | On foot | In the car |
|---|---|---|
| Mouse | look around | look around |
| `W` `A` `S` `D` | walk | accelerate, brake (then reverse) and steer |
| Left `Shift` | run | |
| `Space` | jump | |
| `E` | use what you are looking at, or get in the car | get out, when almost stopped |
| `E`, held | push something heavy out of the road | |
| `E`, looking at the radio | | change the station, or play the tape once you have it |
| `Tab` | what you have found, to look at it and read it, and hints for the rest | same |
| `1` `2` | answer a question | same |
| `F1` | testing menu: go anywhere, make anything happen | same |
| `F11` | full screen, the next time it starts the same way | same |
| `Esc` | settings: volume of the music and of the rest, brightness, mouse, full screen, language, a speed test, the controls and leaving, the game waits | same |

## License

The code is here to be read, but it is not open source. You can play, change the game for yourself, and share mods if they are free. You can't sell anything made with it, share copies of the game, or use its parts in something else. The complete text is in [LICENSE](LICENSE).

## Inspirations

Eternal Angler, After the Tone, Mik, Thalassomania and Buckshot Roulette.
