# Storm Petrel: design brief

Records: ADR-001 (macroquad and kira). Issues: 204ed6b, 4f03158, 55b0c4a.

An original game in the genre of early-80s side-scrolling jet shooters. It takes
genre ideas only. Name, aircraft, setting, mission layout, art, interface wording
and music are its own. It must not name, draw or trace any existing game, or any
real aircraft, ship, country or war.

## Setting

The **Petrel** is a stubby, cranked-wing, twin-tail vertical-take-off jet with a
rust-orange tail band, flown from the carrier *Fulmar*. The **Cinder Isles** are
volcanic islands held by the Tarn Combine, whose machines are angular and dark with
teal lights. Everything is invented.

## Needs

- One complete mission, launch to landing, playable in 4 to 7 minutes.
- The Petrel lifts off the deck vertically, then moves into forward flight. Landing
  back on the moving *Fulmar* means slowing to a hover and setting down gently.
- Mission stages, in order: open sea with patrol boats and a missile corvette; the
  Shelf, low islands with gun pits and radar masts; the Caldera, tall terrain with
  steep open-topped valleys to dip between; Tarn Harbour, an industrial port whose
  three fuel domes are the main target; then a storm front on the way out, with
  more fighters, and the *Fulmar* beyond it.
- Open sky above all terrain: one ground height at each point, and no overhanging
  rocks, ceilings, arches, caves or tunnels.
- Threats are realistic machines. Nothing hangs in the air: whatever is off the ground is
  flying towards the player.
- Enemy fighters attack in every stage, always from ahead, and can be shot down with the
  cannon. Helicopters patrol some stretches. Neither turns or chases.
- Missiles are aimed once, at launch, and fly straight. A threat that has been passed is
  over: it does not fire again.
- Radar masts matter: each one left standing makes later fighters arrive sooner.
  Flying low hides the Petrel from the radars that launch missiles.
- Speed is the player's choice, and full throttle burns fuel much faster. A sensible
  player finishes with some fuel left; one at full throttle throughout does not, except at
  skill 1, which has fuel to spare. The gauge shows what the present throttle will burn on
  the way home.
- There is always a target within four seconds at a cruise, from just after take-off to the
  run in to land. The ones that fill gaps are mostly unarmed: cargo ships, truck convoys
  and depots.
- A bombsight shows exactly what a bomb dropped now would hit.
- Weapons: a cannon, and bombs that fall with the aircraft's speed. At skills 1 and 2
  both are unlimited, shown by an infinity sign, and the cannon does not overheat. From
  skill 3 both run out and the cannon overheats.
- Damage in stages, not one-hit death. Ejecting saves the pilot (a life) but loses
  the aircraft. Three aircraft per game.
- Targets that fire back score more than harmless ones, except the domes.
- Five skill levels, starting at 1, changing the number and aim of enemies and terrain height.
- Score, high-score table saved between runs, title, pause, debrief, game over.
- Instruments: speed, height, fuel, heat, rounds, bombs, damage, lives, score,
  mission progress and warnings, readable at arm's length on a small screen.
- Keyboard play: arrows or WASD to fly, Space cannon, B or Shift bomb, E eject (held), Esc or P pause, F11 full screen, M mute. Controls are shown
  on the title screen.

## Constraints

- Raspberry Pi 5 GPU: at most 3 full-screen blended layers, one cheap full-screen
  shader pass, textures at most 2048 px a side, about 400 particles, few draw calls.
  Shaders are GLSL `#version 100` and must run on OpenGL ES.
- Drawing uses the 1280x720 space in `src/shared/stage.rs`, straight into the window.
  Storing and copying a full picture costs a Pi 5 about 5 ms at 1920x1080.
- The window may never be presented when an agent runs it, so check pictures with
  `--capture`.

## Approaches

- Game rules live in `src/storm_petrel/`, take an input struct and a fixed step, use
  a seeded generator, and never call macroquad drawing, input or time. They push
  events (explosion here, bomb gone) that the drawing and sound code reads.
- `--autopilot` plays the mission through the same input struct as a player.
- High scores are saved in the user's data folder. A missing or damaged file means
  an empty table, never a crash.
- Art is made in this repository, by code or by scripts in `tools/`. Nothing is
  downloaded.
