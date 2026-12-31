# FDR-013: Moon Cheese

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

A mouse in a drifting rocket clears eight patches of sky of their cheese. Keyboard only.

## Behavior

- Left and Right turn, Up thrusts and Space fires. The rocket drifts. It slows by itself at skill 1, a little at skills 2 and 3, and not at all after that.
- Everything that leaves one edge comes back at the other, except the cat, which crosses once.
- A big lump splits into two middling ones, those into two small ones, and a small one into three crumbs that last seven seconds.
- A lump, the cat or its wool costs one rocket. The mouse floats down unhurt, and a new rocket comes where nothing will hit it for a while, protected for a few seconds.
- The cat comes from skill 2. Its aim improves with the skill.
- Clearing a patch leaves four seconds to scoop up the last crumbs.

## Design Decisions

### 1. Most of the points are in the crumbs

**Decision:** Breaking a lump of any size is worth 5, and each crumb 25.

**Why:** Turning on the spot with the trigger held is a strong way to play this sort of game. The crumbs have to be flown to, so it pays badly.

**Tradeoff:** At skill 1 the lumps are so slow that spinning still gets a beginner through all eight patches, for about a quarter of the points. Stopping that would make skill 1 too hard for a small child.

### 2. Friend and foe have different edges

**Decision:** What can hurt has a dark edge. The rocket, its crackers and the crumbs have a pale one. Every lump must be at least three times as light as the brightest thing in its sky, by the measure used for readable web pages, and a test checks it.

**Why:** Eight cheeses look different from each other, so colour alone cannot say what is dangerous.

**Tradeoff:** The skies are darker in play than on the title.

### 3. The score lies behind the cheese

**Decision:** The score and the rockets left are drawn on the sky, and lumps pass in front.

**Why:** A lump hidden by the score would be unfair.

**Tradeoff:** The score cannot always be read.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-002 (Moon Guard), the other game in space; FDR-012 (Tile Palace), which shares its faces
