# How it works

Everything lives in `src/`, one idea per file. A good order to read it:

| Files | What they do |
|---|---|
| `main.rs`, `window.rs`, `icon.rs`, `input.rs` | open the window with its icon, read the keys and the mouse, call `Game::frame` as many times per second as the screen changes, between 45 and 165 |
| `launcher.rs` | puts the game in the list of programs of Linux |
| `dreams.rs`, `settings.rs` | the endings of other days, what you keep between dreams and what the player prefers, saved in small text files |
| `game.rs` | joins all the pieces: moves everything, checks what can be used, draws in order. `game/scenes.rs` has the moments you don't control, `game/alone.rs` what the road does so you stay close to the car, `game/radio.rs` the radio and the counter, `game/news.rs` what the radio tells about you, `game/pocket.rs` what you carry, `game/stop.rs` the menu, that is the bus stop where every dream starts, `game/pause.rs` the settings and the controls, `game/yourself.rs` your body, `game/debug.rs` the testing menu, `game/speed.rs` the speed test, and `game/tests.rs` a bot that plays |
| `vec3.rs`, `camera.rs` | points and directions, and turning them |
| `triangles.rs`, `shapes.rs`, `surface.rs` | the renderer: triangles with depth, the shapes made of them, and textures like brick or bark |
| `crew.rs`, `around.rs` | the threads that share the work, and a memory of what is around you, so each square is only asked once |
| `sprite.rs`, `cast.rs`, `giants.rs` | flat drawings painted by code, and everyone who is drawn that way |
| `labels.rs`, `snacks.rs` | the packets of the shops, painted by code like a real print, and the bodies that go behind |
| `light.rs`, `mood.rs`, `color.rs`, `palette.rs`, `sky.rs` | lamps, fog, colors of each part of the trip, dithering, clouds and the moon |
| `random.rs`, `road.rs`, `ground.rs` | the seed, where the road goes, the shape and the color of the land |
| `biome.rs` | the seven lands and where each one starts |
| `trees.rs`, `grass.rs`, `posts.rs`, `poles.rs`, `sights.rs`, `oddities.rs` | what is around the road |
| `people.rs`, `scarecrows.rs`, `crows.rs`, `oncoming.rs` | what is around the road and moves when it wants |
| `barriers.rs` | what blocks the road until you move it |
| `places.rs`, `furniture.rs`, `television.rs`, `walls.rs` | places to stop, what is inside, what can be used and what can't be crossed |
| `player.rs`, `car.rs`, `body.rs` | the two ways to move, and the arms and legs you see |
| `parts.rs` | the pieces that go from a broken car to yours |
| `story.rs`, `matches.rs`, `text.rs` | memories, endings, the game at the toll, and the letters |
| `spanish.rs` | what each text says in Spanish. The code is written in English and `said` translates it at the last moment, when it is drawn or built. A test finds the texts that are missing |
| `music.rs` | the composer: which notes come next |
| `ambience.rs` | what sounds all the time in each land |
| `synth.rs`, `audio.rs` | instruments, engine, steps and noises, and the thread that plays them |

## The road is not stored anywhere

`hash(index)` gives the same number for the same index and the same seed. The road is cut into stretches of 130 meters, and the hash of each end says how far it goes to the side and how high it is. In between, a curve with no slope and no bend at its ends joins both values.

Trees, posts and people work the same way: their number says if they exist, where and how they are. Nothing has to be saved, and turning around shows what was there before. Only places and sights are built when they get close and dropped when they are far, because they have many pieces.

Chance alone would leave most of the trips without a pier, so the marsh always has one, and its ending is always possible. Trees and grass ask the sights where they can't grow.

## Drawing a frame

1. Everything becomes triangles. Each pixel keeps a color, what it is made of, and how close it is, so the order doesn't matter. That is why the trees and the car can be drawn by three more threads, each one on its own screen, and joined at the end.
2. `resolve` goes over the pixels once. From the closeness it gets back the point of the world, and there it adds the ground texture, the lamps and the fog.
3. The palette chooses one of 26 colors, and close to a shop there are 17 more for the brands. Dithering pushes neighbouring pixels in different directions to imitate the colors in between.

