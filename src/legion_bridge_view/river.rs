//! The river, and the bridge that grows across it.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::folk::Cast;
use super::palette::WHITE;
use crate::legion_bridge::STONES;
use crate::shared::ink::{Ink, fade};
use crate::shared::pictures::Pictures;
use crate::shared::random::hash;

/// The level of both banks, and where the river's sides are.
pub const BANK: f32 = 296.0;
const NEAR: f32 = 490.0;
const FAR: f32 = 950.0;
/// Where feet go on the banks and on the road.
pub const GROUND: f32 = BANK + 3.0;
/// The bottom of the scene, where the wall begins.
pub const FLOOR: f32 = 484.0;
const WATER: f32 = 424.0;

/// The middle of the arch, and its outer and inner sizes. The pictures of its stones were
/// made to these.
const HEART: Vec2 = vec2((NEAR + FAR) / 2.0, WATER + 4.0);
const OUTER: Vec2 = vec2(230.0, 122.0);
const INNER: Vec2 = vec2(176.0, 74.0);

/// The place in the arch of each stone in turn: from both sides to the middle.
const ORDER: [usize; STONES] = [0, 9, 1, 8, 2, 7, 3, 6, 4, 5];
const PICTURES: [&str; STONES] = [
    "stone0", "stone1", "stone2", "stone3", "stone4", "stone5", "stone6", "stone7", "stone8",
    "stone9",
];

/// The pictures of the six countries, for [`Pictures::new`].
pub const COUNTRIES: [&str; 6] = ["land1", "land2", "land3", "land4", "land5", "land6"];

/// The country at a bridge, its water moving.
pub fn country(ink: &mut Ink, pictures: &Pictures, bridge: usize, time: f32) {
    let name = COUNTRIES[bridge.clamp(1, COUNTRIES.len()) - 1];
    pictures.scene(ink, name, |at| {
        // All of the front of the picture is water, and further back the river's middle.
        let front = ((at.y - WATER - 8.0) / 24.0).clamp(0.0, 1.0);
        let inside = ((at.x - NEAR - 50.0).min(FAR - 80.0 - at.x) / 40.0).clamp(0.0, 1.0);
        let back = ((at.y - 300.0) / 110.0).clamp(0.0, 1.0) * inside;
        let much = front.max(back * 0.8);
        vec2(
            3.4 * (at.y * 0.21 + time * 2.3).sin() + 1.6 * (at.x * 0.03 - time * 1.4).sin(),
            1.3 * (at.x * 0.045 + time * 1.9).sin(),
        ) * much
    });
    // Glints that drift down the river.
    for k in 0..22 {
        let life = (time * (0.25 + 0.2 * hash(65, k)) + hash(66, k)).fract();
        let spot = k * 40 + (time * 0.25 + hash(66, k)) as i64 % 40;
        let at = vec2(
            NEAR + 30.0 + (FAR - NEAR - 60.0) * hash(61, spot) + 22.0 * life,
            WATER + 4.0 + 50.0 * hash(62, spot),
        );
        let clear = 0.5 * (life * PI).sin();
        ink.ellipse(at, vec2(4.0 + 9.0 * hash(63, k), 1.1), fade(WHITE, clear));
    }
}

/// A corner of the arch: `turn` runs from 0 at the near side to 1 at the far one.
fn on_arch(turn: f32, size: Vec2) -> Vec2 {
    let angle = PI * (1.0 - turn);
    HEART + vec2(angle.cos(), -angle.sin()) * size
}

/// Where a stone goes, for whatever flies up when it lands.
pub fn stone_at(stone: usize) -> Vec2 {
    let place = ORDER[stone.min(STONES - 1)];
    on_arch((place as f32 + 0.5) / STONES as f32, (OUTER + INNER) / 2.0)
}

/// The bridge with `stones` laid. The newest is `drop` units above its place. `deck` is
/// how much of the road on top is there, from 0 to 1.
pub fn bridge(ink: &mut Ink, cast: &Cast, stones: usize, drop: f32, deck: f32, time: f32) {
    let laid = ORDER.iter().take(stones).enumerate();
    // Upside down in the water, first.
    for (stone, &place) in laid.clone() {
        if drop > 0.0 && stone + 1 == stones {
            continue;
        }
        let sway = 2.5 * (time * 2.2 + place as f32).sin();
        let flipped = vec2(sway, WATER + 4.0 + WATER * 0.42);
        cast.pictures.put(
            ink,
            PICTURES[place],
            flipped,
            vec2(1.0, -0.42),
            fade(cast.light, 0.3),
        );
    }
    if deck < 1.0 {
        let wood = fade(cast.light, 1.0 - deck);
        cast.pictures
            .put(ink, "scaffold", Vec2::ZERO, Vec2::ONE, wood);
        chalk(ink, 1.0 - deck);
    }
    if deck > 0.0 {
        cast.pictures
            .slice(ink, "road", Vec2::ZERO, Vec2::ONE, deck, cast.light);
    }
    for (stone, &place) in laid {
        let up = if stone + 1 == stones { drop } else { 0.0 };
        if up > 0.0 {
            // A streak behind it as it falls.
            let at = stone_at(stone) - vec2(0.0, up);
            let tail = [
                at + vec2(-24.0, 0.0),
                at + vec2(24.0, 0.0),
                at - vec2(0.0, 40.0 + up),
            ];
            ink.convex(&tail, fade(WHITE, 0.35));
        }
        cast.pictures
            .put(ink, PICTURES[place], vec2(0.0, -up), Vec2::ONE, cast.light);
    }
}

/// A chalk outline of the arch to come.
fn chalk(ink: &mut Ink, clear: f32) {
    let chalk = fade(WHITE, 0.6 * clear);
    for turn in 0..=STONES {
        let t = turn as f32 / STONES as f32;
        ink.line(on_arch(t, INNER), on_arch(t, OUTER), 2.0, chalk);
    }
    let edge: Vec<Vec2> = (0..=30).map(|k| on_arch(k as f32 / 30.0, OUTER)).collect();
    ink.stroke(&edge, 2.4, chalk, false);
}

/// Stakes that mark how many wrong answers the barbarians are away. The nearest is red, and
/// one they have passed is green and leans.
pub fn stakes(ink: &mut Ink, cast: &Cast, places: impl Iterator<Item = (f32, bool)>, time: f32) {
    for (k, (x, passed)) in places.enumerate() {
        let name = match (passed, k) {
            (true, _) => "stake_green",
            (false, 0) => "stake_red",
            (false, _) => "stake_gold",
        };
        let flap = 0.94 + 0.06 * (time * 5.0 + k as f32).sin();
        let tall = if passed { 0.7 } else { 1.0 };
        let at = vec2(x, GROUND);
        cast.pictures
            .put(ink, name, at, vec2(flap, tall), cast.light);
    }
}
