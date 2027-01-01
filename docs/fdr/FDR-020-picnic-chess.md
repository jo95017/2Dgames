# FDR-020: Picnic Chess

**Status:** Active
**Last reviewed:** 2027-01-01

## Overview

Chess for children and grown-ups, between Romans and barbarians. Nobody is hurt: a piece that is taken goes to sit at a long table and eat. The player is the Romans. It can be played against the barbarian chief or by two people, and there are six lessons. Keyboard or mouse.

## Behavior

- All the usual rules hold, with castling, en passant and promotion. A game is drawn by stalemate, by the same position three times, by fifty moves each with no capture or pawn move, or by too few pieces to win. The ending is explained in plain words.
- A move that is not allowed goes back, with the reason, and costs nothing.
- Skills 1 and 2 show where a piece can go, warn before a move that loses a piece, and let any number of moves be taken back. Making the same move again plays it in spite of the warning.
- Skill 3 shows where a piece can go and allows three moves back. Skill 4 only shows where it can go. Skill 5 gives no help.
- A win earns 300 points, and 10 for each pawn's worth of the player's own pieces still on the board. A draw earns 100. All are multiplied by the skill level.
- A lesson shows how its piece moves, and then is a small game with it. Lessons finished are marked on their page until the program closes. Neither lessons nor games for two are scored.

## Design Decisions

### 1. The chief is weaker at low skills, not slower

**Decision:** The barbarians answer after the same short wait at every skill. What changes is how far they look ahead and how often they miss things.

**Why:** A child should not wait, and should be able to win.

### 2. The warning follows exchanges on one square

**Decision:** Before a move at skills 1 and 2, the game works out only what the exchanges on the threatened square would lose.

**Why:** A full search took up to 834 ms on a Mac. This takes about 4 ms.

**Tradeoff:** A trap that takes several moves to close gets no warning.

### 3. The hat is the chess piece

**Decision:** Each piece is a big face under a hat with the outline of the usual chess piece. The player chose this look from three. The others are kept as the local tags `picnic-chess-meadow` and `picnic-chess-marble`.

**Why:** It is funny to a child and still plain to someone who knows chess.

### 4. The shared menu has other ways to start

**Decision:** LEARN and TWO PLAYERS stand in the menu under PLAY. The shared shell lets any game list such items.

**Why:** They are different games, and not settings.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-009 (Legion Bridge), the first game of Romans and barbarians
