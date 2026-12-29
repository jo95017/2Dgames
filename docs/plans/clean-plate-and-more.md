# Clean Plate, and the games after it

Records: ADR-001 (keeps macroquad and kira), ADR-003 (keeps 1920x1080). No feature records exist.

## Context

The repo holds one game, Storm Petrel. You want six more: Clean Plate, Tag, a proper
Space Invaders type, a word-guessing game, Breakout and match-3. All are one player, for
everyone, with skill 1 suited to a 6 to 7-year-old. Each gets its own icon.

This plan covers the shared groundwork and **Clean Plate**. The other five are listed at the
end, and each gets its own short plan when its turn comes.

## Clean Plate

You are a cartoon plate gliding up an endless dinner table. Fire tiny bins at the treats and
catch the vegetables.

**Needs**

- Broccoli and carrots are caught by touching them. Chocolate and ice cream are shot with bins.
- Shooting and catching pull against each other: a bin that hits a vegetable wastes it and
  ends your run of points.
- Only a treat landing on the plate cracks it. Missing something never does.
- Caught vegetables pile up. Touching a passing lunchbox banks the pile, and a bigger pile is
  worth more for each vegetable. A crack spills half of it.
- Five courses of about a minute (breakfast, lunch, picnic, party, banquet), each adding one
  new thing, then a wedding cake to defeat and an ending. High scores as in Storm Petrel.
- Skill 1: slow food, wide catching, five plates, no wobble, and holding Space keeps firing.
  A child who cannot read can still play: pictures show what to catch and what to shoot.
- Skills 3 to 5: faster and denser, fewer plates, a pile that sways and can topple, and ice
  cream that melts into slippery puddles.
- Bright and cartoony: thick outlines, faces, squash and stretch. Not Storm Petrel's poster look.
- Arrows or WASD, Space, P, M and F11. Keyboard only.

**Constraints**

- A Raspberry Pi 5 must hold 60 frames a second at 1920x1080: few draw calls, about 400
  particles at most, and new buffers after every camera change (`Ink::fresh_buffers`).
- Each game has its own releases. GitHub allows one *latest* release for the whole repository,
  and Storm Petrel's download link uses it, so no other game may take it.

**Approaches**

- Rules in `src/clean_plate/`, with no drawing, time or input calls: an input struct, a fixed
  step, a seeded generator and events. Drawing and sound in `src/plate_view/`. The same split
  as Storm Petrel.
- An autopilot plays through the same input struct, for tests and captures.
- Art is drawn by code with `Ink` (`src/shared/ink.rs`) and `Lettering`.

## Steps

Each step ends with tests passing and its own commit.

1. **Issues.** One git-bug issue for the game, with subissues for steps 2 to 7.
2. **Shared groundwork**, a pure move with no change in behaviour:
   - `src/storm_petrel/random.rs` and `scores.rs` go to `src/shared/`. `default_file` takes the
     game's name, so Storm Petrel's saved scores stay where they are.
   - The frame loop in `src/bin/storm-petrel.rs` goes to `src/shared/run.rs`, behind a small
     trait that both games implement. This keeps the Pi speed fix in one place.
   - The sheet, score table, name entry and pause list in `src/petrel_view/screens.rs` go to
     `src/shared/screens.rs`, taking their colours from each game.
   - An ADR records separate programs over one shared loop.
3. **Acceptance tests**, in `tests/acceptance/`, for the needs above. **You review these before
   I write the rules.** They are then locked until the game is merged.
4. **Rules and autopilot**, with plain shapes on screen. **You play it here**, because whether
   shooting against catching is fun decides everything after it.
5. **Art:** plate, foods, tablecloths for the five courses, lunchbox, wedding cake, title.
6. **Sound:** shared building blocks move out of `tools/gen_audio.py`, then bouncy music and
   effects for this game. Storm Petrel's sound files are not regenerated.
7. **Packaging:** `packaging/storm-petrel/install.sh`, `packaging/check/desktop.sh` and
   `.github/workflows/release.yml` take the game's name, and a release builds, tries and
   publishes that game alone. Icon, README, CHANGELOG and feature record.

I will ask before publishing the release.

## Verification

- **Step 2:** Storm Petrel's captures at 20, 60 and 100 s are byte-identical before and after,
  its existing tests pass, and an existing score file still loads.
- **Rules:** the autopilot finishes at skills 1 to 5 over several seeds. A deliberately clumsy
  autopilot (slow to react, often firing at nothing) finishes at skill 1, as a stand-in for a
  young child. It is only a stand-in: a real child playing is the true test.
- **Pacing:** a test measures the longest stretch with nothing to catch or shoot.
- **Pictures:** `--capture` of every course, the title, pause and both endings, which I look at.
- **Speed:** `--stats` on the Mac, then on the Pi through a GitHub issue, as before.
- **Packages:** GitHub installs it on clean systems and opens its icon.

## Later games

Suggested order, smallest first. Mouse support arrives with Breakout.

1. **Breakout:** bat and ball with keyboard or mouse. Skill 1 has a wide bat and slow ball.
2. **Word rocket** (the kinder hangman): right letters build a rocket, wrong ones drain the
   countdown, and winning launches it. Word lists by age, in British spelling, with a picture
   clue at skill 1. Keyboard or mouse.
3. **Match-3:** swap neighbours, by keyboard or mouse. Higher skills need four in a row.
4. **Space Invaders type:** the classic played straight: marching rows, shields and a bonus
   ship, with its own name, art and sounds.
5. **Tag:** a playground maze where being "it" passes on by touch. The player names the other
   children, and the names are kept. Each child behaves differently, which makes it the
   biggest job.
