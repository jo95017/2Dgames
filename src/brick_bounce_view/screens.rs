//! The title, the endings and the icon.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::bricks::{self, Light, pane};
use super::effects::shard;
use super::palette::{self, EMBER, NIGHT, PALE, Palette, WHITE};
use super::words::{layered, neon};
use super::{backdrop, court};
use crate::brick_bounce::{VAULT, WALL_NAMES, WALLS, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

const PLUM: Palette = Palette {
    top: hex(0x21124f),
    low: hex(0x8a2f7f),
    motif: hex(0xff7ac0),
    neon: hex(0x6ff0ff),
    glass: [hex(0xffd84d), hex(0xff7a59), hex(0xff4d94), hex(0x5cc8ff)],
};

// --- the title --------------------------------------------------------------------

/// Bricks in the title's little wall, and where its first one is.
const COLUMNS: usize = 7;
const ROWS: usize = 5;
const CORNER: Vec2 = vec2(704.0, 96.0);
const PITCH: Vec2 = vec2(80.0, 40.0);

/// The columns the ball comes down in, turn about. Halfway between two of them is the
/// brick it hits on the way.
const LANDS: [usize; 8] = [1, 5, 3, 1, 3, 5, 3, 3];
/// Seconds from the bat to a brick, or back.
const LEG: f32 = 0.62;
const LANDING: f32 = 556.0;

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    backdrop::sky(ink, &PLUM);
    // Beams of light behind the wall.
    let lamp = vec2(944.0, 640.0);
    for k in 0..7 {
        let angle = -PI / 2.0 + (k as f32 - 3.0) * 0.27 + 0.04 * (time * 0.4 + k as f32).sin();
        let far = |off: f32| lamp + Vec2::from_angle(angle + off) * 860.0;
        ink.convex(&[lamp, far(-0.07), far(0.07)], fade(PLUM.motif, 0.09));
    }
    rally(ink, time);

    for (word, y, first) in [("BRICK", 52.0, 0), ("BOUNCE", 188.0, 5)] {
        for (k, letter) in word.chars().enumerate() {
            let turn = first + k;
            // A hop runs along the letters every few seconds.
            let since = (time - turn as f32 * 0.09).rem_euclid(4.4);
            let hop = if since < 0.45 {
                (since / 0.45 * PI).sin()
            } else {
                0.0
            };
            let at = vec2(95.0 + 86.0 * k as f32, y + 56.0 - 16.0 * hop);
            let glass = PLUM.glass[(turn * 3 + usize::from(first > 0)) % 4];
            pane(ink, at, vec2(40.0, 56.0), glass, 0.4 * hop);
            let style = Style::new(60.0, WHITE).weight(0.2);
            let shadow = [(9.0, mix(glass, NIGHT, 0.65))];
            let top = at - vec2(0.0, 30.0);
            layered(ink, letters, &letter.to_string(), top, &style, &shadow);
        }
    }
}

/// The brick hit on a turn of the rally: its column, row and middle.
fn struck(turn: usize) -> (usize, usize, Vec2) {
    let (from, to) = (LANDS[turn % 8], LANDS[(turn + 1) % 8]);
    let column = (from + to) / 2;
    let row = ROWS - 1 - turn / 3 % 2;
    (column, row, brick_at(column, row))
}

fn brick_at(column: usize, row: usize) -> Vec2 {
    CORNER + PITCH * vec2(column as f32, row as f32)
}

