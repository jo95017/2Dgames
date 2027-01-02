# Changelog

## 2026-12-28T20:51:23Z
- Project scaffold created by prepdir.

## 2026-12-28
- Shared base for the games: window and canvas, game clock, off-screen capture,
  command-line options and sound.
- Synthesised sound effects and music for Storm Petrel.
- Storm Petrel is playable from launch to landing: five stages, five skill levels, title,
  pause, debrief, game over and saved high scores.
- Storm Petrel's look: a screen-printed poster drawn entirely by code, with its own
  lettering.
- `--skill`, `--screen` and `--stats` options, and a mute that works while playing.

## 2026-12-29
- Storm Petrel's threats are over once passed: fighters come only from ahead and hold their
  course, missiles fly straight from where they were aimed, and nothing fires backwards.
- Helicopters replace the floating drones. Rockets are gone, leaving the cannon and bombs.
- At skills 1 and 2 rounds and bombs are unlimited and the cannon does not overheat. From
  skill 3 each aircraft carries 400 rounds and 20 bombs.
- New music: an original brass march for the mission, a slow version of its main theme for
  the title, and brass for the two endings.
- Helicopters have a rotor sound that swells, crosses the speakers and drops in pitch as
  they pass.
- Far more to attack: cargo ships, truck convoys and depots fill every empty stretch, most
  of them unarmed. Aircraft carry 40 bombs at the skills that limit them.
- A bombsight that marks where a bomb dropped now would go off and frames what it would hit.
- The fuel gauge's notch follows the throttle, and warns when you are flying too fast to get
  home. Skill 1 burns about a third less fuel. The gauge no longer blinks empty.
- The game starts at skill 1, B drops a bomb instead of C, and targets that fire back are
  worth more than harmless ones.
- A ready-built Raspberry Pi 5 package, made and tried out by GitHub for each version tag.
- A photo-like desktop icon, rendered in Blender: the Petrel against a thunderstorm.
- On the Raspberry Pi the game now fills the screen when it starts, instead of opening as a
  small window in the corner, and its desktop icon starts it without asking first.
- Skills 4 and 5 can now be won: hits hurt no more than at skill 3, though there are more
  enemies, which aim better and fire faster.
- `--stats` reports frames a second and how many frames came late.
- Less work for the graphics chip: the paper grain is added while the picture is copied to
  the screen, instead of in a pass of its own.
- On a Raspberry Pi 5 the game draws at 1280x720 and enlarges the picture, for a steady 60
  frames a second. The direct drawing tried in v0.1.5 did not help and is gone.
- Each part of a frame is drawn from its own buffers, so that a Raspberry Pi's processor need
  not wait for its graphics chip. At 1920x1080 that raised 55 frames a second to a steady 60.
- The Raspberry Pi draws at 1920x1080 again, like every other computer.
- Groundwork for more games: a shared window loop, menus, high scores, sound tools and
  packaging. Storm Petrel looks and plays as before.
- Word Rocket: guess a word letter by letter to build and launch a rocket.
- Clean Plate: shoot bins at the treats and catch the vegetables.
- Brick Bounce: bat and ball against eight walls and a vault.
- Gem Drop: line up gems to win back the jewels of a crown.
- Playground Tag: gather marbles while somebody else is it, with children you can name.
- Moon Guard: hold off eight waves of invaders, then their mothership.
- Each game has its own releases, icon and installer.
- Word Rocket, Clean Plate, Brick Bounce and Gem Drop are released.
- New icons for Brick Bounce, Gem Drop, Playground Tag and Moon Guard, and every game shows
  its own icon in the Mac's Dock.
- Playground Tag is played in open playgrounds instead of mazes. Children run freely in any
  direction, and whoever is it comes for a player who hangs about in one place.
- One script, `packaging/install-all.sh`, installs or updates every game on a Raspberry Pi.
- Every game starts at the skill level last chosen on its title screen.
- All seven games are released.
- Moon Guard and Clean Plate no longer pay for refusing to play. A cannon parked in a corner
  at skill 1 could score for ever; now at most five bonus ships come in a wave. The wedding
  cake's food is worth nothing once the cake has stood for two minutes.
