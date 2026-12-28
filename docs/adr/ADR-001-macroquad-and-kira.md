# ADR-001: macroquad for graphics and input, kira for sound

**Date:** 2026-12-28

**Character:** provisional

## Context

The project is a set of 2D games in Rust, developed on a MacBook and played on a
Raspberry Pi 5. They need sprites, custom shaders and sound whose pitch follows the
engine throttle.

## Decision

Use macroquad 0.4 for the window, drawing and input, and kira 0.12 for sound.

Bevy 0.20 was the acceptable alternative. macroquad was picked because it builds
quickly, uses OpenGL or OpenGL ES, and adds little work of its own to the Pi's GPU.
No published Pi 5 frame rates were found for either, so the last point is a
judgement, not a measurement.

macroquad's own sound feature (quad-snd) was not used because kira can change a
sound's pitch while it plays.

Swap cost: the engine reaches every file that draws, so changing it means rewriting
each game's drawing code. Game rules are kept free of it and would survive. Sound is
confined to `src/shared/audio.rs`.

## Consequences

- Each game supplies its own structure; there is no entity system or editor.
- Building on Linux needs the ALSA development package, for kira.
- Frame rate on a Pi 5 still has to be measured.
