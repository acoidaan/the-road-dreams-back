# Changes

## Next

### New

- A license: mods are welcome if they are free, and nobody can sell the game or share copies of it.

### Better

- The cradle stops when you hold it, and goes on when you look away.

## 0.1.6

### New

- What you have is a place where you can go from one thing to another, turn each one with the mouse and read it whole. What is missing only shows its shape and a hint. `Tab` opens it and closes it, and the dream waits.
- The music and the rest of the sounds have their own volume.
- A cradle in the woods. Someone is still rocking it.
- Brightness, inverted mouse and full screen in the settings.
- A new icon. On Linux, `the-road-dreams-back install` puts the game in the list of programs with it.

### Better

- The game remembers if it was in full screen.
- The menu and the settings don't draw more than 60 pictures a second.
- The controls have their own page.
- When you lose at the toll, he walks to your car, opens the door and gets in.

### Fixed

- The name of the shop didn't fit in the receipt in Spanish.

## 0.1.5

### New

- A speed test in the settings: a trip that nobody drives, always the same one, that measures how fast each land is drawn. The results are kept in `speed.txt`. It also starts with `the-road-dreams-back speed`.

### Better

- Drawing takes half the time or less, and a lot less on Windows, where starting threads for each picture was very slow. Now they are always the same ones.
- The game doesn't stop anymore the first time that you look at some people, some giants or the shelves of a shop.
- The pictures follow the screen, so turning the head is smoother. If a computer can't draw them all, it skips them regularly.
- The mouse is read just before each picture.
- Each side of the tape ends on its own after a while, and the music of the night comes back. The next time the other side plays.
- What people say is written a bit slower.
- The Spanish has been reviewed, with the words that are used in Spain.

### Fixed

- The arms of the scarecrows could be crossed, and the car went through all of them.
- The cars planted in the ground pushed you from too far.
- You could get in the car from far away.
- The tree and the bed were pushed from too far, and they ended far away from the road. Now they stay next to it.

## 0.1.4

### New

- The game starts in the bus stop, with a menu: continue, new game, options, language and leave. The stop changes with how the last dream ended and with what you remember.
- Everything can be read in Spanish, also the signs. The language is in the menu and in the settings.
- What you remember, what you carry and what you have answered are kept when you close the game.
- The shops sell Munchitos, Ambrosías Tirma and Clipper.
- The second gas station is a HiperDino.

### Better

- The car is drawn at the same time as the rest, and the light is shared better between the cores.
- While the dream waits in the settings, nothing is drawn again until something changes.

## 0.1.3

### Fixed

- The ending of the water was impossible in most of the trips, because there was no pier. Now there is always one.
- Trees grew through what is next to the road.
- The lamps over the dinner and the beds were eleven meters up in the sky.
- Wires, ropes, chains and reeds were drawn as dashed lines.
- Some poles hid what is behind them.
- The testing menu could erase the endings that were saved.
- The cold and the flowers cut what you were reading.
- On Windows, the sound left for good when you connected or disconnected some headphones.
- One broken letter in the saved file was enough to lose all the endings.
- `A` and `D` at the same time turned the car to the left.
- A debug build stopped with an error when driving backwards.

### New

- `Esc` can also close the game.
- The game waits if you go to another window.
- A question stays on the screen until you answer it.
- The hint of `Tab` leaves after half a minute.
- The window opens with a size that fits in the screen. It has an icon, and so does the program on Windows.
- Each frame takes around half the time between the trees: only the ones in front of you are drawn, the far ones are simpler, and other threads draw them at the same time as the rest.
