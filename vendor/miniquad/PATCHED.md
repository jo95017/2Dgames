# A patched copy of miniquad 0.4.11

The published library can freeze a game for good on a Wayland desktop, such as the Raspberry
Pi's: letting go of a key at the instant that a key repeat is due leaves it waiting for a timer
that has just been stopped. The bug and this fix are described in
<https://github.com/not-fl3/miniquad/issues/702>.

Changes, all to `src/native/linux_wayland.rs`:

- The key repeat timer never blocks, and a repeat that has gone is not waited for.
- The timer stops when the window loses the keyboard.
- Two tests of the timer, which run only on Linux.

The files that only the web, Android and the examples need are left out, with the dependencies
of the examples.

Once a published version has the fix, delete this folder and the `[patch.crates-io]` lines in
the main `Cargo.toml`.
