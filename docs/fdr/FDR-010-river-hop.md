# FDR-010: River Hop

**Status:** Active
**Last reviewed:** 2026-12-30

## Overview

A hopping game. Twenty-five kittens, five at each of five farms, cross four farm tracks and a river to reach their baskets. Keyboard only.

## Behavior

- One press of an arrow or W, A, S or D is one hop. Holding a key does not run on. A key pressed in the air counts on landing.
- Tractors, geese and wheelbarrows go along the tracks. Logs, lily pads and turtles float down the river and carry whoever stands on them, over the edge if need be.
- A bump or a splash sends the kitten back to the start and uses one of nine lives. The kitten is dizzy or wet, and never hurt.
- Reaching a row for the first time scores, and so does each kitten home, with more for a quick crossing. Hopping back and forth scores nothing.
- Skill 1 has slow traffic and wide gaps, and trouble on the river goes back only to the middle grass. Skills 1 and 2 have no clock.
- Skill 3 adds a clock and turtles that dive. Skill 4 adds a dog that patrols the middle grass from the second farm on.

## Design Decisions

### 1. Everything moves by a rule of its own

**Decision:** Where each thing is depends only on the time since the farm opened.

**Why:** The game can look ahead. It searches for a way home before it shows a farm, and draws another if there is none.

**Tradeoff:** Nothing in a farm can react to the player.

### 2. The sun or the moon lies in the river

**Decision:** Each farm is seen from above and has no sky, so its one big idea is the light in the water, with ground and hedges in colours to match.

**Why:** It keeps the poster look that the player chose for Legion Bridge.

**Tradeoff:** Things on the river cross strong bands of colour, so each has a light and a dark side.

### 3. A kitten looks round when it waits

**Decision:** A kitten going up the picture is seen from behind, and turns to face the player after a second or two of standing still.

**Why:** Otherwise its face would hardly be seen.

**Tradeoff:** None worth noting.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-009 (Legion Bridge, which shares its look)
