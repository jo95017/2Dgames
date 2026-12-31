# FDR-009: Legion Bridge

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

A sums game. A Roman legion builds six bridges, a stone for each right answer, with barbarians close behind and after its lunch. Keyboard or mouse.

## Behavior

- Each bridge takes ten stones. The legion marches over a finished one, and three Roman numerals follow for extra points.
- A wrong answer lays no stone and brings the barbarians a step nearer. The right answer is shown, and that sum returns later on the same bridge.
- Barbarians who arrive take the lunch. A spare is used and the bridge starts again, without the points its stones had earned. The last raid takes no points. The game ends when no spare is left.
- No answer is negative, a fraction or over 200. No sum appears twice on a bridge, except one that was missed.
- Skills 1 and 2 have no clock. From skill 3 the barbarians also creep forward.
- Skill 1 shows apples to count.

## Design Decisions

### 1. The right answer is shown, and the sum comes back

**Decision:** After a mistake the game shows the answer and waits, then asks that sum again later.

**Why:** A child learns the fact at the moment of missing it, and gets the pleasure of beating it.

**Tradeoff:** A bridge with many mistakes takes longer.

### 2. The look of a travel poster, in jewel colours

**Decision:** Hard-edged planes of light drawn by code, with one big picture and one light for each river.

**Why:** Flat figures looked like cut paper, and pictures rendered from 3D models looked like oil paintings beside the other games. Three drawn styles were then built and compared, and the player chose this one with the colours of another.

**Tradeoff:** A frame uses about 40,000 corners, as many as have been measured at full speed on a Raspberry Pi, so there is little room for more detail.

### 3. Funny barbarians who want lunch

**Decision:** They carry dinner forks and steal a picnic.

**Why:** The set is for young children, and nobody in it gets hurt.

**Tradeoff:** None worth noting.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-006 (Word Rocket, which shares its kindness to mistakes)