The window opens with the biggest whole number of screen pixels for each pixel of the game that fits. If it loses the focus, the game waits in the settings.

People are drawings that always face you, painted once with ovals, lines and folds. The painting happens in another thread when the game starts.

What is sold in the shops is painted the same way, but much bigger, with thick strokes for the letters and a height for the folds of the plastic. Each drawing keeps copies of half its size, and the one that fits its distance is used, so the letters don't shake.

The mirror is a second, tiny screen looking backwards. Each pixel of the glass bounces the ray and looks up its color there.

## Strangeness

`strangeness(z)` goes from 0 to 1 in 4.4 kilometers. It never appears on the screen, but almost everything reads it: the colors, the kind and the size of the trees, how many people there are and where, the missing posts, the lines of the road, how the land bends, the moon, the scale and the tuning of the music.

## Lands

| Land | Starts at | Behind it |
|---|---|---|
| Woods | 0 m | strings, and wood that creaks |
| Fields | 780 m | reeds without air, and insects that suddenly stop |
| Marsh | 1265 m, after the fallen tree | a choir under the water |
| Frost | 1760 m | wind, and ice that cracks |
| Wires | 2360 m, after the bed | electricity |
| Bloom | 3390 m, after the door | flowers that breathe, and a bee |
| Ash | 3900 m | something that falls and never arrives |

After 4420 meters they come back without any order. Two lands mix during 56 meters, also in the sound. What falls from the sky, or goes up to it, is in `weather.rs`.

## Music and landscape

- The seed chooses the lowest note of the trip, and each land has its own scale, rhythm, instruments and background.
- The background follows one idea: the tension grows for about a minute and leaves at once. The silence after it is part of the music.
- Only some of the posts have a note. The rest are only air.
- The height of the road opens and closes the sound.
- The music answers: its slow beat moves the lamps and the light around the moon.
- Each thing you remember adds a note to the song of the tape.

The engine is a row of small explosions that go through three filters, the pipe. It has four gears, and the speed chooses which one. A step is made of hundreds of little grains that move under the shoe, more or less sharp depending on the ground.

The audio thread never waits and never asks for memory. The game and the synthesizer share only atomic numbers, and events go through a small ring of them.

## Places and endings

There is a place every 520 meters.

| Place | What is there |
|---|---|
| 0 | the shelter where you wake up |
| 1 | gas station: the tape |
| 2 | phone: the voice |
| 3 | motel: the photograph |
| 4 | the same gas station: the receipt |
| 5 | toll: your name, if you win |
| 6 | house: the drawing |
| 7 | the same gas station again |
| 8 | the crash |
| further | the last ones repeat forever |

| Ending | How |
|---|---|
| Awake | reach the crash with the six memories, look at the driver, and stay awake on the real road |
| The next one | do it without all of them |
| The chair | lose at the toll |
| The field | walk away from the road |
| Backwards | drive the wrong way to the shelter, and wake up whoever is there |
| The bed | push the bed out of the road, and lie down |
| The red car | drive the red car to the end without the six memories |
| Left behind | leave the car alone for too long where someone wants it |
| The cold | stand still in the snow |
| The garden | fall asleep four times between the flowers |
| The empty seat | lie to the four questions from the back seat. Silence is not a lie |
| The water | look at the water three times from the end of a pier |

## The story

Each place is a chapter. What ties them together is in `game/tale.rs` and `game/night.rs`.

- **Questions**: the voice on the phone, and later someone on the back seat, ask you things. The answers are `1` and `2`, or silence. The second one is always the truth, and who has heard it wakes you up once in the last chapter.
- **The back seat**: after the motel someone gets in your car. They can only be seen in the mirror.
- **The motel**: the room is locked, and the key is behind another door. Once you have the photograph, the door closes.
- **The tape**: while it plays, someone talks between the songs. Each side says different things.
- **The news**: the radio tells your accident before it happens. In the next dreams it tells the last ending, and each memory makes it correct something. With the six it tells you where to go. `game/news.rs` has all of it, and also the line of the ending screen that points to an ending you haven't dreamed and can reach now.
- **The last chapter**: a real road at 4:02, far behind the start of the trip, where nothing is strange. The eyes close and `E` opens them. The more they close, the more the dream comes back. If they close completely, you go back a bit. It ends when you stop the car in time and look behind you.

