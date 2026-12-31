# FDR-014: Creature Detective

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

The player finds a secret animal on a wall of 12 to 40 by asking questions with yes or no answers, through eight cases. Keyboard or mouse. The only typing is the player's first name, once.

## Behavior

- Before the first case the game asks for a first name of up to twelve letters, and from then on calls the player Detective Mia, say: on the title, on a plate on the desk, when a case is solved and at the end. It is kept on the computer in `name.txt`, beside the high scores. YOUR NAME on the menu changes it. Enter without a name goes on, and the game asks again before the next one.
- The questions stand in one list down the right-hand side. In a swapped case, which has no list, the detective's question and the answers lie along the foot.
- There are 155 animals and 57 questions. Each case offers 8 to 18 questions.
- Animals that no longer fit turn over by themselves up to skill 3. From skill 4 the player turns them over and back.
- A guess can be made at any time. A wrong one uses up a question and halves the points of the case. After the last question there is still one guess.
- Running out costs one of three magnifying glasses and brings a new wall.
- Every case can be solved for certain within its questions. The spare ones shrink from four at skill 2 to one at skill 5. Skill 1 allows every question on offer.
- In cases 3 and 6 the player thinks of an animal and the detective asks. "Not sure" is an answer. If no animal is left, the player shows which it was, and the detective names the answers that do not agree with the facts.
- The page at the end of a case shows the species and one fact about it.

## Design Decisions

### 1. An answer may be unclear, and is then never relied on

**Decision:** An answer is yes, no or unclear. A question is not offered in a case with an animal for which it is unclear.

**Why:** Some 130 of the 8,835 have no honest yes or no: whether a hedgehog is longer than a ruler, whether a koala chews the cud. The players know animals very well, and one wrong answer would spoil their trust in the rest.

**Tradeoff:** Some questions are seldom asked. Some pairs, such as the barn owl and the golden eagle, never share a wall, because no clear answer parts them.

### 2. Wikipedia is the source, and each answer names its article

**Decision:** The table records the article and the revision read for each answer. Questions are worded to have one true answer: "Does it spend any of its life in the sea?" and not "Does it live in water?".

**Why:** An answer that is doubted can be looked up as it was read.

**Tradeoff:** A few answers rest on judgement as well: that a cheetah is not good at climbing trees is one, since its article does not mention climbing.

### 3. An everyday name stands for one species

**Decision:** At skills 1 and 2 a "fox" is the red fox. The common northern European kind is meant where there is one, and the page at the end says so.

**Why:** To a small child a kind is one animal, but only a species has true answers.

**Tradeoff:** Some answers surprise. The lizard is the common lizard, which does not lay eggs.

### 4. The eyes are drawn apart from the portraits

**Decision:** Portraits are stored drawings, made again more simply where they are small. Their eyes are drawn anew in each frame.

**Why:** They look at the pointer, blink and take offence, for few corners, with 40 on the wall.

**Tradeoff:** A portrait must be drawn with room for its eyes.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-012 (Tile Palace), which also stores its pictures