- `packaging/release.sh` checks that a game is ready to publish, then publishes it.

## 2026-12-30
- Typing an M in a Storm Petrel high score no longer mutes the game.
- A `--capture` file that does not end in `.png`, an option that is not valid text, and a
  Linux computer with no desktop each give a clear message instead of a crash.
- Letting go of a key at the wrong instant no longer freezes a game for good on the Raspberry
  Pi's desktop. The fault was in the window library, so the project now carries a mended copy.
- A game that crashes or freezes writes what it was doing to `problems.txt`, beside its scores.
- The games are free software, under the GNU General Public License, version 3 or later. Each
  package holds the licence and those of the libraries inside it.
- `packaging/install-all.sh` puts an Update Games icon on the Raspberry Pi's desktop, which
  updates every game.
- Each release is checked for freezes by holding and letting go of the arrow keys about 200
  times on the Raspberry Pi's desktop. Playground Tag 0.1.0 froze in all of three tries, and
  0.1.1 in none.
- Castle Cannon: fire pumpkins at an ogre's eight cardboard castles by setting an angle and a
  power.
- Legion Bridge: answer sums to build six Roman bridges, with barbarians after the legion's
  lunch.
- Castle Cannon, Legion Bridge, River Hop and Robot Orders 0.1.0 are released.
- Legion Bridge: the legion's sandals are heard as it marches on and as it crosses a finished
  bridge, in time with their feet, and the soldiers shout "sin, dex" (left, right).
- River Hop: hop twenty-five kittens home across five busy farms and a river.
- Robot Orders: write a list of orders that takes a robot to its charger, through ten rooms.
- Tile Palace: slide the tiles to mend six of a vain queen's pictures, which then come to life.
- Pictures made with `--capture` on a Mac no longer bring their window to the front.
- Moon Cheese: a mouse in a rocket drifts through eight worlds of cheese, breaking up the lumps
  and scooping up the crumbs.
- Creature Detective: find the secret animal from 155 by asking questions, or let the detective
  find yours.
- Pictures made with `--capture` on a Mac no longer show a window at all.
- Creature Detective asks for the player's first name, and calls them Detective Mia, say.
- Museum Night I, II and III: gather the bones of 24 dinosaurs in 24 halls, across three games
  with the same rules and different looks.
- The Stamp Mystery: work out which of 193 countries each letter is for, from clues, flags and
  maps, and collect their stamps in an album.
- Playground Tag and Creature Detective have Quit in their title menus, as the other games do.
- The Stamp Mystery: a double press on the world map no longer costs an ink pad, and a country's page
  stays until its button shows. Damaged albums lose fewer stamps.
- Moon Cheese: a cat out of sight beyond one side no longer bumps a rocket at the other. Breaking the
  last lump counts even with a bump at the same moment.
- Castle Cannon: letting go of a pull during a pause no longer fires.
- Legion Bridge: leaning on a number key types it once.
- Tile Palace: the clock stays where it was when a wall is over.
- A high score can be signed with a click in the games that are played with the mouse.
- Creature Detective: never promises more questions than there are to ask. If the detective named the
  right animal and was told no, the last page says so. Escape brings back the old name while typing
  a new one, and Backspace goes back to the card.
- Museum Night I and II: the last dinosaur stays built on the winning page, and in II Enter no
  longer jumps.
- River Hop and Legion Bridge draw their busiest scenes with less, to stay quick on a Raspberry Pi.
- Legion Bridge: a bridge that has to start again gives back the points for its stones, so losing
  lunches on purpose no longer scores more. The raid that ends the game takes none.
- Tile Palace, Moon Cheese, Creature Detective, Museum Night I, II and III and The Stamp Mystery are
  released. Playground Tag 0.1.2, and 0.1.1 of Tile Palace, Moon Cheese, Creature Detective, Castle
  Cannon, Legion Bridge and River Hop, have the corrections above.

