# FDR-015: Museum Night I, II and III

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

Three platform games with one set of rules. In each, the player gathers seven bones in each of eight halls, and each hall's bones build a dinosaur. Number I is a watchman's round, II a sleepover in a doll's house, and III a museum where the exhibits are awake.

## Behavior

- A hall is one screen of floors, ladders and gaps. It is done when every bone is found. The skeleton is then shown with its name and one fact until a key is pressed.
- The player walks, climbs and jumps. A jump rises through floors from below. A jump pressed just after leaving an edge or just before landing still counts.
- Suits of armour walk to and fro on their floors. Touching one costs a torch, and the player wakes at the door. Bones already found stay found. There are seven torches at skill 1 and five after that.
- From skill 2 a fall of more than one storey costs a torch. From skill 3 there are lifts where there were ladders. From skill 4 a goose honks and then flies across at the height the player was at. At skill 5 each hall has 150 seconds.
- Every bone can be reached from everywhere a player can get to, in all 24 halls and at every skill.
- The 24 halls and 24 dinosaurs are all different. The player's figure stands beside each skeleton at true scale.

## Design Decisions

### 1. Three games, not one with three looks

**Decision:** Each has its own program, icon, scores and release. They share the rules in `src/museum_night/` and the title's lettering, and what every game shares.

**Why:** All three versions made for comparison were liked, and the player asked for a trilogy (31 December 2026).

**Tradeoff:** A new kind of drawing has to be made three times.

### 2. Halls are drawn by hand, as letters

**Decision:** `plans.rs` holds each hall as 15 lines of 32 letters. A lift's shaft is a ladder in the same place where the skill has no lifts.

**Why:** A hall can be read and changed at a glance, and one drawing serves all five skills.

**Tradeoff:** Floors stand only at multiples of 40 units.

### 3. A bump costs a torch, never a bone

**Decision:** The player goes back to the door, and keeps every bone.

**Why:** Small children lose heart when work is undone.

**Tradeoff:** A careless player can finish a hall by spending torches.

### 4. A test finds the way

**Decision:** The code that plays the game for tests maps each hall by trying every short move from every place. A test fails if any bone cannot be reached from any place on the map.

**Why:** It is easy to draw a hall with a trap in it. A slow hall shows too: the Mask Room was given ledges after the coded player waited minutes for armour to pass.

**Tradeoff:** The coded player sometimes dithers on a ladder where a person would not.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-014 (Creature Detective), whose facts also come from Wikipedia
