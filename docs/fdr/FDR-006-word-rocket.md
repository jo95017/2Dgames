# FDR-006: Word Rocket

**Status:** Active
**Last reviewed:** 2026-12-29

## Overview

A guessing game in place of hangman: right letters build a rocket, and the finished word launches it. Keyboard or mouse.

## Behavior

- A journey is eight launches. Each needs one word, and no word comes twice in a game.
- Each right letter adds to the rocket. Each wrong one takes one from the countdown.
- If the countdown runs out the launch is rained off, the word is shown, and a spare launch is used. The game ends when none is left.
- Skills 1 and 2 give the first letter, and skill 1 has pictures for clues. Skill 5 has long words, five wrong letters and only the kind of word as a clue.
- At skills 1 to 3 a few wrong letters in a row bring a hint.
- A letter already used costs nothing.

## Design Decisions

### 1. A rocket, not a hanging

**Decision:** Success builds something and failure is only rain.

**Why:** The user asked for a kinder theme. Every right letter also shows progress.

**Tradeoff:** Failure carries less weight, so the countdown has to supply the tension.

### 2. Every word has a clue

**Decision:** A picture at skill 1, and words above it.

**Why:** Bare letter guessing rewards letter counts over knowing words. From skill 3, reciting the commonest letters never wins.

**Tradeoff:** Each new word needs a clue that makes sense. An early one, AT SCHOOL for paint, did not.

### 3. Letters repeated by mistake are free

**Decision:** Pressing a used letter does nothing.

**Why:** A child's slip should not cost a try.

**Tradeoff:** None worth noting.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
