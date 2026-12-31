# FDR-012: Tile Palace

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

A sliding-tile puzzle. The player mends six pictures of a vain queen's life, watched by the Queen and a mole who lays tiles. Keyboard or mouse.

## Behavior

- An arrow slides the tile beside the gap that way. A click slides every tile between the gap and the one clicked, if they are in line. Each tile slid is one move.
- Skills 1 and 2 are 3x3, and skills 3 to 5 are 4x4. Tiles are numbered at skills 1 to 3.
- Every shuffle can be solved, and none starts nearly solved. A new wall is shown whole before it is shuffled, and the finished picture stays at the side.
- A hint shows one good move and stays until a tile moves. It is free at skill 1, and costs 10 points times the skill level after that.
- From skill 3 a wall allows five or six moves for each one the hints would need. Skill 5 also has a clock. Running out costs one of three trowels and brings a new shuffle.
- A mended picture moves for a few seconds.

## Design Decisions

### 1. Hints solve a 4x4 wall a few tiles at a time

**Decision:** The top row goes home first, then the left side, then the rest, each part by its own shortest way. A 3x3 wall is solved whole.

**Why:** It takes a millisecond or so, and it is how a person learns to do it. Each part is brought one move nearer every time, so hints can never go round in circles.

**Tradeoff:** The hints are not the shortest way, so a clever player can use fewer moves. They earn no extra for it.

### 2. A wall can always be finished by hints alone

**Decision:** Hints are never refused and never cost a trowel.

**Why:** A child must not be left stuck.

**Tradeoff:** A win can be had without thinking, so points for a wall done that way fall to the least there are.

### 3. Pictures are drawn as they are at one moment, then cut

**Decision:** Each picture is a drawing that depends on time. Its first moment is cut into tiles once, and a mended wall carries on from there.

**Why:** The picture comes to life with no visible join, and tiles need no textures.

**Tradeoff:** The scenes are near the limit of what a Raspberry Pi can draw. A test counts the corners of every wall.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-011 (Robot Orders), which shares its look
