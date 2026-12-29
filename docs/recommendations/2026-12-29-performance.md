# Performance review, 2026-12-29

Reviewed at commit 86ef8f0. Records: ADR-001 (keeps macroquad), ADR-002 (this follows up its
"first place to look"; adopting proposal 1 could lead to superseding it).

## Finding

One significant improvement is likely: stop the processor and the graphics chip waiting for
each other on the Raspberry Pi. Everything else measured is small.

## 1. The same buffers are refilled three times a frame

**Evidence, from source:**

- macroquad's `gl.draw()` starts again at its first vertex and index buffer on every call
  (`quad_gl.rs:679`). A frame makes three such calls that draw something: the scene, the words
  and instruments, and the copy to the window. All three refill the first pair.
- miniquad refills with `glBufferSubData` on part of the buffer (`gl.rs:1407`).
- Mesa 25.0.7's Pi driver treats a partial refill of a buffer in use as a reason to send all
  drawing that reads it to the chip at once (`v3d_map_usage_prep`, `V3D_FLUSH_ALWAYS`), then
  waits without limit for the chip to finish with it (`v3d_bo_map`).

**Consequences:**

- Processor and graphics chip take turns instead of overlapping, so their times add up.
- The canvas is drawn in two parts. The Pi must store it, then load it back for the second.

**Fits the Pi's measurements:** drawing calls take 1.7 ms at 1280x720 but over 7 ms at
1920x1080 for the same shapes. It also explains why v0.1.5, which drew straight into the
window, gained nothing: it still refilled the first pair for the scene and then the front.

**Not proven:** no Pi was used for this review, and the Pi's Mesa version was not checked.

**Proposal:** give each of the three stages new buffers. macroquad's
`gl_set_drawcall_buffer_capacity` already replaces them, so it is one short function in
`src/shared/ink.rs`, called straight after each `set_camera` or `set_default_camera` in
`src/bin/storm-petrel.rs` and `src/shared/stage.rs`. On the Mac it gives byte-identical
pictures at 20, 60 and 100 s, and costs about 0.2 ms a frame: 1.50 ms against 1.30 ms to
draw, averaged over three alternated runs each. The Pi has to gain more than it costs there.

**Test:** on the Pi, `--fullscreen --stats --render-scale 1.5`, before and after, without
`--capture`. Before is 55.2 frames a second, about 18.1 ms a frame; 60 needs 16.7 ms. If it
reaches 60, the Pi can return to the sharper picture.

If it helps but falls short, the next step is for `Ink` to draw through miniquad itself:
12 bytes a corner instead of 40, a set of buffers used in turn, and no texture read for each
pixel. That is a larger change and should wait for the result.

## 2. Uneven motion at 60 frames a second

`Stage::steps` runs whole 1/60 s steps from measured frame time. When frame times wobble
around a step boundary, some frames show no movement and others show two steps. A model with
a 59.95 Hz screen gives:

| Wobble (standard deviation) | Frames with 0 steps | With 2 steps |
|---|---|---|
| 0.5 ms | 1.6% | 1.7% |
| 1 ms | 3.3% | 3.4% |
| 2 ms | 6.7% | 6.8% |

`--stats` would not show this. The Pi's real wobble is unknown.

**Proposal:** count 0-step and 2-step frames in `--stats` first. If the Pi shows them, round
a frame time that is close to 1/60 s to exactly that.

## 3. The speed figures mislead in two ways

- `--capture` draws an extra full-size copy every frame (`stage.rs`, `print`). The uncapped
  Pi test in GitHub issue #1 used it, so its split into 5, 7 and 6 ms is unreliable.
- "ms to draw a frame" includes waiting for the graphics chip, and leaves out the wait for
  the third refill, which happens after the clock stops.

## Measured and not worth changing for speed

Whole missions flown by the autopilot on the Mac, without a window. A Pi is slower, so use
these as proportions.

| Part | Skill 1 | Skill 5 |
|---|---|---|
| Rules and effects, one step | 0.9 µs | 1.2 µs |
| Bombsight, one frame | 0.5 µs | 0.6 µs |
| Building one picture | 240 µs | 234 µs |

Of the 240 µs: clouds 62, instruments 59, near and far ridges 43, effects 28, everything else
under 15 each. An average frame has 29,300 corners and 41,100 triangles.

- **Overdraw** is 2.7 layers of the picture, which is low. Hiding covered shapes would gain
  little, as removing a pass did in v0.1.4 (about 0.5 ms).
- **Compiler settings:** full link-time optimisation with one code unit built pictures 2 to
  3% faster. Tuning for the processor added nothing on the Mac; the Pi was not tried.
- **Clouds and instruments** could be simplified: 39% of all triangles cover less than one
  unit of the 1280x720 picture. Worth doing only if the Pi still falls short after proposal 1.
- **Starting up:** decoding the 24 sounds takes 143 ms one after another and 65 ms in
  threads. They hold 60 MB of memory, mostly the two pieces of music.
- **Screens faster than 60 Hz** redraw identical pictures between steps. Skipping those
  would save power on a 120 Hz Mac, not add smoothness.
