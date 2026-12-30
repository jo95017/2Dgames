# FDR-008: Castle Cannon

**Status:** Active
**Last reviewed:** 2026-12-30

## Overview

Set an angle and a power, and fire pumpkins at an ogre's eight cardboard castles. Keyboard or mouse.

## Behavior

- A hit on the flag brings a castle down. Boxes knocked out on the way let those above, and the flag, drop.
- Angle and power are whole numbers and always on show. The last shot's path, angle and power stay marked until the next one lands.
- Each castle allows a set number of pumpkins. Running out uses a spare cart, and the castle is mended. The game ends when no cart is left.
- Five castles add a special second pumpkin, which bounces or splits into three.
- Skill 1 has big flags, no wind and dots for the start of the flight. Wind starts at skill 2, walls at 3 and riding flags at 4.
- There is no clock.

## Design Decisions

### 1. Nothing about a shot is left to chance

**Decision:** The same angle, power and wind always give the same path, and the wind holds for the whole castle.

**Why:** The player learns by changing one thing and comparing. Any luck in the flight would spoil that.

**Tradeoff:** Someone who writes the numbers down can repeat a shot, but each game draws new castles.

### 2. Each castle is solved before it is shown

**Decision:** The game tries about 1,100 shots at each castle it draws, and draws again unless at least six hit. It also refuses a castle that falls to the opening aim.

**Why:** Hills, walls and wind drawn at random can otherwise make a castle impossible.

**Tradeoff:** Drawing a castle takes a moment: 2 milliseconds at worst on the Mac, not measured on a Raspberry Pi.

### 3. Cardboard and pumpkins

**Decision:** The castles are boxes, and the ogre is only put out.

**Why:** The set is for young children, and nobody in it gets hurt.

**Tradeoff:** None worth noting.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
