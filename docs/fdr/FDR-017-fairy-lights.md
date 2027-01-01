# FDR-017: Fairy Lights

**Status:** Active
**Last reviewed:** 2027-01-01

## Overview

An untangling puzzle. The player moves lamps joined by straight wires until no wires cross, and lights eight tiny villages in a garden. Each lamp has a firefly in it, whose mood shows how its wires are doing. Keyboard or mouse.

## Behavior

- A wire glows when it crosses nothing. Another wire across it darkens both, and so does a lamp resting on it that is not its own. Wires change while a lamp is still in the hand.
- A move counts when a lamp is put down somewhere new. Putting it back costs nothing, and so does pausing with one in the hand.
- Two lamps never lie on top of each other. One put down on another goes to the nearest free place.
- Skill 1 has 5 or 6 lamps, and skill 5 has 18 to 22. From skill 3 some are nailed in place.
- From skill 4 moves are limited to 2.5 and then 2 for each loose lamp. Running out costs one of three fuses and brings a new tangle. Skills 1 to 3 cannot be lost.
- A hint shows a lamp and a good place for it, and stays until a lamp moves. It is free at skill 1, and costs 15 points times the skill level after that.
- At skill 1 a glove shows the first move of the first village.

## Design Decisions

### 1. The untangled layout comes before the tangle

**Decision:** The game draws lamps and wires that do not cross, then scatters the loose lamps, never near a place where another lamp began.

**Why:** Every tangle can then be undone, in no more moves than there are loose lamps. Nailed lamps stay where they were in the first layout.

**Tradeoff:** None for the player, who may find any other answer.

### 2. Hints lead back to the first layout, unless one move will do

**Decision:** A hint looks for a single move that finishes the village. If there is none, it sends a lamp home.

**Why:** It takes well under a millisecond on a Mac, and can never go round in circles.

**Tradeoff:** A player who is close to an answer of their own may be told to move lamps that are well placed.

### 3. A tangle must need some work

**Decision:** A tangle that the hints would undo in very few moves is thrown away: 3 is the least at skill 1, and 11 at skill 5.

**Why:** Some tangles of 11 lamps came undone in three moves.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-012 (Tile Palace), whose hints set the pattern