/// A ball that plays against a wall for ever, whose broken bricks grow back.
fn rally(ink: &mut Ink, time: f32) {
    let period = LEG * 16.0;
    let clock = time % period;
    let since_hit = |turn: usize| (clock - LEG * (turn * 2 + 1) as f32).rem_euclid(period);

    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let broken = (0..8)
                .filter(|&turn| (column, row) == (struck(turn).0, struck(turn).1))
                .map(since_hit)
                // Before a brick is first hit, its last hit never happened.
                .filter(|&since| since < time)
                .fold(f32::INFINITY, f32::min);
            let grown = ((broken - 3.4) * 3.0).clamp(0.0, 1.0);
            if grown > 0.05 {
                let glass = PLUM.glass[(row + column / 3) % 4];
                let half = vec2(36.0, 16.0) * grown;
                pane(ink, brick_at(column, row), half, glass, 1.0 - grown);
            }
        }
    }

    for turn in 0..8 {
        let since = since_hit(turn);
        if since < 0.8 && since < time {
            let (column, row, at) = struck(turn);
            let glass = PLUM.glass[(row + column / 3) % 4];
            splinters(ink, at, since, 0.8, glass, turn as i64);
        }
    }

    let place = |clock: f32| -> Vec2 {
        let clock = clock.rem_euclid(period);
        let turn = (clock / (LEG * 2.0)) as usize % 8;
        let t = clock / LEG - (turn * 2) as f32;
        let bat = |turn: usize| vec2(brick_at(LANDS[turn % 8], 0).x, LANDING);
        let brick = struck(turn).2 + vec2(0.0, 26.0);
        if t < 1.0 {
            bat(turn).lerp(brick, t)
        } else {
            brick.lerp(bat(turn + 1), t - 1.0)
        }
    };
    let trail: Vec<Vec2> = (0..14).map(|k| place(clock - k as f32 * 0.014)).collect();

    // The bat is already on its way to where the ball will land.
    let turn = clock / (LEG * 2.0);
    let (from, to) = (LANDS[turn as usize % 8], LANDS[(turn as usize + 1) % 8]);
    let slide = ((turn.fract() - 0.15) * 1.6).clamp(0.0, 1.0);
    let slide = slide * slide * (3.0 - 2.0 * slide);
    let x = brick_at(from, 0).x + (brick_at(to, 0).x - brick_at(from, 0).x) * slide;
    let landed = clock % (LEG * 2.0);
    let struck = (1.0 - landed * 7.0).max(0.0);
    // The bat is drawn as in play, moved up to stand clear of the keys.
    court::bat(
        ink,
        x,
        70.0,
        LANDING + 10.0,
        &PLUM,
        court::Pose {
            struck,
            off: 0.0,
            magnet: false,
            rush: false,
        },
    );
    court::ball(ink, trail[0], &trail, struck, Vec2::NEG_Y, PLUM.neon);
}

/// Pieces of one broken brick, `since` seconds after it broke.
fn splinters(ink: &mut Ink, at: Vec2, since: f32, life: f32, glass: Color, seed: i64) {
    for k in 0..10 {
        let chance = |i: i64| hash(97, seed * 64 + k * 4 + i);
        let way = Vec2::from_angle(chance(0) * TAU) * (70.0 + 160.0 * chance(1));
        let place = at + way * since + vec2(0.0, 310.0 * since * since);
        let left = 1.0 - since / life;
        let turn = chance(2) * TAU + since * 7.0;
        shard(ink, place, turn, (5.0 + 7.0 * chance(3)) * left, glass);
    }
}

// --- the vault opening -------------------------------------------------------------

/// The light behind the vault's heart: `open` runs from 0 to 1 while the heart is hit,
/// and on to 2 once it has broken.
pub fn opening(ink: &mut Ink, open: f32, time: f32) {
    light(ink, VAULT, 34.0 + 78.0 * open, 40.0 + 300.0 * open, time);
}

/// A round of golden light with turning beams.
fn light(ink: &mut Ink, at: Vec2, radius: f32, reach: f32, time: f32) {
    for k in 0..12 {
        let angle = TAU * k as f32 / 12.0 + time * 0.12;
        let wide = if k % 2 == 0 { 0.1 } else { 0.05 };
        let far = |off: f32| at + Vec2::from_angle(angle + off) * (radius + reach);
        ink.convex(&[at, far(-wide), far(wide)], fade(EMBER, 0.16));
    }
    ink.circle(at, radius * 1.12, fade(EMBER, 0.3));
    ink.target(
        at,
        &[
            (radius * 0.45, hex(0xfffbe8)),
            (radius * 0.75, hex(0xffefb0)),
            (radius, EMBER),
        ],
    );
}

