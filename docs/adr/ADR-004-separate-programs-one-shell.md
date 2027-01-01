# ADR-004: Separate programs over one shared shell

**Date:** 2026-12-29

**Status:** In force, except that on the Mac all of the games share one version and one release: see
[ADR-005](ADR-005-one-mac-package.md) (2027-01-01)

**Character:** concrete for the separate programs, provisional for the shell

## Context

The set is growing from one game to seven. The player asked for each game to have its own
desktop icon and its own releases. Every game needs the same window loop, title menu, high scores, pause sheet,
endings, captures and packaging.

## Decision

- Each game is its own program, package and icon, with its own version numbers and releases.
  The tag `clean-plate-v0.1.0` releases Clean Plate and nothing else.
- `src/shared/run.rs` holds the window loop, including the new buffers that ADR-003 depends on.
- `src/shared/arcade.rs` holds the screens around a game. A new game supplies its rules and
  pictures as an `Act`.
- Storm Petrel uses the loop and the shared sheets, but keeps its own way between screens,
  which was written first and works.

Swap cost: a game can leave the shell by implementing `run::Show` itself, as Storm Petrel does.

## Consequences

- A change to the shell reaches every new game at once.
- Each package holds its own copy of the shared code, a few megabytes in all.
- GitHub has one "latest" release for the whole repository. Storm Petrel's link has always used
  it, so only Storm Petrel's releases may take it. Every other game also has one release named
  after it, such as `clean-plate`, whose package each new version replaces.
- A change to shared code reaches a game's players only at that game's next release.
