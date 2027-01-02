# Retro 2D games

## Overview

A set of retro-style 2D games in Rust with modern graphics, for macOS and Raspberry
Pi 5. They are native programs, not browser games.

| Game | Status |
|------|--------|
| **Storm Petrel**: fly a jump jet from a carrier through a hostile island chain and back | Released |
| **Word Rocket**: guess the word, letter by letter, to build a rocket and launch it | Released |
| **Clean Plate**: a gliding plate that shoots bins at the treats and catches the vegetables | Released |
| **Brick Bounce**: bat and ball against eight walls and a vault | Released |
| **Gem Drop**: swap gems to line them up, and win back the jewels of a crown | Released |
| **Playground Tag**: gather marbles in the playground while somebody else is it | Released |
| **Moon Guard**: hold off marching rows of invaders, then their mothership | Released |
| **Castle Cannon**: set the angle and the power, and knock down an ogre's cardboard castles | Released |
| **Legion Bridge**: answer sums to build six Roman bridges before the barbarians pinch the lunch | Released |
| **River Hop**: hop kittens home across a busy farm and a river | Released |
| **Robot Orders**: write a list of orders, press go, and see if the robot gets to its charger | Released |
| **Tile Palace**: slide the tiles to mend a vain queen's broken pictures, and see them come to life | Released |
| **Moon Cheese**: drift among huge lumps of cheese, break them up and scoop the crumbs | Released |
| **Creature Detective**: work out the secret animal from 155 by asking good questions | Released |
| **Museum Night I**: a night watchman gathers the bones of eight dinosaurs before opening time | Released |
| **Museum Night II**: a sleepover in a doll's house museum, with eight more halls and dinosaurs | Released |
| **Museum Night III**: everything is awake, in the last eight halls and with the last eight dinosaurs | Released |
| **The Stamp Mystery**: work out which of 193 countries a letter is for, and fill a stamp album | Released |
| **Fairy Lights**: untangle the wires of a garden's firefly lamps, and light up eight tiny villages | Released |
| **Tea Tray Derby**: race four kittens down eight daft mountains on a tea tray | Released |
| **Snail Trail**: write a short programme, and a proud snail draws it in silver | Released |
| **Picnic Chess**: chess for children and grown-ups, where whoever is taken goes to the picnic | Released |

The design briefs are in `docs/private/plans/`, which is kept locally and not published here.

A game's rules (such as `src/storm_petrel/`) are kept apart from its drawing, sound and keys
(`src/petrel_view/`). `src/shared/` serves every game: `run.rs` is the window's
loop, and `arcade.rs` is the title, scores, pause and endings around a new game.

`vendor/miniquad/` is the window library with a fix for a freeze on the Raspberry Pi. Its
`PATCHED.md` says what was changed, and when the copy can go.

## Setup

### Raspberry Pi 5

There is nothing to build. In a terminal on the 64-bit Raspberry Pi OS desktop, this
installs the newest release of every game:

```sh
wget -O install-all.sh https://raw.githubusercontent.com/jo95017/2Dgames/main/packaging/install-all.sh
sh install-all.sh
```

