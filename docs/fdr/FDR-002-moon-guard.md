# FDR-002: Moon Guard

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

A classic invaders game: a cannon defends a moon base from marching rows. The user asked for a proper one, played straight.

## Behavior

- There are eight waves, each a different formation, and then a mothership with an escort.
- Invaders march sideways, step down at the edges, and quicken as they fall in number.
- Skill 1 has five cannons and up to five shots in flight. Skill 5 has three cannons and two shots.
- Invaders that reach the ground end the game. At skill 1 they cost a cannon instead and are thrown back up.
- Shields crumble from both sides, a piece at a time, and are whole again at each wave.
- A bonus ship crosses now and then, five times in a wave at most. Shot, it drops a double shot, whole shields, a slow march or a spare cannon.
- From skill 3, hawks leave the line and dive, after a warning.

## Design Decisions

### 1. Reaching the ground is forgiven at skill 1

**Decision:** It costs one cannon, not the game.

**Why:** A young child loses track of the lowest row, and an instant end feels unfair.

**Tradeoff:** Without another limit a game at skill 1 could go on for ever; see the next decision.

### 2. Five bonus ships in a wave

**Decision:** No more come until the next wave.

**Why:** A cannon parked in a corner with Space held earned spare cannons as fast as it lost them, and scored 1.8 times what a good player did in 40 minutes, without end. A steady player made of code never saw more than four in a wave.

**Tradeoff:** A slow wave late in a game may run out of help.

### 3. Powers that suit the moment

**Decision:** A ship carries repairs only when shields are worn, and a spare cannon only when one has been lost.

**Why:** A power that does nothing is a let-down.

**Tradeoff:** Less surprise.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-001, FDR-003
