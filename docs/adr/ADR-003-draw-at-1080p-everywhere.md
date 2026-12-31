# ADR-003: Draw at 1920x1080 on every computer

**Date:** 2026-12-29

**Character:** provisional

Supersedes [ADR-002](ADR-002X-draw-at-720p-on-the-pi.md).

## Context

ADR-002 drew at 1280x720 on the Raspberry Pi because 1920x1080 reached only about 55 frames a
second, for a reason not then known. The
[performance review](../private/recommendations/2026-12-29-performance.md) traced it to macroquad
refilling the same buffers several times a frame, which makes the Pi's graphics driver wait.
v0.1.8 replaces the buffers each time instead. Measured on a Raspberry Pi 5 with `--stats`,
full screen, in play, drawn at 1920x1080:

| Version | Frames a second | Time to draw a frame |
|---|---|---|
| v0.1.4 | 55.2 | 7.4 ms |
| v0.1.8 | 60.0 | 1.7 ms |

## Decision

Draw at 1920x1080 by default on every computer.

Swap cost: one constant in `src/shared/options.rs`.

## Consequences

- The Pi's picture is sharper, and no computer is a special case.
- It depends on `Ink::fresh_buffers` being called after every change of camera.
- The v0.1.8 run lasted about a minute, not a whole mission, so the busiest scenes may not
  have been measured. `--render-scale 1` still draws at 1280x720.
