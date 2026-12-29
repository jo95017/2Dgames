# ADR-004: Separate programs over one shared shell

**Date:** 2026-12-29

**Character:** concrete for the separate programs, provisional for the shell

## Context

The set is growing from one game to seven. The player asked for each game to have its own
desktop icon. Every game needs the same window loop, title menu, high scores, pause sheet,
endings, captures and packaging.

## Decision

- Each game is its own program, package and icon. One release carries all the packages.
- `src/shared/run.rs` holds the window loop, including the new buffers that ADR-003 depends on.
- `src/shared/arcade.rs` holds the screens around a game. A new game supplies its rules and
  pictures as an `Act`.
- Storm Petrel uses the loop and the shared sheets, but keeps its own way between screens,
  which was written first and works.

Swap cost: a game can leave the shell by implementing `run::Show` itself, as Storm Petrel does.

## Consequences

- A change to the shell reaches every new game at once.
- Each package holds its own copy of the shared code, a few megabytes in all.
- Every release must build every game, because the README's links ask for the latest release.
