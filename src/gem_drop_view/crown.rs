//! The crown, which gains a jewel for each level won.

use macroquad::math::{Vec2, vec2};

use super::gems::{Gems, Pose, sparkle};
use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, NIGHT, WHITE};
use crate::gem_drop::board::Colour;
use crate::shared::ink::{Ink, mix};

/// Where each jewel goes, its size, and its colour, in the order they are won.
const JEWELS: [(f32, f32, f32, Colour); 7] = [
    (-0.46, 0.5, 0.17, Colour::Topaz),
    (0.46, 0.5, 0.17, Colour::Sapphire),
    (-1.12, -0.36, 0.15, Colour::Emerald),
    (1.12, -0.36, 0.15, Colour::Emerald),
    (-0.56, -0.58, 0.17, Colour::Amethyst),
    (0.56, -0.58, 0.17, Colour::Amethyst),
    (0.0, -0.86, 0.25, Colour::Ruby),
];

/// The jewel won in a level.
pub fn jewel(level: usize) -> Colour {
    JEWELS[level % JEWELS.len()].3
}

/// Draws the crown with its first `won` jewels. It is about 2.3 times `size` across.
pub fn draw(ink: &mut Ink, gems: &Gems, at: Vec2, size: f32, won: usize, time: f32) {
    let point = |x: f32, y: f32| at + vec2(x, y) * size;

    // The back of the band, seen through the front.
    let back = [
        point(-0.88, 0.2),
        point(0.88, 0.2),
        point(0.84, 0.36),
        point(-0.84, 0.36),
    ];
    ink.convex(&back, GOLD_DEEP);

    // Five peaks, each split into a lit face and a dark one.
    let peaks = [
        (-1.12, -0.24, -0.88, -0.5),
        (1.12, -0.24, 0.5, 0.88),
        (-0.56, -0.44, -0.78, -0.24),
        (0.56, -0.44, 0.24, 0.78),
        (0.0, -0.66, -0.36, 0.36),
    ];
    for (x, y, left, right) in peaks {
        let foot = (left + right) / 2.0;
        ink.convex(
            &[
                point(x, y - 0.07),
                point(right + 0.05, 0.3),
                point(left - 0.05, 0.3),
            ],
            NIGHT,
        );
        ink.convex(
            &[point(x, y), point(foot, 0.38), point(left, 0.38)],
            GOLD_PALE,
        );
        ink.convex(
            &[point(x, y), point(right, 0.38), point(foot, 0.38)],
            GOLD_DARK,
        );
        ink.convex(
            &[
                point(x + (foot - x) * 0.3, y + (0.36 - y) * 0.3),
                point(foot + 0.1, 0.36),
                point(foot - 0.1, 0.36),
            ],
            GOLD,
        );
    }

    // The band, bowed towards us.
    let bow = |y: f32, wide: f32| -> Vec<Vec2> {
        (0..=14)
            .map(|i| {
                let x = i as f32 / 7.0 - 1.0;
                point(x * wide, y + 0.09 * (1.0 - x * x))
            })
            .collect()
    };
    let line = bow(0.5, 0.92);
    ink.stroke(&line, size * 0.45, NIGHT, false);
    ink.ribbon(&line, |i| {
        let lit = 1.0 - (i as f32 / 14.0 - 0.35).abs() * 1.5;
        (size * 0.37, mix(GOLD_DARK, GOLD, lit.clamp(0.0, 1.0)))
    });
    for y in [0.36, 0.64] {
        ink.stroke(&bow(y, 0.92), size * 0.07, GOLD_PALE, false);
    }
    for x in [-0.78, -0.16, 0.0, 0.16, 0.78] {
        ink.circle(point(x, 0.5 + 0.09 * (1.0 - x * x)), size * 0.05, GOLD_PALE);
    }

    for (i, (x, y, radius, colour)) in JEWELS.into_iter().enumerate() {
        let y = if y > 0.0 { y + 0.06 } else { y };
        let place = point(x, y);
        let radius = radius * size;
        ink.circle(place, radius * 1.36, NIGHT);
        ink.circle(place, radius * 1.22, GOLD);
        if i < won {
            gems.gem(ink, colour, &Pose::new(place, radius), time + i as f32);
            let shine = (time * 1.4 + i as f32 * 1.1).sin().max(0.0).powi(10);
            sparkle(ink, place - radius * 0.4, radius * 1.7 * shine, WHITE);
        } else {
            ink.circle(place, radius * 0.95, mix(NIGHT, GOLD_DEEP, 0.45));
        }
    }
}
