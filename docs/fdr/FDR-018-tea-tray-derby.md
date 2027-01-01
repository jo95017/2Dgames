# FDR-018: Tea Tray Derby

**Status:** Active
**Last reviewed:** 2027-01-01

## Overview

A downhill race. The player's kitten and four others slide down eight mountains on tea trays, each mountain a different winter fair. A goose commentates. The kittens come down the screen, so their faces show.

## Behavior

- Left and Right steer, Up goes faster and Down brakes. Ramps work by themselves, and a tray in the air passes over whatever is below.
- A tree, a rock or a goose tips the kitten off. It costs time, never the run, and the tray cannot be tipped again for a moment afterwards.
- Passing between two flags gives 10 points times the skill level and a burst of speed.
- Deep snow beside the course slows a tray to a stop, and it can always be steered out.
- Places earn 500, 350, 240, 150 and 80 points, times the skill level.
- Skill 1 asks only that the player finishes. Skills 2 to 5 ask for 1, 2, 3 and 3 kittens to be beaten. Falling short costs one of three spare trays and runs the same mountain again.

## Design Decisions

### 1. The course is built around a line that can be skied

**Decision:** The game lays a clear line down the mountain first, and puts trees, rocks and geese beside it.

**Why:** Every course can then be finished without a fall, at every skill.

### 2. The others never catch up by magic

**Decision:** Each kitten has its own speed, and none goes faster because the player is ahead. At skills 1 and 2 they wait a little for a player far behind.

**Why:** A lead that is taken away again feels unfair.

**Tradeoff:** A strong player at a low skill races alone.

### 3. A bumped tray is spared

**Decision:** For 0.7 seconds after a bump, a tray cannot be tipped off.

**Why:** Most falls in trial games followed a shove into a tree, which the player could do nothing about.

### 4. Kittens slide towards the player

**Decision:** The course runs down the screen. Views from behind the kitten and from above were built too, and are kept as the local tags `tea-tray-derby-chase` and `tea-tray-derby-peaks`.

**Why:** The player chose it. It shows the kittens' faces.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-010 (River Hop), whose kittens began this cast
