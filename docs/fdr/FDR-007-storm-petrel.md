# FDR-007: Storm Petrel

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

Fly a jump jet from a carrier, across a hostile island chain and back to the ship. It was the first game, and has a look and menus of its own.

## Behavior

- The route has five stages: sea, shelf, caldera, harbour and storm.
- The jet lifts off and lands upright. The landing needs a slow approach over a moving deck.
- There are three aircraft and three pilots. Ejecting loses the aircraft but saves the pilot, who carries on close by and is worth points at the end. A crash loses both, and starts the stage again.
- Rounds and bombs never run out at skills 1 and 2. From skill 3 each aircraft carries 400 rounds and 40 bombs, and the cannon can overheat.
- A bombsight marks where a bomb dropped now would land and frames what it would hit.
- The fuel gauge shows what getting home will take at the present throttle.
- Missiles fly straight at where the jet was heading when they were fired. Flying low or behind a peak hides it from radar.
- Targets that fire back are worth more than harmless ones, and quick kills multiply points.

## Design Decisions

### 1. Threats are over once passed

**Decision:** Fighters come from ahead and hold their course, missiles never turn, and nothing fires backwards.

**Why:** The user asked for real threats that are over once passed. Being shot from behind cannot be seen coming.

**Tradeoff:** Speed is a way past many threats, though someone who never fires scores under a tenth of a good player.

### 2. Unlimited ammunition at skills 1 and 2

**Decision:** A beginner may hold the trigger down.

**Why:** The user asked for it. Counting rounds is one worry too many while learning to fly.

**Tradeoff:** Spraying outscores careful flying at those two skills. From skill 3 it does not.

### 3. Nothing gets tougher past skill 3 except the enemy

**Decision:** Skills 4 and 5 have more enemies that aim better and fire faster, but hits hurt no more.

**Why:** With harder hits as well, those skills could not be won.

**Tradeoff:** The step up is in attention, not in staying power.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (keeps its own way between screens)