## One dream after another

The last ending decides how the next dream is. `Car::new`, `Place::new` and `Scarecrows` receive it.

| After | Car | On the mirror | What changes |
|---|---|---|---|
| nothing | grey | a pine tree | |
| Awake | white | a small sun | the poster of the shelter says that you were found |
| The next one | red | an eye | the car of the tree is not there, you are driving it |
| The chair | black | a box of matches | at the toll, you are the one waiting |
| The field | the color of wheat | a straw doll | some scarecrows have your face |
| Backwards | grey | a key | someone sleeps in the shelter |
| The bed | blue | a moon | the bed of the road is not empty |
| The red car | grey | a small broken car | there are flowers next to the tree |
| Left behind | green | a hand with the thumb up | the pieces you had put in the car are gone |
| The cold | pale blue | a snowman | someone stands next to the shelter |
| The garden | pink | a dry flower | the flowers have reached the shelter |
| The empty seat | purple | a small shoe | there is a toy car on the bench |
| The water | dark teal | a silver fish | the floor of the shelter is wet |

Memories, answers and pieces stay from one dream to the next until you wake up, also if you close the game: `memory.txt` is written again each time that they change. The endings are saved as soon as they happen, each one is added to the end of `dreams.txt`. The point of the trip is not saved. After each memory, a line at the bottom says for half a minute that `Tab` shows them, until you use it once. The list keeps the last picture of the dream behind it, so while it is open only the chosen thing is drawn, on a small screen of its own.

## Anomalies

What waits next to the road is in `sights.rs`, and most of the models in `oddities.rs`. Each land has its own list, and the number of each point of the road chooses one.

Most of what moves in them only depends on the time. That is why the cradle stops when you hold it: it is drawn with the time when you did, until you look away.

![Every anomaly with its name](anomalies.png)

## Pieces for the car

| Piece | Where | What it does |
|---|---|---|
| Screwdriver | on the window of the first gas station | the others can't be taken without it |
| Radar | a broken car, at 1365 m | shows what is around, and later something that isn't |
| Fog lamps | a broken car, at 2925 m | the headlights reach further |

They are put in your car the next time you sit in it. In the next dream the car is another one, so they are in your pocket again.

## Nobody leaves the road

- Close to groups of people and giants the door doesn't open, and on foot your legs walk back.
- Far from the car you start to miss it. If you keep walking along the road, you close your eyes and you are next to it again.
- The snow is slippery: the car takes longer to stop and goes to the outside of the curves.
- The flowers close your eyes. `E` opens them, and if you don't, you are a bit further back.
- You can't walk on the water. The boards of a pier are the only way over it.
- What closes the road closes it for your legs too: you pass with the car or you don't pass.
- Walking away from the road is an ending. The car can't go that far, it goes back to the road.

## The testing menu

`F1` opens it at any moment. The arrows move, left and right jump between groups, and `Enter` does it. It goes to every place, land and anomaly, gives and takes memories and pieces, and starts any ending or the dream after it. It is in `game/debug.rs`, and a test chooses all of its lines.

## The game at the toll

He says how many matches will light and how many won't, but not in which order. Strike one in front of his face or in front of yours. A lit match takes a candle from that face. If yours doesn't light, you strike again. Once per box you can shake the next match and listen. He only knows the same counts as you.

## Checking it

`cargo test` includes a bot that plays complete trips and reaches every ending. Some more tests help to see and hear changes without playing, their results go to `target/photos`:

```sh
cargo test --release photos -- --ignored
cargo test --release recording -- --ignored
cargo test --release scenes -- --ignored
cargo test --release giants -- --ignored
cargo test --release songs -- --ignored
cargo test --release engine -- --ignored
cargo test --release steps -- --ignored
cargo test --release oddities -- --ignored
cargo test --release details -- --ignored
cargo test --release yourself -- --ignored
```
