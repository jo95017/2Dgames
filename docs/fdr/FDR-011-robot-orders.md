# FDR-011: Robot Orders

**Status:** Active
**Last reviewed:** 2026-12-30

## Overview

A first go at programming. The player writes a list of orders, and a robot carries it out exactly, in each of ten rooms. Keyboard or mouse.

## Behavior

- The robot must reach its charger, from skill 2 with every bolt. It stops as soon as it has, and any orders left do not matter.
- The order being carried out lights up. If the robot runs into something it sits down, says why and returns to the start. The list stays, with the order that went wrong marked.
- Skills 1 and 2 have an arrow for each direction. From skill 3 the robot goes forward and turns.
- Skill 4 adds Repeat. No room there can be solved in the spaces given without it.
- Skill 5 adds a door with a switch, and a second list that the first can call. The second may not call itself.
- Tries are unlimited at skill 1. From skill 2 there are six for each room. Running out costs one of three batteries and brings a different room.
- There is no clock. A robot given more than 300 orders gets tired and sits down.

## Design Decisions

### 1. At skills 4 and 5 the list comes before the room

**Decision:** The game makes up a list with a Repeat or a call in it, and builds the room round the path that the list takes. At skills 1 to 3 it strews walls and searches for the shortest list.

**Why:** A room that needs a Repeat would hardly ever turn up by chance.

**Tradeoff:** The path to take is often plain to see, so the puzzle is how to write it briefly.

### 2. A Repeat is a pair of brackets

**Decision:** A Repeat goes in together with its End, and the cursor lands between them.

**Why:** What is repeated can be seen, and one can go inside another.

**Tradeoff:** It takes two spaces of the list.

### 3. The robot turns to face the player when it goes wrong

**Decision:** It sits down facing out of the picture, with a face to suit the reason.

**Why:** A child who reads little can still tell a wall from a list that was too short.

**Tradeoff:** The robot no longer shows the way it was going, so an arrow on the floor does.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-009 (Legion Bridge) and FDR-010 (River Hop), which share its look
