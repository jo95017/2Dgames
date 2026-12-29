# Retro 2D games

## Overview

A set of retro-style 2D games in Rust with modern graphics, for macOS and Raspberry
Pi 5. They are native programs, not browser games.

| Game | Status |
|------|--------|
| **Storm Petrel**: fly a jump jet from a carrier through a hostile island chain and back | Released |
| **Word Rocket**: guess the word, letter by letter, to build a rocket and launch it | Built, not yet released |

The design briefs are in [docs/plans/](docs/plans/).

A game's rules (such as `src/storm_petrel/`) are kept apart from its drawing, sound and keys
(`src/petrel_view/`). `src/shared/` serves every game: `run.rs` is the window's
loop, and `arcade.rs` is the title, scores, pause and endings around a new game.

## Setup

### Raspberry Pi 5

There is nothing to build. In a terminal on the 64-bit Raspberry Pi OS desktop:

```sh
wget -O storm-petrel-pi5.tar.gz https://github.com/jo95017/2Dgames/releases/latest/download/storm-petrel-pi5.tar.gz
tar xf storm-petrel-pi5.tar.gz
./storm-petrel/install.sh
```

That installs the game in `/opt/storm-petrel`, which may need your password, and adds it to
the applications menu and the desktop. The game starts full screen. To update, run the same three commands
again. High scores are kept elsewhere and survive.

### From source

Install [Rust](https://rustup.rs). On Raspberry Pi OS, also install:

```sh
sudo apt install build-essential pkg-config libasound2-dev
```

The game draws at 1920x1080, which a Raspberry Pi 5 keeps at a steady 60 frames a second. If
it runs slowly on another computer, try `--render-scale 1`, which draws at 1280x720.

## Usage

```sh
cargo run --release --bin storm-petrel
cargo run --release --bin storm-petrel -- --help
```

### Storm Petrel

Lift off from the *Fulmar*, cross the Cinder Isles, destroy the three fuel domes in Tarn
Harbour, and land back on the ship beyond the storm.

| Key | Action |
|-----|--------|
| Right and left arrows, or D and A | Faster and slower. The speed you set is kept |
| Up and down arrows, or W and S | Climb and dive |
| Space | Cannon |
| B or Shift | Bomb. The cross shows where one dropped now would go off |
| E, held | Eject: loses the aircraft, saves the pilot, and carries on close by |
| P or Esc | Pause |
| M | Mute |
| F11 | Full screen |

- **Bombsight:** the cross turns red when a bomb dropped now would hit something, and
  brackets frame everything it would damage. It allows for targets that move.
- **Fuel:** the notch on the gauge is what getting home will burn at your present throttle,
  so it slides up as you go faster. If it passes your fuel it turns red and the gauge reads
  TOO FAST. The green band on the throttle is the thriftiest cruise. Skill 1 burns about a
  third less fuel.
- **Weapons:** at skills 1 and 2, rounds and bombs never run out and the cannon never
  overheats. From skill 3 each aircraft carries 400 rounds and 40 bombs, and the cannon
  overheats if you hold the trigger too long.
- **Radar:** missiles are fired only when radar can see you. Fly low, or behind a peak, and
  the height gauge reads HIDDEN.
- **Missiles:** each is aimed once, at where you are heading, and then flies straight.
  Change course to dodge it.
- **Radar masts:** each one left standing brings fighters sooner.
- **Fighters and helicopters:** they come from ahead, hold their course and fly past.
  Nothing chases you, and nothing fires at you once you have passed it.
- **Points:** targets that fire back are worth 300 or more, and harmless ones 150 or less.
  The three fuel domes are worth 1500 each.
- **Runs:** kills close together multiply the points. Near misses keep a run going.
- **Landing:** slow right down over the deck, which then holds you level with the ship, and
  tap down. Both landing gauges must be green.

High scores are kept in `~/Library/Application Support/storm-petrel/` on macOS, and in
`$XDG_DATA_HOME/storm-petrel/` or `~/.local/share/storm-petrel/` on Linux.

### Word Rocket

Guess a hidden word to launch a rocket to the next world, eight times over. Each right letter
adds to the rocket, and each wrong one takes one from the countdown. If it runs out the launch
is rained off, and one of a few spare launches is used.

| Key | Action |
|-----|--------|
| A to Z | Guess that letter |
| Arrows, then Space or Enter | Choose a letter from the board and guess it |
| Mouse | Point and click |
| Esc | Pause |
| M | Mute, in the menus |
| F11 | Full screen |

At skill 1 the words have three or four letters, a picture and their first letter given.
Skill 5 has long words, a five-step countdown and only the kind of word as a clue. The words
are in `src/word_rocket/words.rs`.

### Checking pictures and speed

To check a picture without watching the window, save frames at chosen game times:

```sh
cargo run --release --bin storm-petrel -- --autopilot --mute --capture shot.png --at 5,30
cargo run --release --bin storm-petrel -- --mute --screen debrief --capture end.png --at 5
```

`--screen` takes `title`, `scores`, `mission`, `pause`, `debrief` or `gameover`. The last
two play a whole game first, to have a real result to show. High scores are not saved in a
run with `--autopilot`, `--capture` or `--screen`.

`--stats` prints the frames a second, the CPU time and the number of draw batches when the
game closes. The frame rate means nothing with `--capture`, which races ahead. On a
Raspberry Pi:

```sh
/opt/storm-petrel/storm-petrel --fullscreen --stats
```

### Making a release

Each game has its own releases. Pushing a tag made of its name and a version, such as
`storm-petrel-v0.2.0`, makes GitHub build that game's Raspberry Pi package, play it on clean
Debian Bookworm and Trixie systems, open its icon on the desktop that the Pi uses
(`packaging/check/desktop.sh`), and publish it. The steps are in
`.github/workflows/release.yml`.

### Art and sound

Storm Petrel has no picture files. Shapes, lettering and paper grain are drawn by the code
in `src/petrel_view/`, `src/shared/ink.rs` and `src/shared/lettering.rs`, so there is
nothing to regenerate: change the code and run the game. Colours are in
`src/petrel_view/palette.rs`.

The desktop icon is the exception: a photo-like render of the same aircraft, made by
`blender -b -P tools/gen_icon.py -- packaging/storm-petrel/icon.png`.

Storm Petrel's sounds and music are synthesised by `python3 tools/gen_audio.py`, which needs numpy and
ffmpeg. Name sounds to make only those: `python3 tools/gen_audio.py music_title`. The music
is original: a brass march for the mission, whose broad second tune is also the title theme.