/// The vault stands open, and its treasure is light and glass.
pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let palette = palette::of_wall(WALLS);
    backdrop::sky(ink, palette);
    let at = vec2(890.0, 312.0);
    let swell = 1.0 + 0.015 * (age * 2.0).sin();
    light(ink, at, 176.0 * swell, 640.0, age);

    // The frame round the way in, and the door swung back on its hinge.
    let steel = mix(palette.top, palette.motif, 0.3);
    ink.ring(at, 206.0, 52.0, mix(steel, NIGHT, 0.4));
    ink.ring(at, 206.0, 42.0, steel);
    ink.ring(at, 183.0, 4.0, palette.neon);
    ink.ring(at, 230.0, 3.0, fade(palette.neon, 0.6));
    for k in 0..20 {
        let rivet = at + Vec2::from_angle(TAU * k as f32 / 20.0) * 207.0;
        ink.circle(rivet, 5.0, mix(steel, WHITE, 0.45));
    }
    let hinge = at + vec2(268.0, 0.0);
    ink.rect(
        at.x + 214.0,
        at.y - 60.0,
        50.0,
        22.0,
        mix(steel, NIGHT, 0.3),
    );
    ink.rect(
        at.x + 214.0,
        at.y + 38.0,
        50.0,
        22.0,
        mix(steel, NIGHT, 0.3),
    );
    ink.ellipse(
        hinge + vec2(12.0, 0.0),
        vec2(60.0, 212.0),
        mix(steel, NIGHT, 0.5),
    );
    ink.ellipse(hinge, vec2(56.0, 206.0), mix(steel, palette.motif, 0.35));
    ink.ellipse(
        hinge - vec2(4.0, 0.0),
        vec2(44.0, 178.0),
        mix(steel, NIGHT, 0.15),
    );
    ink.ellipse(hinge - vec2(6.0, 0.0), vec2(17.0, 60.0), palette.neon);

    heap(ink, at);
    for k in 0..46 {
        let chance = |i: i64| hash(7, k * 4 + i);
        let fall = (chance(0) + age * (0.09 + 0.08 * chance(1))) % 1.0;
        let place = vec2(
            WIDTH * chance(2) + 24.0 * (age + k as f32).sin(),
            -30.0 + 660.0 * fall,
        );
        let glass = palette::of_wall(k as usize % WALLS + 1).glass[k as usize % 4];
        shard(
            ink,
            place,
            age * 2.0 + k as f32,
            7.0 + 6.0 * chance(3),
            glass,
        );
    }

    let middle = 306.0;
    neon(
        ink,
        letters,
        "THE VAULT",
        vec2(middle, 84.0),
        60.0,
        palette.neon,
    );
    neon(
        ink,
        letters,
        "IS OPEN",
        vec2(middle, 172.0),
        60.0,
        palette.neon,
    );
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    for (text, y, size, colour) in [
        ("SCORE".to_owned(), 296.0, 20.0, palette.neon),
        (shown.to_string(), 328.0, 60.0, WHITE),
        (format!("LONGEST RUN {}", world.best_run), 430.0, 22.0, PALE),
        (format!("BALLS LEFT {}", world.lives), 470.0, 22.0, PALE),
    ] {
        let style = Style::new(size, colour).weight(0.19).spread(0.05).centred();
        letters.write(ink, &text, vec2(middle, y), &style);
    }
}

/// Glass of every wall, piled in the light.
fn heap(ink: &mut Ink, at: Vec2) {
    for row in 0..3 {
        let count = 4 - row;
        for k in 0..count {
            let x = at.x + (k as f32 - (count - 1) as f32 / 2.0) * 58.0;
            let y = at.y + 124.0 - 30.0 * row as f32;
            let wall = (row * 3 + k * 2) % WALLS + 1;
            let glass = palette::of_wall(wall).glass[(k + row) % 4];
            pane(ink, vec2(x, y), vec2(27.0, 13.0), glass, 0.0);
        }
    }
}

// --- the other ending ----------------------------------------------------------------

