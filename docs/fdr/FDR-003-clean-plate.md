# FDR-003: Clean Plate

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

A cartoon plate glides up a dinner table, shooting bins at treats and catching vegetables. It is bright and simple enough for a child who cannot read yet.

## Behavior

- Five courses of about a minute each are followed by a wedding cake to take apart. The second, third and fourth courses bring a new food, and the fifth a thieving mouse.
- Vegetables are caught by touch and pile up. A lunchbox banks the pile, and a bigger pile is worth more for each vegetable.
- Treats are shot. One that lands on the plate cracks it and spills half the pile. Skill 1 has five plates, skills 3 to 5 have three.
- A bin that hits a vegetable wastes it and ends the run of points. Missing something never costs a plate.
- There is always a way through without firing.
- Holding Space keeps firing at skills 1 and 2 only.
- From skill 3 sudden moves can topple a tall pile, and ice cream melts into slippery puddles.
- Once the cake has stood for two minutes it serves treats alone, and they are worth nothing.

## Design Decisions

### 1. Shooting and catching pull against each other

**Decision:** The same shot that clears a treat wastes a vegetable.

**Why:** Holding fire down should not be the best way to play.

**Tradeoff:** A child firing wildly scores little, though at skills 1 and 2 they can still win.

### 2. The cake stops paying after two minutes

**Decision:** Its vegetables end and its treats lose their worth. The cake can still be beaten.

**Why:** The cake lasts until it is binned, so leaving it standing scored for as long as anyone cared to. A steady player made of code finishes it in 16 to 72 seconds.

**Tradeoff:** Nothing on the screen announces it, except treats that score +0.

### 3. Nothing on the table but what matters

**Decision:** The tablecloth has no cutlery, drinks or napkins.

**Why:** The user found faded objects sliding by distracting: they looked like things to catch or shoot.

**Tradeoff:** A plainer table.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-001, FDR-002
