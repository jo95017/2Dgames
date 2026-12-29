# FDR-004: Brick Bounce

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

Bat and ball against eight walls of bricks and then a vault, with the mouse or the keyboard.

## Behavior

- Where the ball meets the bat decides where it goes. The same place always sends it the same way.
- Some bricks move, some are tough, some burst and take their neighbours, and some never break.
- Bricks drop gifts: a wide bat, three balls, a slow ball, a magnet or a net. At skills 4 and 5 there is also a quicker ball that makes bricks count double.
- Each brick hit before the ball returns to the bat is worth more than the last.
- Skill 1 has a wide bat, a slow ball that never speeds up, eight lives and a net that catches four misses. Skill 5 has three lives and no net.

## Design Decisions

### 1. The last bricks never drag

**Decision:** The ball bends slightly towards the last few bricks, and a spark helps if nothing is hit for a while.

**Why:** Chasing one brick for minutes is the dullest part of games like this.

**Tradeoff:** The ball does not always fly dead straight.

### 2. Gifts come from a shuffled bag

**Decision:** Every kind falls once before any falls twice.

**Why:** Pure luck can leave a child without the helpful ones.

**Tradeoff:** Someone who counts can tell what is left.

### 3. Nothing harmful falls at low skills

**Decision:** The one mixed blessing starts at skill 4.

**Why:** A young child catches everything that falls.

**Tradeoff:** Less to decide at low skills.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