For only some of the games, name them: `sh install-all.sh clean-plate gem-drop`. The names
are under [Usage](#usage).

Each game goes in a folder of its own in `/opt`, which may need your password, and is added
to the applications menu and to a folder on the desktop called `games`: open it to see the
icons. Games start full screen. To update, open the **Update Games** icon, which this also puts
on the desktop, or run `sh install-all.sh` again. Only games that are new or have a newer version
are downloaded. High scores are kept elsewhere and survive.

### Mac

Every game comes in one [Homebrew](https://brew.sh) package, for Macs with Apple silicon. It can
be installed once its first version is on the
[releases page](https://github.com/jo95017/2Dgames/releases), under a name such as "2D Games for
Mac 1.0.0". Until then, build the games [from source](#from-source). In a terminal:

```sh
brew install --cask jo95017/tap/2d-games
```

This puts a folder called `2D Games` in Applications, with an app for each game. To update all of
them together, or to remove them:

```sh
brew upgrade --cask 2d-games
brew uninstall --cask 2d-games
```

Uninstalling deletes the whole folder, **with anything else that you have put in it**. High scores
and skill levels are kept elsewhere and survive both. To delete those too, use
`brew uninstall --zap --cask 2d-games`.

### From source

Install [Rust](https://rustup.rs). On Raspberry Pi OS, also install:

```sh
sudo apt install build-essential pkg-config libasound2-dev
```

The games draw at 1920x1080, which a Raspberry Pi 5 keeps at a steady 60 frames a second. If
it runs slowly on another computer, try `--render-scale 1`, which draws at 1280x720.

## Usage

```sh
cargo run --release --bin storm-petrel
cargo run --release --bin storm-petrel -- --help
```

Put another game's name in place of `storm-petrel`: `word-rocket`, `clean-plate`,
`brick-bounce`, `gem-drop`, `playground-tag`, `moon-guard`, `castle-cannon`,
`legion-bridge`, `river-hop`, `robot-orders`, `tile-palace`, `moon-cheese`,
`creature-detective`, `museum-night-1`, `museum-night-2`, `museum-night-3`, `stamp-mystery`,
`fairy-lights`, `tea-tray-derby`,
`snail-trail` or `picnic-chess`. Each has five skills, chosen on its title screen and remembered for the next time. Skill 1 is meant for a
player of 6 or 7. P or Esc pauses, M mutes and F11 fills the screen, except where a game
below says otherwise.

High scores and the skill level are kept in `~/Library/Application Support/<game>/` on macOS,
and in `$XDG_DATA_HOME/<game>/` or `~/.local/share/<game>/` on Linux.

If a game crashes or freezes, it writes what it was doing to `problems.txt` in that same folder.
The file has no scores or names in it.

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

### Clean Plate

Glide up the dinner table for five courses, then take a wedding cake apart.

| Key | Action |
|-----|--------|
| Arrows, or W, A, S and D | Glide |
| Space | Fire a bin. At skills 1 and 2, hold it to keep firing |

- **Vegetables:** touch them to catch them. A bin that hits one wastes it and ends your run.
- **Treats:** shoot them. One that lands on the plate cracks it and spills half your pile.
- **Lunchboxes:** touch one to bank the pile. A bigger pile is worth more for each vegetable.
- **The cake:** bin it tier by tier. After two minutes it runs out of vegetables and its
  treats are worth nothing.
- **From skill 3:** sudden moves can topple a tall pile, and ice cream melts into slippery
  puddles.

### Brick Bounce

Clear eight walls, then break into the vault.

| Key | Action |
|-----|--------|
| Mouse, or left and right arrows, or A and D | Move the bat |
| Click, Space or Enter | Launch the ball |

- **Aim:** where the ball meets the bat decides where it goes.
- **Points:** each brick hit before the ball comes back to the bat is worth more than the last.
- **Gifts:** catch what falls from the bricks: a wide bat, three balls, a slow ball, a magnet
  or a net. At skills 4 and 5 one more makes the ball quicker and every brick count double.
- **The net:** at skills 1 to 3 it catches the first few balls you miss.

### Gem Drop

Swap neighbouring gems to line up three of a colour, or four at skills 4 and 5. Seven levels
ask for gems of a colour, for the ice to be broken, or for keys to be brought to the bottom.
There is no clock, only a number of moves.

| Key | Action |
|-----|--------|
| Mouse | Click a gem and then its neighbour, or drag one onto the other |
| Arrows, then Space or Enter | Choose a gem. The next arrow swaps it |

- **Bigger matches** make special gems: one clears a line, one bursts, and one clears a colour.
- **Hints:** wait a little and a possible move is shown.
- **Out of moves:** that costs a heart, and the level starts again.

### Playground Tag

Five children play tag around a playground. Gather marbles while somebody else is it. When
you are it, tag someone else.

| Key | Action |
|-----|--------|
| Arrows, or W, A, S and D | Run, in any of eight directions |
| Space | Dash |

- **Nowhere is safe:** hang about in one part of the playground and whoever is it comes for you.
- **Names:** choose NAMES on the title screen to name all five children. The names are kept,
  on this computer only.
- **Stars:** being tagged costs one. So does staying it for too long, or being it when the
  bell rings.
- **The others:** each has a nature of its own, so watch who does what.

### Moon Guard

Defend a moon base from eight waves of invaders and then their mothership.

| Key | Action |
|-----|--------|
| Left and right arrows, or A and D | Move the cannon |
| Space, held | Keep firing |

- **The march:** it quickens as the invaders fall. If they reach the ground the game is over,
  except at skill 1, where that only costs a cannon.
- **Shields:** they crumble from both sides, so your own shots wear them away too.
- **The bonus ship:** shoot it for the power it carries: a double shot, whole shields, a slow
  march or a spare cannon. No more than five come in a wave.
- **From skill 3:** hawks leave the line and dive at you, after a warning.

### Castle Cannon

Fire pumpkins at eight cardboard castles, each across a different landscape. A hit on the flag
brings a castle down.

| Key | Action |
|-----|--------|
| Up and down arrows, or W and S | Angle. A tap is one degree |
| Left and right arrows, or A and D | Power |
| Space or Enter | Fire |
| Mouse | Hold the button anywhere, pull back, and let go |

- **The last path:** it stays on screen, and red marks show how that shot was aimed, so change
  a little and try again. The same angle, power and wind always give the same shot.
- **Pumpkins:** each castle allows a set number. If they run out, a spare cart brings more and
  the castle is mended. Fewer used means more points.
- **Special pumpkins:** a pink one bounces, and a blue-green one splits into three at the top of
  its flight.
- **Skills:** skill 1 has big flags, no wind and dots showing the start of the flight. Wind
  starts at skill 2, stone walls at skill 3, and flags that ride up and down at skill 4.

### Legion Bridge

A legion has six rivers to cross, from the Tiber to the Tyne. Each right answer lays a stone, and
ten stones make a bridge.

| Key | Action |
|-----|--------|
| 0 to 9 | Type the answer |
| Enter | Send it |
| Backspace | Rub out |
| Mouse | Click the numbers, RUB and GO |

- **A wrong answer:** no stone is laid and the barbarians come a step nearer. The right answer is
  shown, and the sum comes back later on the same bridge.
- **Lunch:** barbarians who get all the way pinch the picnic. That costs a spare lunch, and the
  bridge starts again, without the points for its stones. The game ends when there are none left.
- **The march:** the legion shouts "sin, dex", for left and right, as it comes to a river and as it
  crosses.
- **A finished bridge:** the legion marches over, and three Roman numerals are worth extra points.
- **Skills:** skill 1 adds and takes away up to 10, with apples to count. Skill 2 goes up to 20 and
  starts the times tables. Skill 3 goes up to 100, skill 4 has every table to 12 and division, and
  skill 5 has missing numbers and two steps. There is no clock below skill 3; from there on the
  barbarians also creep closer by themselves.

### River Hop

Five farms each have five kittens to take home, across four farm tracks and a river.

| Key | Action |
|-----|--------|
| Arrows, or W, A, S and D | Hop once |

- **The tracks:** keep clear of tractors, geese and wheelbarrows.
- **The river:** ride the logs, lily pads and turtles, but hop off before they leave the picture.
- **Baskets:** each holds one kitten. A quick crossing earns more.
- **Trouble:** a bump or a splash uses one of nine lives, and the kitten starts again.
- **Skills:** skill 1 is slow, and a splash goes back only to the middle grass. From skill 3 there
  is a clock and turtles dive. From skill 4 a dog patrols the middle grass.

### Robot Orders

Ten rooms, and a robot that does exactly what its list says. Write the list, press GO, and it sets
off for its charger. From skill 2 it must collect every bolt on the way.

| Key | Action |
|-----|--------|
| Arrows | Write an order. From skill 3, Up goes forward and Left and Right turn |
| R, then 2 to 9 | Repeat, and how many times (skills 4 and 5) |
| C | Do list 2 (skill 5) |
| L | Write in the other list (skill 5) |
| A and D | Move along the list |
| Backspace, X | Rub out one order, or all of the list |
| Enter or Space | GO, and then FASTER |
| Mouse | Click the orders, the buttons and the places in the list |

- **When it goes wrong:** the robot sits down, says why and goes back to the start. The list stays,
  with the order that went wrong marked, so it can be mended.
- **Tries:** as many as you like at skill 1. From skill 2, running out costs one of three batteries
  and brings a different room. The game ends when they are gone.
- **Points:** fewer tries and a shorter list earn more. There is no clock.
- **Skills:** skill 4 has too few spaces to manage without Repeat. Skill 5 adds a door with a
  switch, and a second list that the first can call.

### Tile Palace

The Queen's six pictures have been broken into tiles. Slide the tiles into the gap until each
picture is whole, and it comes to life.

| Key | Action |
|---|---|
| Arrows or W, A, S, D | Slide the tile beside the gap that way |
| Mouse | Click a tile in line with the gap to slide it, and any between |
| H | A hint: the mole points at a good tile to move |

- **The picture to make** is always shown, small, at the side.
- **Hints:** following them always mends the wall. They are free at skill 1 and cost a few points
  after that, but never a trowel.
- **Trowels:** from skill 3 each wall allows a generous number of moves, and at skill 5 there is a
  clock as well. Running out costs one of three trowels and shuffles the wall again. The game ends
  when they are gone.
- **Points:** fewer moves earn more.
- **Skills:** skills 1 and 2 have nine squares and numbers on the tiles, skill 3 has sixteen with
  numbers, and skills 4 and 5 have sixteen with only the picture to go by.

### Moon Cheese

Captain Crumb, a mouse, clears the sky of cheese, through eight patches that each have a cheese of
their own. Break up the lumps and scoop up the crumbs.

| Key | Action |
|---|---|
| Left and Right, or A and D | Turn |
| Up or W | Thrust the way the rocket points |
| Space | Fire crackers. Hold it to keep firing |

- **Drifting:** the rocket keeps going when the thrust stops. At skill 1 it soon slows by itself,
  and at skills 4 and 5 it never does. To stop, turn round and thrust.
- **No edges:** whatever leaves one side of the picture comes back at the other.
- **Lumps:** a big one splits into two, those split again, and a small one becomes crumbs. Most of
  the points are in the crumbs, which do not last long.
- **Bumps:** hitting a lump, the cat or its wool costs a rocket. The game ends when none are left.
- **The Baron:** from skill 2 a cat in a flying saucer crosses the sky and throws balls of wool. Its
  aim gets better with the skill. A cracker sends it home.
- **A dark edge** means that something can hurt, and a pale one that it cannot.

### Creature Detective

Mortimer Droop, a rumpled dog, has a wall of suspects and a silly mystery. Ask questions until only
one animal is left, through eight cases.

| Key | Action |
|---|---|
| Arrows, or W, A, S and D | Move round the wall and the questions |
| Enter or Space | Ask the question, or choose the animal |
| G | "I know!": then choose the animal to name |
| Mouse | Point and click, for everything |

- **Your name:** the first time, the game asks for your first name and then calls you Detective
  Mia, say. YOUR NAME on the menu changes it. It is kept only on your own computer.
- **Questions:** each case has a list to choose from, and allows only so many. Every case can be
  solved for certain with fewer. Those left over are points.
- **Guessing:** name an animal at any time. A wrong guess uses up a question and halves the points
  for the case.
- **Running out** costs a magnifying glass. The game ends when none of the three is left.
- **Swapped cases:** in cases 3 and 6 you think of an animal and Droop asks. If an answer does not
  agree with the books he says which, and nothing is lost.
- **Skills:** the wall has 12 animals at skill 1 and 40 at skill 5. Skills 1 and 2 use everyday
  names, for a common northern European kind where there is one. From skill 3 they are species. At
  skills 4 and 5 you turn over the animals that do not fit.
- **The facts** come from Wikipedia. The article and the revision read are beside each answer in
  `src/creature_detective/facts/answers.tsv`. Some answers are unclear, and such a question is not
  asked with that animal on the wall. To add an animal, add its lines to the tables there and draw
  its portrait in `src/creature_detective_view/pictures/`.

### Museum Night I, II and III

Dinosaurs are in bits all over the museum. Find the seven bones in each of eight halls and see the
skeleton built, with its name and a fact. The three games play by the same rules, and each has
halls, dinosaurs and a look of its own: a watchman on his rounds, a child at a sleepover, and Bonny,
a small skeleton in a museum where everything has woken up.

| Key | Action |
|---|---|
| Left and Right, or A and D | Walk |
| Up and Down, or W and S | Climb ladders |
| Space | Jump. It also goes on from a finished dinosaur |

- **Floors:** jump up through one from below. Lifts, from skill 3, go up and down by themselves.
- **Bumps:** sleepwalking suits of armour cost a torch, and you wake at the door. Bones already found
  stay found. The game ends when no torch is left.
- **Falls:** from skill 2, a fall of two storeys or more costs a torch as well.
- **The goose:** from skill 4 a goose honks, then flies across at the height you were at. Move away.
- **The clock:** at skill 5 each hall must be done in two and a half minutes.
- **Points:** each bone and each hall, and more for a hall without losing a torch.
- **The facts** come from Wikipedia. The article and the revision read are in
  `src/museum_night/dinosaurs.rs`. The halls are drawn as letters in `src/museum_night/plans.rs`.

### The Stamp Mystery

The rain has washed the countries off eight letters. A robin postmaster lays out clues, one stamp at
a time, and you say which country each letter is for.

| Key | Action |
|---|---|
| Arrows | Move round the countries, or round the map |
| Enter | Answer, or open a part of the map |
| C | Next clue |
| B | Back to the world, on a map |
| Mouse | Point and click, for everything |

- **Clues:** a food or an animal, a famous place, the neighbours, the capital, the flag, and last the
  shape on the map. Answer whenever you like: the fewer clues, the more points.
- **Wrong answers** use up an ink pad, and show the next clue. The game ends when none of the three
  is left.
- **Map letters:** letters 3 and 6 name a country, and you find it on the map.
- **The album:** each country you get right puts its stamp in your album, which is kept between
  games. Choose ALBUM on the menu to look through it. There are 193 to collect.
- **Skills:** 4 countries to choose from at skill 1, all well known, and 16 at skill 5, with
  neighbours and flags that look alike.
- **The countries** are the members of the United Nations except Israel, with Vatican City. Places
  that are left out are plain grey on the map.
- **The facts** come from Wikipedia. The article and the revision read are beside each clue in
  `src/stamp_mystery/facts/clues.tsv`. The tables there can be changed by hand, but if a country is
  added or taken away the map and flags must be made again.

### Fairy Lights

A beetle has dropped the lights of eight tiny villages in a heap. Move the lamps until no two wires
cross, and the village lights up.

| Key | Action |
|---|---|
| Mouse | Drag a lamp |
| Arrows, then Space | Choose a lamp and pick it up. The arrows carry it, and Space puts it down |
| H | A hint: a lamp to move, and a good place for it |

- **Wires:** one that crosses nothing glows, and one that crosses another is dark. A lamp resting on a
  wire that is not its own darkens it too.
- **The fireflies:** each lamp has one. It sleeps while all its wires are dark, is cross while some
  are, and is delighted when they all glow.
- **Hints:** following them always lights the village. They are free at skill 1, and cost points
  after that.
- **Points:** fewer moves earn more. There is no clock.
- **Skills:** 5 or 6 lamps at skill 1, and about 20 at skill 5. From skill 3 a few are nailed in place.
  From skill 4 moves are limited: running out costs one of three fuses and brings a new tangle. The
  game ends when they are gone.

### Tea Tray Derby

Five kittens race down a mountain on tea trays, through eight daft fairs, while a goose commentates.

| Key | Action |
|---|---|
| Left, Right | Steer |
| Up | Faster |
| Down | Brake |

- **In the way:** trees, rocks and walking geese tip you off the tray, which costs time. Ramps throw
  you over them.
- **Flags:** passing between two gives points and a burst of speed. Missing them costs nothing.
- **Deep snow:** it lies beyond the banks, and slows you to a stop until you steer out.
- **Points:** a better place earns more.
- **Skills:** at skill 1 you only have to reach the bottom. After that you must beat one kitten, then
  two, then three. Falling short costs one of three spare trays, and the run starts again. Ice comes
  at skill 3, and kittens who get in the way at skill 4.

### Snail Trail

A snail who thinks himself a great artist draws whatever you programme. Copy ten pictures, each drawn
without lifting the trail. Type a programme such as `F5RF2RF3`, then press play.

| Code | What the snail does |
|---|---|
| `F5` | Goes forward 5 steps, from 1 to 9. `F` alone is 1 |
| `R`, `L` | Turns right or left by 90 degrees |
| `R45` | Turns by 45 degrees, from skill 2 |
| `4(F5R)` | Does what is in the brackets 4 times, from skill 4 |

| Key | Action |
|---|---|
| Letters, digits, brackets | Type the programme |
| Left, Right | Move along it |
| Backspace, C twice | Rub out one character, or all of them |
| Enter | Play. Enter again hurries him |
| Mouse | All of it, on the keyboard on the screen |

- **Turns** are how far the snail turns from straight on. A small dial shows the one you have typed.
- **Code that makes no sense** is marked, with the reason, and costs no try.
- **A wrong trail** stays on show, and the code that first went wrong is marked. Your programme stays
  too, to be mended.
- **Points:** fewer tries and shorter code earn more. Letters and brackets count, and numbers are
  free. There is no clock.
- **Skills:** at skill 1 turns are all 90 degrees. Turns of 45 degrees come next, then 30. Skill 4 needs
  brackets, and skill 5 needs brackets inside brackets. From skill 2 there are six tries at each picture.
  When they run out he eats one of three lettuces, and you get another picture. The game ends when they
  are gone.
- P and M are ordinary letters here. Esc pauses, and the speaker button turns the sound off.

### Picnic Chess

Chess between Romans and barbarians. Nobody is hurt: whoever is taken goes to sit at a long table and
eat. You are the Romans, and move first.

| Key | Action |
|---|---|
| Mouse | Drag a piece, or click on it and then on a square |
| Arrows, then Space | Choose a piece and pick it up, then choose a square and put it down |
| Backspace | Take back a move |

- **LEARN:** six short lessons, one for each piece, in any order.
- **PLAY:** a whole game against the barbarian chief.
- **TWO PLAYERS:** take turns at the same computer. No score is kept.
- **A move that is not allowed** goes back, with the reason, and costs nothing.
- **Points:** winning earns points, and so does each of your pieces that is still on the board. A draw
  earns some.
- **Skills:** the chief plays better at each. At skills 1 and 2 you see where a piece can go, are warned
  before a move that loses one, and can take back as many moves as you like. At skill 3 you can take
  back three. At skill 4 you only see where pieces can go, and at skill 5 there is no help.

### Checking pictures and speed

To check a picture without watching the window, save frames at chosen game times:

```sh
cargo run --release --bin storm-petrel -- --autopilot --mute --capture shot.png --at 5,30
cargo run --release --bin storm-petrel -- --mute --screen debrief --capture end.png --at 5
```

`--screen` takes `title`, `scores`, `mission`, `pause`, `debrief` or `gameover`. The last
two play a whole game first, to have a real result to show. The other games take `title`,
`scores`, `play`, `pause`, `won`, `lost` or `icon`. High scores are not saved in a
run with `--autopilot`, `--capture` or `--screen`.

`--stats` prints the frames a second, the CPU time and the number of draw batches when the
game closes. The frame rate means nothing with `--capture`, which races ahead. On a
Raspberry Pi:

```sh
/opt/storm-petrel/storm-petrel --fullscreen --stats
```

### Running the tests

```sh
cargo nextest run
```

This runs every test from one command, several at a time. It needs
[cargo-nextest](https://nexte.st): `brew install cargo-nextest`, or
`cargo install --locked cargo-nextest`. Don't start several `cargo test` commands at once instead:
each briefly removes the programs that another's tests may be starting. Plain `cargo test` also works.

### Making a release

Each game has its own releases. Name one game, or up to three:

```sh
packaging/release.sh clean-plate 0.2.0
packaging/release.sh clean-plate 0.2.0 gem-drop 0.2.0 river-hop 0.2.0
```

This stops unless everything is committed and pushed to `main`, each version is higher than that
game's last, and the formatting, linter and tests pass. They are checked once, however many games are
named. Then it pushes a tag for each, made of the game's name and version, such as
`clean-plate-v0.2.0`. If one cannot go, none does. Three is the most because GitHub starts nothing
when more than three tags arrive at once.

Each tag makes GitHub build that game's Raspberry Pi package, play it on clean Debian Bookworm
and Trixie systems, open its icon on the desktop that the Pi uses and mash its keys to see
that it does not freeze (`packaging/check/desktop.sh`), and publish it. The steps are in
`.github/workflows/release.yml`.

### Making a Mac release

The Mac package holds every game and has one version number of its own, which has nothing to do with
the games' own numbers. It is released like a game, under the name `mac`, and can be named beside
games:

```sh
packaging/release.sh mac 1.0.0
```

This has to be run on a Mac. Its checks start every game from a Mac app built there, because GitHub's
Macs cannot draw. Then it pushes the tag `mac-1.0.0`, and GitHub builds the package, runs the other
tests, signs the package, has Apple notarise it, publishes it, and lists it in the
[Homebrew tap](https://github.com/jo95017/homebrew-tap). It stops at the first step that fails. After
a release, install the package and open a game or two, since nothing has started those very copies. The
steps are in `.github/workflows/mac.yml`, and the decisions behind them in
[ADR-005](docs/adr/ADR-005-one-mac-package.md).

- **To try it without releasing:** on GitHub, choose Actions, **Mac package**, **Run workflow**. This
  builds the package and runs the tests that need no picture, and can neither sign nor publish.
- **If publishing or listing fails:** choose **Re-run failed jobs** in that run, within 30 days. It
  carries on with the same signed package. Don't re-run all jobs: that makes a different package, and
  a published one is never replaced.

On a Mac, this makes the same package without Apple's approval, in `package/`:

```sh
cargo build --release --bins
packaging/mac.sh 1.0.0
packaging/check/mac.sh "package/mac/2D Games"
```

### Art and sound

The games have no picture files. In Storm Petrel, shapes, lettering and paper grain are
drawn by the code in `src/petrel_view/`, `src/shared/ink.rs` and `src/shared/lettering.rs`, so there is
nothing to regenerate: change the code and run the game. Colours are in
`src/petrel_view/palette.rs`.

The desktop icon is the exception: a photo-like render of the same aircraft, made by
`blender -b -P tools/gen_icon.py -- packaging/storm-petrel/storm-petrel.png`.
The other games draw their own: `python3 tools/make_icon.py clean-plate` needs Pillow and a
release build. Build again afterwards, because each game carries its icon for the Mac's Dock.
`python3 tools/update_icon.py` draws the icon of Update Games.

Storm Petrel's sounds and music are synthesised by `python3 tools/gen_audio.py`, which needs numpy and
ffmpeg. Name sounds to make only those: `python3 tools/gen_audio.py music_title`. The music
is original: a brass march for the mission, whose broad second tune is also the title theme.

Every other game has a sound script of its own, such as `tools/clean_plate_audio.py`, which
works the same way. They share the instruments in `tools/synth.py`.

The map and the flags of The Stamp Mystery are cut into shapes by `tools/stamp_mystery_map.py` and
`tools/stamp_mystery_flags.py`, from [Natural Earth](https://www.naturalearthdata.com) and
[country-flags](https://github.com/hampusborgos/country-flags), both in the public domain.

Twelve games have their names in lettering of their own on the title screen. `tools/title_lettering.py`
cuts it into shapes from these fonts, all in [Google Fonts](https://github.com/google/fonts) and, but
for one, under the SIL Open Font License:

| Game | Font | Game | Font |
|---|---|---|---|
| Creature Detective | Limelight | River Hop | Galindo |
| Fairy Lights | Griffy | Robot Orders | Audiowide |
| Legion Bridge | Caesar Dressing | Snail Trail | Playwrite FR Moderne |
| Moon Cheese | Luckiest Guy (Apache License 2.0) | Storm Petrel | Racing Sans One |
| Picnic Chess | Spicy Rice | Tea Tray Derby | Sancreek |
| The Stamp Mystery | Caveat Brush | Tile Palace | Cinzel Decorative |

Each script says how to run it.

## Licence

Copyright (C) 2026 jo95017

These games are free software. You may share and change them under the terms of the GNU General
Public License, version 3 or (at your option) any later version. They come with no warranty.
The terms are in [LICENSE](LICENSE), and cover the code, the sounds, the music and the icons.

The libraries that the games use keep their own licences, including `vendor/miniquad/`, which is
under the MIT or Apache 2.0 licence. Each Raspberry Pi package lists them in `LIBRARIES.txt`,
which `packaging/notices.py` writes.
