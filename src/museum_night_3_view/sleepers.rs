//! What can bump into Bonny: suits of armour in nightcaps, and the goose. Each has a red line
//! round it, and nothing else in the museum has.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::figure::{Figure, P, Rim, arc};
use super::paint::{CREAM, DANGER, GOLD, INK};
use crate::museum_night::{Armour, Goose, HONKING};
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

const STEEL: Color = hex(0x8c98dc);
const CAP: Color = hex(0xe02c50);
const FEATHER: Color = hex(0xfff8ee);
const BEAK: Color = hex(0xff8c1c);

const RIM: Rim = Rim {
    dark: 2.4,
    glow: 2.4,
    colour: DANGER,
};

fn thicker(wide: f32) -> Rim {
    Rim {
        dark: RIM.dark * wide,
        glow: RIM.glow * wide,
        ..RIM
    }
}

/// A suit of armour, walking in its sleep with its arms out.
pub fn armour(ink: &mut Ink, letters: &Lettering, it: &Armour, size: f32, time: f32) {
    let place = Place::new(it.at).scaled(it.facing * size, size);
    let mut f = Figure::placed(place);
    let snores = it.snoring > 0.0;
    // One step takes it as far as its feet are apart.
    let round = if snores {
        PI / 2.0
    } else {
        it.at.x * it.facing * 0.19
    };
    let sway = if snores {
        0.05 * (time * 3.0).sin()
    } else {
        0.07 * round.sin()
    };
    let dark = mix(STEEL, INK, 0.42);
    let foot = |half: f32| -> P {
        let (sin, cos) = (round + half).sin_cos();
        (8.0 * cos, 4.0 * sin.max(0.0))
    };
    let leg = |f: &mut Figure, foot: P, hip: f32, paint: Color| {
        f.limb((hip, 20.0), (foot.0 - 1.0, foot.1 + 5.0), 4.4, 3.6, paint);
        f.block(
            &[
                (foot.0 - 5.0, foot.1),
                (foot.0 - 4.0, foot.1 + 6.0),
                (foot.0 + 3.0, foot.1 + 6.0),
                (foot.0 + 9.0, foot.1),
            ],
            paint,
        );
    };
    let arm = |f: &mut Figure, from: P, droop: f32, paint: Color| {
        let hand = (from.0 + 14.0, from.1 + 1.5 + droop);
        f.limb(from, hand, 3.6, 3.0, paint);
        f.limb(hand, (hand.0 + 5.0, hand.1 - 3.0), 2.8, 2.2, paint);
    };
    let bob = if snores {
        0.0
    } else {
        1.2 * (round * 2.0).sin()
    };
    let droop = if snores { -9.0 } else { 1.5 * round.sin() };
    f.turned((0.0, 20.0), sway, |f| {
        arm(f, (5.0, 17.0 + bob), droop, dark)
    });
    leg(&mut f, foot(PI), 2.0, dark);
    leg(&mut f, foot(0.0), -2.0, STEEL);
    f.turned((0.0, 20.0 + bob), sway, |f| {
        f.block(
            &[
                (-9.0, 4.0),
                (9.0, 4.0),
                (12.0, -5.0),
                (4.0, -3.0),
                (-4.0, -3.0),
                (-12.0, -5.0),
            ],
            dark,
        );
        f.coat(
            &[
                (-8.0, 2.0),
                (-11.0, 14.0),
                (-7.0, 23.0),
                (7.0, 23.0),
                (12.0, 14.0),
                (8.0, 2.0),
            ],
            STEEL,
        );
        f.chip(&[(-8.4, 4.4), (8.6, 4.4), (8.0, 1.6), (-8.0, 1.6)], GOLD);
        // A heart, worn outside.
        f.dot((3.2, 15.4), 2.2, 2.2, CAP);
        f.dot((6.6, 15.4), 2.2, 2.2, CAP);
        f.chip(&[(1.2, 14.8), (8.6, 14.8), (4.9, 10.0)], CAP);
        arm(f, (-3.0, 17.0), droop, STEEL);
        f.ball((-4.0, 18.0), 5.6, 5.0, STEEL);
        let nod = if snores {
            -0.24 + 0.09 * (time * 3.0).sin()
        } else {
            0.0
        };
        f.turned((0.0, 23.0), nod, |f| {
            f.coat(
                &[
                    (-8.0, 0.0),
                    (-9.6, 9.0),
                    (-4.0, 15.4),
                    (5.0, 15.0),
                    (11.0, 8.6),
                    (10.0, 1.0),
                    (3.0, -1.4),
                ],
                STEEL,
            );
            // Fast asleep, behind the visor.
            f.chip(&[(-3.0, 10.4), (11.0, 9.6), (10.6, 4.6), (-3.0, 5.0)], INK);
            for x in [1.0, 7.4] {
                f.mark(&arc((x, 8.2), 2.3, -1.8), 1.2, CREAM);
            }
            for x in [2.0, 5.4, 8.6] {
                f.dot((x, 2.2), 0.8, 0.8, INK);
            }
            let flop = 2.0 * (time * 3.0).sin();
            f.coat(
                &[
                    (10.0, 11.0),
                    (4.0, 19.6),
                    (-8.0, 20.0 + flop * 0.5),
                    (-17.0, 9.0 + flop),
                    (-12.0, 12.0),
                    (-9.6, 9.6),
                ],
                CAP,
            );
            f.mark(&[(-1.0, 20.0), (-3.6, 15.6), (-4.4, 11.0)], 2.6, CREAM);
            f.mark(&[(-9.6, 17.4), (-11.4, 14.4), (-12.4, 11.6)], 2.2, CREAM);
            f.rope(&[(-10.4, 10.2), (1.0, 12.0), (11.4, 11.0)], 4.0, 4.0, CREAM);
            f.ball((-17.0, 7.6 + flop), 3.4, 3.4, CREAM);
        });
    });
    let wide = size.sqrt();
    f.draw(
        ink,
        thicker(wide),
        if size > 1.6 { 0.6 * wide } else { 0.0 },
    );
    if snores {
        for k in 0..3 {
            let t = (time * 0.75 + k as f32 / 3.0) % 1.0;
            let drift = vec2(it.facing * (10.0 + 14.0 * t), -58.0 - 26.0 * t);
            let style = Style::new(7.0 + 6.0 * t, fade(CREAM, 1.0 - t * t)).weight(0.22);
            letters.write(
                ink,
                "Z",
                it.at + drift * size,
                &Style {
                    size: style.size * size,
                    ..style.light()
                },
            );
        }
    }
}