/// The wall that was too much, still standing, with the lights turned down.
pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let palette = palette::of_wall(world.wall);
    backdrop::draw(ink, world.wall, palette, age);
    for brick in &world.bricks {
        let light = Light {
            grown: 1.0,
            flash: 0.0,
            beacon: 0.0,
            time: age,
        };
        bricks::draw(ink, brick, palette, &light);
    }
    ink.rect(-12.0, -12.0, WIDTH + 24.0, HEIGHT + 24.0, fade(NIGHT, 0.68));

    // The last ball comes to rest.
    let bounce = (age * 3.2).cos().abs() * (-age * 1.3).exp();
    let ball = vec2(640.0, 584.0 - 180.0 * bounce);
    ink.ellipse(
        vec2(640.0, 600.0),
        vec2(34.0 - 16.0 * bounce, 6.0),
        fade(NIGHT, 0.5),
    );
    ink.circle(ball, 34.0, fade(palette.neon, 0.16));
    ink.circle(ball, 17.0, mix(palette.neon, WHITE, 0.5));
    ink.circle(ball - vec2(2.4, 3.0), 11.0, WHITE);

    let words = |ink: &mut Ink, text: &str, y: f32, size: f32, colour: Color| {
        let style = Style::new(size, colour).weight(0.19).spread(0.06).centred();
        letters.write(ink, text, vec2(640.0, y), &style);
    };
    neon(
        ink,
        letters,
        "GOOD GAME",
        vec2(640.0, 92.0),
        64.0,
        palette.neon,
    );
    let text = format!("YOU REACHED WALL {} OF {WALLS}", world.wall);
    words(ink, &text, 204.0, 24.0, PALE);
    words(ink, WALL_NAMES[world.wall - 1], 246.0, 24.0, palette.neon);
    words(ink, "SCORE", 318.0, 18.0, palette.neon);
    words(ink, &world.score.to_string(), 346.0, 54.0, WHITE);
}

// --- the icon ------------------------------------------------------------------------

/// Three bricks, one of them breaking, and the ball that did it.
/// One brick, and the ball that has just hit it.
pub fn icon(ink: &mut Ink) {
    backdrop::sky(ink, &PLUM);
    let lamp = vec2(640.0, 760.0);
    for k in 0..5 {
        let angle = -PI / 2.0 + (k as f32 - 2.0) * 0.36;
        let far = |off: f32| lamp + Vec2::from_angle(angle + off) * 900.0;
        ink.convex(&[lamp, far(-0.1), far(0.1)], fade(PLUM.motif, 0.13));
    }

    let ball = vec2(690.0, 478.0);
    for k in (0..14).rev() {
        let t = k as f32 / 14.0;
        let at = ball + vec2(-300.0, 290.0) * t;
        ink.circle(at, 100.0 * (1.0 - t * 0.6), fade(PLUM.neon, 0.09));
    }
    // Drawn here, because a pane's edges are too fine for one this big.
    let glass = PLUM.glass[1];
    let layers = [
        (vec2(290.0, 142.0), 0.0, mix(glass, NIGHT, 0.75)),
        (vec2(274.0, 126.0), 0.0, mix(glass, NIGHT, 0.3)),
        (vec2(274.0, 112.0), -14.0, mix(glass, WHITE, 0.6)),
        (vec2(250.0, 98.0), 0.0, glass),
    ];
    for (half, up, colour) in layers {
        let corner = vec2(640.0, 220.0 + up) - half;
        ink.rect(corner.x, corner.y, half.x * 2.0, half.y * 2.0, colour);
    }
    let gleam = [
        (500.0, 122.0),
        (590.0, 122.0),
        (500.0, 318.0),
        (410.0, 318.0),
    ];
    ink.convex(&gleam.map(Vec2::from), fade(WHITE, 0.3));
    for k in 0..9 {
        let way = Vec2::from_angle(PI * (0.08 + 0.105 * k as f32));
        let at = vec2(690.0, 372.0) + way * vec2(230.0, 90.0 + 60.0 * hash(3, k));
        let size = 24.0 + 16.0 * hash(4, k);
        shard(ink, at, k as f32 * 1.9, size, PLUM.glass[1]);
    }
    ink.circle(ball, 136.0, fade(PLUM.neon, 0.25));
    ink.circle(ball, 104.0, mix(PLUM.neon, WHITE, 0.45));
    ink.circle(ball - vec2(13.0, 17.0), 74.0, WHITE);
}
