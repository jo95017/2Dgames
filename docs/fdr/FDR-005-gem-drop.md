# FDR-005: Gem Drop

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

Swap neighbouring gems to line them up, through seven levels, to win back the jewels of a crown. Mouse or keyboard.

## Behavior

- Three in a row clear at skills 1 to 3, and four in a row are needed at skills 4 and 5.
- Levels ask for gems of a colour, for ice to be broken, or for keys to be brought to the bottom.
- Each level allows a number of moves. Running out costs a heart, and the level starts again. Below skill 5 each new try has a few more moves.
- A swap that matches nothing slides back and costs nothing.
- Bigger matches make special gems, which clear a line, burst, or clear a colour.
- A possible move is shown after a pause: 4 seconds at skill 1, 18 at skill 5.
- There is always a possible move. A stuck board shuffles itself at no cost.

## Design Decisions

### 1. Moves, not a clock

**Decision:** Nothing runs out while the player thinks. At skills 4 and 5 quick moves in a row earn more, but slow ones lose nothing.

**Why:** A child of 6 needs time to look.

**Tradeoff:** Little sense of hurry.

### 2. Four in a row at the top skills

**Decision:** Skills 4 and 5 ask for four, with fewer colours.

**Why:** It makes the same board a different puzzle instead of only a shorter one.

**Tradeoff:** A habit learned at skill 3 has to be unlearned.

### 3. Any move at all usually wins at skill 1

**Decision:** The number of moves was set by watching players made of code: one that swaps at random, and one that thinks.

**Why:** A small child will take whatever swap they see first.

**Tradeoff:** Skill 1 asks little of an adult.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
