# FDR-001: Playground Tag

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

Five children play tag in a playground, one of them the player. It is for one player, from 6 or 7 years old at skill 1 to a grown-up at skill 5.

## Behavior

- There are five playtimes in five different open playgrounds. Each lasts 60 to 75 seconds by skill, or until the last marble is gathered.
- While somebody else is it, the player gathers marbles. While the player is it, they gather nothing and must tag someone.
- Being it passes on by touch. Whoever is tagged counts to three before chasing.
- A player who stays within a small area is noticed, and whoever is it comes for them: after 7 seconds at skill 1, and 2 seconds at skill 5.
- Stars are lives: 6 at skill 1, 3 at skill 5. Being tagged costs one. So does being it for too long, or being it when the bell rings. A playtime that ends well gives one back.
- The player can dash, then must rest. A treat that turns up now and then gives five seconds of speed.
- The other four have fixed natures: a sprinter who tires, a careful one who keeps away, a follower, and a daydreamer.
- All five children can be named, in up to eight letters. The player is THOMAS until renamed. Names are kept on that computer only.

## Design Decisions

### 1. An open playground, not a maze

**Decision:** Children run in any direction round scattered things. No spot has a long way round to it.

**Why:** The first version was a maze. The user found it too easy to wait where whoever was it had far to run. In play by code, someone who only drifted away was caught once in two hours at skill 1.

**Tradeoff:** Less of a puzzle in the route. The interest has to come from the children's natures and the marbles.

### 2. Whoever is it notices a player who hangs about

**Decision:** Staying in one small area for a few seconds makes the player the target, whoever is nearer.

**Why:** A player with no reason to move is a player with no game. With both changes, the same drifter is caught about every 30 seconds at skill 1 and every 12 at skill 5.

**Tradeoff:** A child who stops to think is chased. The seven seconds at skill 1 allow for that.

### 3. The player is always a little faster

**Decision:** No child who is it runs as fast as the player at the same skill.

**Why:** Being caught should come from being cornered or not looking, not from being outrun.

**Tradeoff:** A good player on the move is hard to catch, so the marbles must draw them into danger.

### 4. Nobody picks on a beginner

**Decision:** At low skills others are chased first, and there is a spell of peace after the player is tagged or passes it on.

**Why:** Being it again and again is the least fun part of real tag.

**Tradeoff:** Skill 1 can feel gentle to an adult.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-002 and FDR-003 also guard against a player who stays put
