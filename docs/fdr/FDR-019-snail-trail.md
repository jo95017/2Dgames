# FDR-019: Snail Trail

**Status:** Active
**Last reviewed:** 2027-01-01

## Overview

A drawing puzzle in the manner of turtle graphics. The player types a programme in a very small language, presses play, and a snail draws it in silver on a garden patio. The snail is a vain artist in a beret. A beetle reviews him, a ladybird holds up the picture to copy, and three lettuces hope for the best. A keyboard on the screen does all that the real one does.

## Behavior

- `F5` is forward 5, from 1 to 9, and `F` is 1. `R` and `L` are turns of 90 degrees, and `R45` is 45. `4(F5R)` does what is in the brackets 4 times.
- Brackets come at skill 4, and brackets inside brackets at skill 5. Each skill has its own turns.
- Nothing is drawn until the programme is played, at any skill.
- A programme that makes no sense is not played. The first thing wrong with it is marked, with the reason, and it costs no try.
- A game is ten pictures. Each is right when the trail covers all of it and nothing else. Going over a line twice is fine, and any programme that draws it will do.
- After a wrong try the trail stays on show, the code that first went astray is marked, and the programme is kept.
- At skill 1 tries have no limit. From skill 2 each picture has six. Running out costs one of three lettuces and brings another picture.
- A picture earns 100 points, 40 for each of the first three tries not needed and 10 for each space left, times the skill level. Each letter or bracket takes a space, and numbers are free.
- Clear must be pressed twice.
- On the first picture at skill 1, a glove points to the next key.

## Design Decisions

### 1. A typed language, not a list of orders

**Decision:** The player types code such as `F5RF2RF3` and then plays it. The first version had a list of orders with a dial, numbers to pick and a cursor, and at skill 1 the snail drew each order as it was written.

**Why:** The player found the list too fiddly, and asked for a programming language with a keyboard on the screen.

**Tradeoff:** Code must be read and typed, which is harder for a small child. The pictures on the keys and the glove help.

### 2. Digits before a bracket are shared

**Decision:** In `R454(` the turn is 45 and the brackets are done 4 times. Turns marked on the dial are tried first, and then the longest turn that is allowed.

**Why:** The number of times stands before its bracket, as the player approved it, so it can touch the number of a turn. The screen shows the two apart, in different colours.

**Tradeoff:** At skill 5 a few unusual pairs cannot be written next to each other.

### 3. A turn is how far the snail turns

**Decision:** The code and the dial use the angle away from straight on, not the corner that the trail is left with.

**Why:** It is what the snail does, and it makes the turns round a closed shape add up to 360.

**Tradeoff:** A triangle with corners of 60 degrees needs turns of 120, which surprises people at first.

### 4. The programme is short enough to need brackets

**Decision:** At skills 4 and 5 the programme has one space more than the answer that comes with the picture, and no picture there fits without brackets.

**Why:** Brackets are then something the player needs, not something the game asks for.

### 5. The snail is seen from above

**Decision:** The patio is flat to the eye, with no tilt.

**Why:** Angles and lengths on the screen are true, so they can be judged by eye.

### 6. An artist in a garden

**Decision:** The player chose this look from three. The others are kept as the local tags `snail-trail-moonlit` and `snail-trail-window`.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-011 (Robot Orders), which is also programmed, with a list of orders
