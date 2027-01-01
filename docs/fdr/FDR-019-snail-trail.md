# FDR-019: Snail Trail

**Status:** Active
**Last reviewed:** 2027-01-01

## Overview

A drawing puzzle in the manner of turtle graphics. The player writes a list of orders, and a snail draws it in silver on a garden patio. The snail is a vain artist in a beret. A beetle reviews him, a ladybird holds up the picture to copy, and three lettuces hope for the best. Keyboard or mouse.

## Behavior

- The orders are forward by 1 to 9 steps, turn left or right by an angle, and from skill 4 Repeat with its End.
- A game is ten pictures. Each is right when the trail covers all of it and nothing else. Going over a line twice is fine, and any list that draws it will do.
- After a wrong try the trail stays on show, the first wrong order is marked, and the list is kept.
- At skill 1 the snail draws each order as it is written, and tries have no limit.
- From skill 2 each picture has six tries. Running out costs one of three lettuces and brings another picture.
- A picture earns 100 points, 40 for each of the first three tries not needed and 10 for each space left in the list, times the skill level.
- Clear must be pressed twice.

## Design Decisions

### 1. A turn is how far the snail turns

**Decision:** The dial and the orders show the angle away from straight on, not the corner that the trail is left with.

**Why:** It is what the snail does, and it makes the turns round a closed shape add up to 360.

**Tradeoff:** A triangle with corners of 60 degrees needs turns of 120, which surprises people at first. The dial shows it before it is chosen.

### 2. The list is short enough to need Repeat

**Decision:** At skills 4 and 5 the list has one space more than the shortest answer given, and no picture there fits without Repeat.

**Why:** Repeat is then something the player needs, not something the game asks for.

### 3. The snail is seen from above

**Decision:** The patio is flat to the eye, with no tilt.

**Why:** Angles and lengths on the screen are true, so they can be judged by eye.

### 4. An artist in a garden

**Decision:** The player chose this look from three. The others are kept as the local tags `snail-trail-moonlit` and `snail-trail-window`.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-011 (Robot Orders), whose list and Repeat brackets this borrows