/// The goose, on its way or about to be.
pub fn goose(ink: &mut Ink, letters: &Lettering, it: &Goose, time: f32) {
    if it.honking > 0.0 {
        lane(ink, letters, it, time);
        return;
    }
    // The wind of it.
    for (k, y) in [6.0, 15.0, 25.0].into_iter().enumerate() {
        let back = 24.0 + 12.0 * ((time * 9.0 + k as f32 * 1.7).sin() + 1.0);
        let from = it.at - vec2(it.way * back, y);
        ink.line(from, from - vec2(it.way * 38.0, 0.0), 2.4, fade(CREAM, 0.5));
    }
    let mut f = Figure::placed(Place::new(it.at - vec2(it.way * 6.0, 0.0)).scaled(it.way, 1.0));
    bird(&mut f, time, true);
    f.draw(ink, RIM, 0.0);
}

/// Facing right, with its feet at nothing. It is about 36 wide and 30 high.
pub fn bird(f: &mut Figure, time: f32, runs: bool) {
    let round = if runs { time * 26.0 } else { 0.0 };
    for half in [0.0, PI] {
        let (sin, cos) = (round + half).sin_cos();
        let (x, y) = (-3.0 + 7.0 * cos, 3.0 * sin.max(0.0));
        f.rope(&[(-3.0, 9.0), (x, y + 2.0)], 2.0, 2.0, BEAK);
        f.block(&[(x - 2.0, y), (x + 6.0, y), (x, y + 3.6)], BEAK);
    }
    let flap = if runs { (time * 22.0).sin() } else { 0.3 };
    let wing = |f: &mut Figure, turn: f32, paint: Color| {
        f.turned((-3.0, 17.0), turn, |f| {
            f.coat(
                &[
                    (5.0, -2.0),
                    (3.0, 6.0),
                    (-6.0, 17.0),
                    (-12.0, 19.0),
                    (-10.0, 13.0),
                    (-15.0, 13.0),
                    (-11.0, 7.0),
                    (-15.0, 5.0),
                    (-7.0, -1.0),
                ],
                paint,
            );
        });
    };
    wing(f, -0.5 + 0.5 * flap, mix(FEATHER, INK, 0.28));
    f.coat(
        &[
            (12.0, 16.0),
            (6.0, 21.0),
            (-6.0, 20.0),
            (-19.0, 21.0),
            (-15.0, 12.0),
            (-6.0, 6.0),
            (6.0, 7.0),
            (13.0, 11.0),
        ],
        FEATHER,
    );
    let jab = if runs { 1.5 * (time * 13.0).sin() } else { 0.0 };
    f.rope(
        &[(8.0, 14.0), (14.0, 21.0), (17.0 + jab, 26.0)],
        8.0,
        5.6,
        FEATHER,
    );
    let (x, y) = (18.0 + jab, 27.0);
    // Open, and very loud.
    f.coat(
        &[(x + 2.0, y + 2.0), (x + 14.0, y + 5.0), (x + 4.0, y - 0.6)],
        BEAK,
    );
    f.coat(
        &[(x + 2.0, y - 0.6), (x + 12.0, y - 5.4), (x + 1.0, y - 4.0)],
        BEAK,
    );
    f.chip(
        &[(x + 3.0, y), (x + 9.0, y - 0.6), (x + 3.0, y - 2.6)],
        hex(0xc01840),
    );
    f.ball((x, y), 5.6, 5.4, FEATHER);
    f.dot((x + 1.6, y + 1.2), 2.2, 2.4, INK);
    f.dot((x + 2.3, y + 1.0), 0.9, 0.9, DANGER);
    f.mark(&[(x - 2.0, y + 5.2), (x + 5.0, y + 2.6)], 1.9, INK);
    wing(f, 0.15 + 0.75 * flap, FEATHER);
}

