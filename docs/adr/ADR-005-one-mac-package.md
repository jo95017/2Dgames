# ADR-005: One Mac package holding every game, with one version

**Date:** 2027-01-01

**Status:** In force

**Character:** concrete for one package with a separate app for each game, provisional for how it
is signed and published

**Revises:** [ADR-004](ADR-004-separate-programs-one-shell.md), first point of the decision: "with
its own version numbers and releases", and that a tag "releases Clean Plate and nothing else"

## Context

The player asked for the games on a Mac through Homebrew, as one package containing all of them.
ADR-004 gives each game its own versions and releases, which suits the Raspberry Pi: its
installer fetches games one at a time. Homebrew installs, updates and removes a package as a
whole, so a package of every game needs one version.

A child opens a game by its icon, and macOS warns about any app that Apple has not notarised.

## Decision

- On the Raspberry Pi, ADR-004 stands: each game has its own version numbers and releases.
- On the Mac there is one package, `2d-games`, holding every game as an app of its own in one
  folder, `2D Games`, in Applications. It is a Homebrew cask that installs the folder (a
  `suite`), in the existing tap `jo95017/homebrew-tap`.
- The package has one version number, which has nothing to do with the games' own. The tag
  `mac-1.0.0` releases version 1.0.0 of the whole collection. It has no `v`, so that neither
  GitHub nor the Raspberry Pi installer takes it for a game.
- A Mac release is never the repository's "latest", which stays with Storm Petrel.
- Apple silicon only.
- GitHub builds, signs, notarises and publishes the package, and then updates the tap. The
  certificate is in a job of its own, which runs no one else's code.
- A published package is never replaced. A correction needs a higher version.

### The requirements

One command installs every game, and a child opens each by its own icon, with no warning from
macOS. Any other design would still have to do this.

### What is provisional

- **Apple silicon only:** Homebrew says it will stop running on Intel Macs in or after
  September 2027. Adding them means building each program twice and joining the two with `lipo`.
- **Signing on GitHub**, not on the player's own Mac: programs built there contain its user
  name in their file paths. Swap cost: `packaging/mac-sign.sh` runs on any Mac that has the
  certificate, but the workflow would need another way to receive the signed package.
- **A launcher app holding every game** was the other acceptable shape for one package. It
  would have to be written, and would hide the icons.

## Consequences

- A change to one game reaches Mac players only with a release of the whole collection, and
  every update downloads all of it: about 80 MB in January 2027.
- A new game joins the package by having a folder in `packaging/` with a title and an icon.
- Homebrew owns the folder. Uninstalling deletes anything else that was put in it. High scores
  are kept elsewhere.
- One game that does not start stops the release of them all.
- Releasing needs a paid Apple developer account, and a certificate that has to be renewed.
- No game may be called `mac`.
