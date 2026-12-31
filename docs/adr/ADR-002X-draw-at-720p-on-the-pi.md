# ADR-002: Draw at 1280x720 on the Raspberry Pi

**Date:** 2026-12-29

**Status:** Replaced by [ADR-003](ADR-003-draw-at-1080p-everywhere.md) (2026-12-29)

**Character:** provisional

## Context

The game should hold 60 frames a second on a Raspberry Pi 5 with a 1920x1080 screen. These
were measured there with `--stats`, full screen, in play:

| Version | Drawn at | Frames a second |
|---|---|---|
| v0.1.3 | 1920x1080 | 53.6 |
| v0.1.3 | 1280x720 | 60.0 |
| v0.1.4, finish merged into the copy to the window | 1920x1080 | 55.2 |
| v0.1.5, drawn straight into the window | window size | 45.9, with the 60 cap lifted |
| v0.1.5 | 1280x720 | 60.0 |

## Decision

Superseded by [ADR-003](ADR-003-draw-at-1080p-everywhere.md).

Draw at 1280x720 by default on 64-bit ARM Linux and enlarge the picture to the window. Other
computers keep 1920x1080. The player judged the softer picture hardly noticeable.

Drawing straight into the window was removed: it showed no gain.

Swap cost: one constant in `src/shared/options.rs`.

## Consequences

- `--render-scale 1.5` still gives the sharper picture, at about 55 frames a second.
- Why 1920x1080 is slow is not proven. The time to prepare a frame rises from 1.7 to over 7
  ms there for the same shapes, which suggests waiting for the graphics chip. miniquad
  refills the same vertex buffers every frame, so that is the first place to look.
- Every 64-bit ARM Linux computer gets the lower resolution, not only a Raspberry Pi.
