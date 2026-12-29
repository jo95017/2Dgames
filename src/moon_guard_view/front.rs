//! The words and gauges over the picture.

use macroquad::math::{Vec2, vec2};

use super::MoonGuard;
use super::actors::{draw_power, little_cannon};
use super::effects::shout;
use super::palette::*;
use crate::moon_guard::{ARRIVAL, DOUBLE, Phase, Power, SLOW, WAVES};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::smoothstep;
use crate::shared::stage::WIDTH;

const NAMES: [&str; WAVES] = [
    "HERE THEY COME",
    "ARROWHEAD",
    "THEY SPLIT IN TWO",
    "CROSSED LINES",
    "FRONT SHIELDS",
    "RING OF HAWKS",
    "TWIN TOWERS",
    "ALL TOGETHER",
    "THE MOTHERSHIP",
];

/// Middle of the row of gauges on the ground.
const LOW: f32 = 698.0;

pub fn draw(game: &MoonGuard, ink: &mut Ink, letters: &Lettering) {
    let world = &game.world;
    let look = World::of(world.wave);

    let style = Style::new(24.0, WHITE).weight(0.19).spread(0.05);
    let label = Style::new(12.0, mix(CYAN, WHITE, 0.3))
        .weight(0.2)
        .spread(0.1);
    letters.write(ink, "SCORE", vec2(24.0, 18.0), &label);
    letters.write(ink, &world.score.to_string(), vec2(98.0, 12.0), &style);
    waves(ink, world.wave, game.time);

    // The cannons still to come, on the ground at the left.
    for i in 0..world.cannons.saturating_sub(1).min(8) {
        let at = vec2(36.0 + 44.0 * i as f32, LOW);
        little_cannon(
            ink,
            at + vec2(0.0, 2.0),
            0.86,
            mix(look.ground, NIGHT, 0.72),
        );
        little_cannon(ink, at, 0.78, PALE);
    }

    let mut x = WIDTH / 2.0 - 100.0;
    for (left, whole, power, colour) in [
        (world.double, DOUBLE, Power::Double, CYAN),
        (world.slow, SLOW, Power::Slow, VIOLET),
    ] {
        if left > 0.0 {
            let dark = mix(look.ground, NIGHT, 0.75);
            ink.rect(x + 14.0, LOW - 7.0, 124.0, 14.0, dark);
            let share = left / whole;
            ink.rect(x + 20.0, LOW - 4.0, 114.0 * share, 8.0, colour);
            draw_power(ink, power, vec2(x, LOW), 15.0, 0.0);
            x += 200.0;
        }
    }

    announce(game, ink, letters);
    if game.is_new() {
        show_keys(game, ink, letters);
    }
    game.effects.draw_notes(ink, letters);
}

/// One mark for each wave, along the top right.
fn waves(ink: &mut Ink, now: usize, time: f32) {
    for i in 1..=WAVES {
        let last = i == WAVES;
        let at = vec2(WIDTH - 26.0 - 22.0 * (WAVES - i) as f32, 24.0);
        let size = if last { 16.0 } else { 11.0 };
        let colour = match i.cmp(&now) {
            std::cmp::Ordering::Less => MINT,
            std::cmp::Ordering::Equal if (time * 2.0).fract() < 0.6 => WHITE,
            std::cmp::Ordering::Equal => GOLD,
            std::cmp::Ordering::Greater => fade(PALE, 0.28),
        };
        ink.rect(at.x - size / 2.0, at.y - size / 2.0, size, size, colour);
    }
}

fn announce(game: &MoonGuard, ink: &mut Ink, letters: &Lettering) {
    let world = &game.world;
    let middle = WIDTH / 2.0;
    match world.phase {
        Phase::Arriving => {
            let shown = smoothstep(0.0, 0.25, world.since)
                * (1.0 - smoothstep(ARRIVAL - 0.3, ARRIVAL, world.since));
            let name = NAMES[world.wave - 1];
            let first = format!("WAVE {}", world.wave);
            let slide = 26.0 * (1.0 - smoothstep(0.0, 0.35, world.since));
            let at = vec2(middle, 414.0 + slide);
            shout(ink, letters, &first, at, 50.0, WHITE, shown);
            shout(ink, letters, name, at + vec2(0.0, 68.0), 24.0, GOLD, shown);
        }
        Phase::Cleared => {
            let shown =
                smoothstep(0.15, 0.4, world.since) * (1.0 - smoothstep(1.7, 2.0, world.since));
            shout(
                ink,
                letters,
                "WAVE CLEAR",
                vec2(middle, 300.0),
                52.0,
                MINT,
                shown,
            );
        }
        Phase::Won => {
            let shown = smoothstep(1.4, 1.9, world.since);
            shout(
                ink,
                letters,
                "MOTHERSHIP DESTROYED",
                vec2(middle, 300.0),
                46.0,
                GOLD,
                shown,
            );
        }
        Phase::Over => {
            let shown = smoothstep(0.9, 1.4, world.since);
            let words = "GAME OVER";
            shout(ink, letters, words, vec2(middle, 420.0), 56.0, WHITE, shown);
        }
        Phase::Fighting | Phase::Down => {}
    }
}

/// The keys to press, beside and under the cannon, until each has been tried. The space
/// above it stays clear, to see what is coming down.
fn show_keys(game: &MoonGuard, ink: &mut Ink, letters: &Lettering) {
    let at = game.world.cannon.place();
    let bob = 3.0 * (game.time * 5.0).sin();
    if !game.moved {
        for side in [-1.0, 1.0] {
            let key = at + vec2(side * (74.0 + bob), -4.0);
            cap(ink, key, 36.0);
            let arrow = [vec2(9.0, 0.0), vec2(-5.0, -9.0), vec2(-5.0, 9.0)]
                .map(|p| key + vec2(p.x * side, p.y));
            ink.convex(&arrow, NIGHT);
        }
    }
    if !game.shot {
        let key = at + vec2(0.0, 50.0 + bob * 0.6);
        cap(ink, key, 112.0);
        let style = Style::new(14.0, NIGHT).weight(0.2).spread(0.1).centred();
        letters.write(ink, "SPACE", key - vec2(0.0, 7.0), &style);
    }
}

/// A key's top, centred on `at`.
fn cap(ink: &mut Ink, at: Vec2, wide: f32) {
    ink.rect(
        at.x - wide / 2.0 - 2.0,
        at.y - 18.0,
        wide + 4.0,
        41.0,
        NIGHT,
    );
    ink.rect(
        at.x - wide / 2.0,
        at.y - 16.0,
        wide,
        37.0,
        mix(PALE, BLUE, 0.45),
    );
    ink.rect(at.x - wide / 2.0, at.y - 16.0, wide, 31.0, PALE);
}