## 2027-01-01
- Fairy Lights: untangle the wires of firefly lamps to light eight tiny villages in a garden.
- Tea Tray Derby: race four kittens down eight daft mountains on a tea tray.
- Snail Trail: programme a proud snail, in code such as F5RF2RF3, to draw ten pictures in silver.
- Picnic Chess: chess against a hungry barbarian chief or a friend, with six lessons. Whoever is taken
  goes to the picnic.
- Fairy Lights, Tea Tray Derby, Snail Trail and Picnic Chess 0.1.0 are released.
- `packaging/release.sh` can release up to three games after one round of checks, and runs the tests
  with cargo-nextest.
- The Raspberry Pi installer and **Update Games** download only the games that are new or have a
  newer version, and keep the games' icons in a folder on the desktop called `games`.
- A Mac package is ready to be released: every game as an app of its own, in one folder, from one
  Homebrew command. `packaging/release.sh mac 1.0.0` starts a release, and GitHub builds, checks, signs
  and publishes it. 1.0.0 was released on 2 January.

## 2027-01-02
The Mac package 1.0.0 is released, with all the corrections below. On the Raspberry Pi they wait for
each game's next release.

Corrections from a review of the rules, the shared code and the scripts:
- Gem Drop: a swap asked for just before the board shuffles is forgotten. Holding the button on a
  falling gem swaps nothing, each level begins with the cursor on a gem, and a prism set off by
  another gem clears the commonest colour.
- Picnic Chess: a blocked pawn says that somebody is in the way. The chief never plays a move he has
  not looked at, and at skill 3 sees mate in one coming.
- Storm Petrel: a soft landing pays 500 at most, and a hit jet keeps its shape as it falls.
- Brick Bounce: hits on the vault's heart are heard, and the shutters in LIFT SHAFTS no longer slide
  through each other.
- Castle Cannon: one touch of a bouncing pumpkin counts as one bounce.
- Tea Tray Derby: flags earn nothing once the tray has fallen short.
- Playground Tag: whoever is it no longer heads straight for a player at the start of a playground.
- Clean Plate: a pile stays up once the game is won.
- Snail Trail: the snail winces with both eyes pointing inwards.
- An update that is cut short leaves the old game in place, and a Raspberry Pi package built by hand
  is never published.

Corrections from the same review of the drawing code:
- Creature Detective: losing the last magnifying glass no longer shows CASE SOLVED for a moment, and
  only Enter ends a name.
- Storm Petrel: holding B drops one bomb, however slowly the game runs.
- Playground Tag: a letter held down is typed once in a name.
- Gem Drop: what meets a goal sends its light, and the cursor does not race off after a gem is put
  down.
- Brick Bounce: a ball has its colour before its first bounce, and the lift cables meet their weights.
- Castle Cannon: pumpkins keep their shape as they turn, and the wheel stays on the ground.
- Legion Bridge: the eagle bearer marches with open eyes and every cloak moves. RUB and GO go down
  when pressed.
- Fairy Lights: leaves and moss stay where they grow when a village lights.
- Robot Orders: the band of a Repeat with no End holds its last order too.
- Museum Night I and III: SPACE is not asked for once the game is won. In III the goose's arrows run
  smoothly.
- River Hop: hearts keep their colour.
- Tea Tray Derby: the first count has three knocks like the others, and every patch of ice shows its
  broken edge.
- Clean Plate: the stars for a new plate can be seen.
- Snail Trail: the dial is right for brackets far too deep to play.
- Picnic Chess: the chief and the general have eyebrows only when they are cross.

New lettering:
- Creature Detective, Fairy Lights, Legion Bridge, Moon Cheese, Picnic Chess, River Hop, Robot Orders,
  Snail Trail, Storm Petrel, Tea Tray Derby and Tile Palace each have their name in lettering of its
  own on the title screen. Snail Trail's is written by a snail.