/// How far from the goose's side of the hall an arrow is.
fn arrow(k: usize, time: f32) -> f32 {
    70.0 + 72.0 * k as f32 + 72.0 * time.fract()
}

/// Where the goose will come, and at what height.
fn lane(ink: &mut Ink, letters: &Lettering, it: &Goose, time: f32) {
    let age = HONKING - it.honking;
    let edge = if it.way > 0.0 { 0.0 } else { 1_280.0 };
    let pulse = 0.5 + 0.5 * (time * 16.0).sin();
    // Arrows run ahead of it, all the way across.
    let from = |far: f32, up: f32| vec2(edge + it.way * far, it.at.y - 15.0 - up);
    let reach = 1_280.0 * (age / 0.45).min(1.0);
    for k in 0..18 {
        let far = arrow(k, time);
        if far < reach {
            let tint = fade(DANGER, 0.4 + 0.35 * pulse);
            ink.convex(
                &[from(far, 9.0), from(far + 15.0, 0.0), from(far, -9.0)],
                tint,
            );
        }
    }
    let peek = 24.0 * (age / 0.2).min(1.0) + 3.0 * (time * 30.0).sin();
    let at = vec2(edge + it.way * (peek - 14.0), it.at.y);
    let mut f = Figure::placed(Place::new(at).scaled(it.way * 1.15, 1.15));
    bird(&mut f, time, false);
    f.draw(ink, RIM, 0.0);
    let words = at + vec2(it.way * 86.0, -62.0 + 2.0 * (time * 40.0).sin());
    let style = Style::new(25.0 + 4.0 * pulse, CREAM)
        .weight(0.22)
        .centred()
        .light();
    let under = Style {
        colour: DANGER,
        ..style
    };
    letters.write(ink, "HONK!", words + vec2(2.5, 2.5), &under);
    letters.write(ink, "HONK!", words, &style);
}

/// The same bird, for pictures.
pub fn goose_at(ink: &mut Ink, at: Vec2, size: f32, way: f32, time: f32, runs: bool) {
    let mut f = Figure::placed(Place::new(at).scaled(way * size, size));
    bird(&mut f, time, runs);
    let wide = size.sqrt();
    f.draw(
        ink,
        thicker(wide),
        if size > 1.6 { 0.7 * wide } else { 0.0 },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each arrow either goes on a little, or takes the place of the one ahead of it.
    #[test]
    fn the_arrows_run_ahead_of_the_goose_and_never_jerk_back() {
        let frame = 1.0 / 60.0;
        for step in 0..180 {
            let time = step as f32 * frame;
            let now = arrow(1, time + frame);
            let on = |from: f32| (0.0..3.0).contains(&(now - from));
            assert!(
                on(arrow(1, time)) || on(arrow(0, time)),
                "at {time} s: from {} to {now}",
                arrow(1, time)
            );
        }
    }
}
