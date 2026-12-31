//! The eight halls behind the floors: their walls, and everybody who is on show there. They
//! are printed once, part of the way to the colour of the wall so that they stay behind. Only
//! their eyes are drawn anew, because those follow Bonny.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::exhibits::{self as show, Sitter};
use super::figure::{Figure, fill};
use super::hall::Tiles;
use super::paint::{
    CREAM, GAY, GOLD, INK, LEAF, PINK, SKY, Slim, TEAL, VIOLET, flower, rays, star, stars, still,
};
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::random::hash;

pub struct Room {
    pub wall: Color,
    pub tiles: Tiles,
    /// The light behind its dinosaur.
    pub glow: Color,
    paint: fn(&mut Wall),
}

/// In the order of the halls.
pub const ROOMS: [Room; 8] = [
    Room {
        wall: hex(0x520c34),
        tiles: (hex(0x0c7c84), hex(0xffc040)),
        glow: hex(0xd8286c),
        paint: masks,
    },
    Room {
        wall: hex(0x141c58),
        tiles: (hex(0xa82c74), hex(0x7cf0a8)),
        glow: hex(0x5c50e0),
        paint: butterflies,
    },
    Room {
        wall: hex(0x0c2c44),
        tiles: (hex(0x5c2c9c), hex(0xf4d0ff)),
        glow: hex(0x2890b8),
        paint: mirrors,
    },
    Room {
        wall: hex(0x06381c),
        tiles: (hex(0x9c3c18), hex(0xffd040)),
        glow: hex(0x1c9c54),
        paint: jungle,
    },
    Room {
        wall: hex(0x26303c),
        tiles: (hex(0xb84c18), hex(0x6ce8f0)),
        glow: hex(0x4c84b0),
        paint: robots,
    },
    Room {
        wall: hex(0x30162c),
        tiles: (hex(0x2c6c54), hex(0xe0e078)),
        glow: hex(0x8c3c80),
        paint: library,
    },
    Room {
        wall: hex(0x440a14),
        tiles: (hex(0x3c3058), hex(0xff8430)),
        glow: hex(0xe04018),
        paint: volcano,
    },
    Room {
        wall: hex(0x0c1250),
        tiles: (hex(0x2c54c0), hex(0xffdc78)),
        glow: hex(0x3c54e0),
        paint: dome,
    },
];

/// Somebody with eyes, in the picture.
#[derive(Debug, Clone)]
pub struct Watcher {
    /// Each eye, and its size.
    pub eyes: Vec<(Vec2, f32)>,
    pub mouth: Option<(Vec2, f32)>,
}

/// A wall being painted.
pub struct Wall<'a> {
    pub ink: &'a mut Ink,
    seen: &'a mut Vec<Watcher>,
    colour: Color,
}

/// How far everything on show is mixed into the wall.
const HAZE: f32 = 0.46;

impl Wall<'_> {
    /// Hangs or stands somebody here. A `size` less than nothing turns them round.
    fn put(&mut self, at: (f32, f32), size: f32, who: fn(&mut Figure) -> Sitter) {
        self.put_in(at, size, HAZE, who);
    }

    fn put_in(&mut self, at: (f32, f32), size: f32, haze: f32, who: fn(&mut Figure) -> Sitter) {
        let place = Place::new(vec2(at.0, at.1)).scaled(size, size.abs());
        let mut f = Figure::placed(place);
        let sitter = who(&mut f);
        f.draw_behind(self.ink, self.colour, haze);
        let there = |(at, r): ((f32, f32), f32)| (f.at(at), r * size.abs());
        self.seen.push(Watcher {
            eyes: sitter.eyes.into_iter().map(there).collect(),
            mouth: sitter.mouth.map(there),
        });
    }

    fn tone(&self, colour: Color, haze: f32) -> Color {
        mix(colour, self.colour, haze)
    }

    fn shape(&mut self, points: &[(f32, f32)], colour: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
        fill(self.ink, &points, colour);
    }
}

/// A hall's wall, and those on it who watch.
pub fn paint(hall: usize) -> (Slim, Vec<Watcher>) {
    let room = &ROOMS[hall - 1];
    let mut seen = Vec::new();
    let print = still(|ink| {
        ink.rect(-30.0, -30.0, 1_340.0, 780.0, room.wall);
        (room.paint)(&mut Wall {
            ink,
            seen: &mut seen,
            colour: room.wall,
        });
    });
    (print, seen)
}

/// Rings of light round a place, each a little paler than the wall.
fn rings(wall: &mut Wall, at: Vec2, radii: &[f32], paint: Color) {
    for (k, &radius) in radii.iter().enumerate() {
        let much = 0.88 - 0.1 * k as f32;
        let colour = wall.tone(paint, much);
        wall.ink.circle(at, radius, colour);
    }
}

fn pillar(wall: &mut Wall, x: f32, half: f32, paint: Color) {
    let (dark, mid, lit) = (
        wall.tone(mix(paint, INK, 0.4), 0.35),
        wall.tone(paint, 0.55),
        wall.tone(mix(paint, CREAM, 0.4), 0.55),
    );
    let ink = &mut *wall.ink;
    ink.rect(x - half, -20.0, half * 2.0, 760.0, mid);
    ink.rect(x + half * 0.3, -20.0, half * 0.7, 760.0, dark);
    for k in 0..3 {
        ink.rect(
            x - half * (0.8 - 0.42 * k as f32),
            -20.0,
            half * 0.13,
            760.0,
            if k == 0 { lit } else { dark },
        );
    }
    for y in [84.0, 640.0] {
        ink.rect(x - half * 1.4, y - 10.0, half * 2.8, 20.0, lit);
        ink.rect(x - half * 1.4, y + 2.0, half * 2.8, 8.0, dark);
    }
}

/// A wheel with teeth.
fn gear(wall: &mut Wall, at: Vec2, radius: f32, count: usize, paint: Color) {
    let colour = wall.tone(paint, 0.62);
    for k in 0..count {
        let way = Vec2::from_angle(k as f32 / count as f32 * TAU);
        let side = way.perp() * radius * 1.7 / count as f32;
        let (near, far) = (at + way * radius * 0.9, at + way * radius * 1.14);
        wall.ink.convex(
            &[near + side, far + side * 0.7, far - side * 0.7, near - side],
            colour,
        );
    }
    wall.ink.circle(at, radius, colour);
    wall.ink.crescent(
        &super::figure::ring(at, radius, 36),
        vec2(0.6, 0.8),
        0.14,
        20.0,
        mix(colour, INK, 0.3),
    );
    wall.ink.circle(at, radius * 0.72, wall.colour);
    for k in 0..5 {
        let way = Vec2::from_angle(k as f32 / 5.0 * TAU + 0.4);
        wall.ink
            .line(at, at + way * radius * 0.8, radius * 0.14, colour);
    }
    wall.ink.circle(at, radius * 0.24, colour);
    wall.ink.circle(at, radius * 0.1, wall.colour);
}

/// A string of small flags, hung between two places.
fn bunting(wall: &mut Wall, from: Vec2, to: Vec2, sag: f32) {
    let count = (from.distance(to) / 34.0) as usize;
    let at = |t: f32| from.lerp(to, t) + vec2(0.0, sag * (t * PI).sin());
    let line: Vec<Vec2> = (0..=count).map(|k| at(k as f32 / count as f32)).collect();
    let thread = wall.tone(CREAM, 0.6);
    wall.ink.stroke(&line, 2.0, thread, false);
    for k in 0..count {
        let (a, b) = (
            at((k as f32 + 0.14) / count as f32),
            at((k as f32 + 0.86) / count as f32),
        );
        let paint = wall.tone(GAY[k % GAY.len()], 0.56);
        wall.ink
            .convex(&[a, b, (a + b) / 2.0 + vec2(0.0, 25.0)], paint);
    }
}

fn masks(wall: &mut Wall) {
    let sun = vec2(640.0, 300.0);
    rings(wall, sun, &[600.0, 460.0, 330.0, 214.0], hex(0xff4c8c));
    rays(wall.ink, sun, 900.0, 20, 0.0, fade(hex(0xff8c50), 0.09));
    for (from, to, sag) in [
        (vec2(-20.0, 66.0), vec2(500.0, 66.0), 34.0),
        (vec2(500.0, 66.0), vec2(800.0, 66.0), 20.0),
        (vec2(800.0, 66.0), vec2(1_300.0, 66.0), 34.0),
        (vec2(-20.0, 396.0), vec2(400.0, 392.0), 26.0),
        (vec2(810.0, 392.0), vec2(1_300.0, 396.0), 26.0),
    ] {
        bunting(wall, from, to, sag);
    }
    // Each hangs on a painted shield.
    for (x, y, r, paint) in [
        (130.0, 282.0, 66.0, VIOLET),
        (356.0, 286.0, 62.0, hex(0x1c7c8c)),
        (880.0, 286.0, 62.0, hex(0x1c7c8c)),
        (1_120.0, 282.0, 66.0, VIOLET),
        (324.0, 446.0, 60.0, hex(0xb85c1c)),
        (884.0, 446.0, 60.0, hex(0xb85c1c)),
        (236.0, 612.0, 62.0, VIOLET),
        (650.0, 612.0, 62.0, hex(0x1c7c8c)),
        (1_050.0, 612.0, 62.0, VIOLET),
    ] {
        let at = vec2(x, y);
        let (edge, inside) = (wall.tone(mix(paint, INK, 0.5), 0.3), wall.tone(paint, 0.6));
        wall.ink.circle(at, r + 5.0, edge);
        wall.ink.circle(at, r, inside);
        for k in 0..12 {
            let way = Vec2::from_angle(k as f32 / 12.0 * TAU);
            let dot = wall.tone(GOLD, 0.5);
            wall.ink.circle(at + way * (r - 7.0), 3.0, dot);
        }
    }
    wall.put_in((640.0, 300.0), 1.45, 0.4, show::sun_mask);
    wall.put((130.0, 284.0), 1.0, show::jaguar_mask);
    wall.put((356.0, 290.0), 0.86, show::bird_mask);
    wall.put((880.0, 290.0), 0.86, show::moon_mask);
    wall.put((1_120.0, 286.0), 0.86, show::goat_mask);
    wall.put((324.0, 446.0), 1.0, show::comedy);
    wall.put((884.0, 446.0), 1.0, show::tragedy);
    wall.put((236.0, 612.0), 0.84, show::goat_mask);
    wall.put((650.0, 612.0), 1.0, show::jaguar_mask);
    wall.put((1_050.0, 612.0), 0.9, show::bird_mask);
}

/// A leaf with a rib, from its stalk to its tip.
fn leaf(wall: &mut Wall, at: Vec2, turn: f32, long: f32, paint: Color) {
    let way = Vec2::from_angle(turn);
    let side = way.perp() * long * 0.17;
    let place = |along: f32, out: f32| at + way * long * along + side * out;
    let (lit, dark) = (wall.tone(paint, 0.42), wall.tone(mix(paint, INK, 0.4), 0.3));
    wall.ink.convex(
        &[at, place(0.3, 0.9), place(0.62, 1.0), place(1.0, 0.0)],
        lit,
    );
    wall.ink.convex(
        &[at, place(0.3, -0.9), place(0.62, -1.0), place(1.0, 0.0)],
        dark,
    );
    let rib = wall.tone(mix(paint, CREAM, 0.4), 0.4);
    wall.ink.line(at, place(0.98, 0.0), 3.0, rib);
    for k in 1..5 {
        let t = 0.17 * k as f32 + 0.05;
        wall.ink
            .line(place(t, 0.0), place(t + 0.13, 0.72), 1.8, dark);
    }
}

/// A clump of leaves, spread from one angle to another.
fn clump(
    wall: &mut Wall,
    at: (f32, f32),
    turns: (f32, f32),
    count: usize,
    long: f32,
    paints: &[Color],
) {
    for k in 0..count {
        let turn = turns.0 + (turns.1 - turns.0) * k as f32 / (count - 1) as f32;
        let long = long * (0.85 + 0.3 * hash(9, k as i64));
        leaf(wall, vec2(at.0, at.1), turn, long, paints[k % paints.len()]);
    }
}

fn butterflies(wall: &mut Wall) {
    // The evening sky, through a house of glass.
    let foot = vec2(640.0, 700.0);
    for (k, radius) in [640.0, 520.0, 400.0, 280.0].into_iter().enumerate() {
        let paint = wall.tone(hex(0xb050d8), 0.88 - 0.1 * k as f32);
        wall.ink.circle(foot, radius, paint);
    }
    stars(
        wall.ink,
        vec2(0.0, 60.0),
        vec2(1_280.0, 260.0),
        40,
        5,
        wall.tone(CREAM, 0.5),
    );
    let iron = wall.tone(hex(0x50c8b8), 0.62);
    for radius in [640.0, 480.0] {
        let arch: Vec<Vec2> = (0..=36)
            .map(|k| foot + Vec2::from_angle(PI + PI * k as f32 / 36.0) * radius)
            .collect();
        wall.ink.stroke(&arch, 6.0, iron, false);
    }
    for k in 1..12 {
        let way = Vec2::from_angle(PI + PI * k as f32 / 12.0);
        wall.ink.line(
            foot + way * 120.0,
            foot + way * 900.0,
            if k % 3 == 0 { 7.0 } else { 3.6 },
            iron,
        );
    }
    let greens = [LEAF, hex(0x1c8c7c), hex(0x4cb87c)];
    clump(wall, (-20.0, 720.0), (-1.4, -0.1), 5, 190.0, &greens);
    clump(
        wall,
        (1_300.0, 720.0),
        (-PI + 0.1, -PI + 1.4),
        5,
        190.0,
        &greens,
    );
    // Flowers along the foot of the glass.
    for k in 0..12_i64 {
        let x = 60.0 + 106.0 * k as f32 + 26.0 * hash(31, k);
        let high = 24.0 + 34.0 * hash(32, k);
        let stem = wall.tone(LEAF, 0.5);
        wall.ink
            .line(vec2(x, 700.0), vec2(x, 690.0 - high), 4.0, stem);
        let paint = wall.tone([PINK, GOLD, SKY][(k % 3) as usize], 0.5);
        let heart = wall.tone(CREAM, 0.4);
        flower(wall.ink, vec2(x, 688.0 - high), 17.0, 6, hash(33, k), paint);
        wall.ink.circle(vec2(x, 688.0 - high), 5.0, heart);
    }
    wall.put((640.0, 308.0), 1.95, show::butterfly);
    wall.put((210.0, 290.0), 1.0, show::blue_butterfly);
    wall.put((950.0, 290.0), 0.95, show::green_butterfly);
    wall.put((1_190.0, 270.0), 0.86, show::butterfly);
    wall.put((330.0, 124.0), 0.72, show::green_butterfly);
    wall.put((900.0, 124.0), 0.7, show::blue_butterfly);
    wall.put((260.0, 452.0), 0.94, show::chrysalis);
    wall.put((1_050.0, 442.0), 0.94, show::chrysalis);
    wall.put((566.0, 446.0), 0.92, show::blue_butterfly);
    wall.put((744.0, 446.0), 0.86, show::green_butterfly);
    wall.put((462.0, 678.0), 1.0, show::caterpillar);
    wall.put((330.0, 678.0), 1.0, show::daisy);
    wall.put((760.0, 678.0), 1.0, show::daisy);
    wall.put((1_140.0, 678.0), 1.0, show::daisy);
}

fn mirrors(wall: &mut Wall) {
    // Diamonds on the wall, and lamps between them.
    for row in 0..7 {
        for column in 0..13 {
            let at = vec2(
                110.0 * column as f32 - if row % 2 == 0 { 0.0 } else { 55.0 },
                40.0 + 104.0 * row as f32,
            );
            let paint = [hex(0x5cc8e8), hex(0x9c6cf0)][(row + column) % 2];
            let paint = wall.tone(paint, 0.86 - 0.08 * ((row + column) % 3) as f32);
            let (x, y) = (vec2(52.0, 0.0), vec2(0.0, 98.0));
            wall.ink.convex(&[at - y, at + x, at + y, at - x], paint);
        }
    }
    let middle = vec2(640.0, 280.0);
    // The largest mirror shows more mirrors, and those show more.
    let gold = wall.tone(GOLD, 0.45);
    let glass = wall.tone(hex(0x38a8c8), 0.55);
    for (k, share) in [1.0, 0.72, 0.5, 0.33].into_iter().enumerate() {
        let size = vec2(172.0, 206.0) * share;
        wall.ink.ellipse(
            middle,
            size + vec2(13.0, 13.0) * share,
            mix(wall.colour, INK, 0.6),
        );
        wall.ink
            .ellipse(middle, size + vec2(9.0, 9.0) * share, gold);
        wall.ink
            .ellipse(middle, size, mix(glass, INK, 0.1 + 0.16 * k as f32));
    }
    for k in 0..20 {
        let way = Vec2::from_angle(k as f32 / 20.0 * TAU);
        let bulb = wall.tone(hex(0xfff0a8), 0.25);
        wall.ink
            .circle(middle + way * vec2(186.0, 220.0), 7.0, bulb);
    }
    for x in [62.0, 1_218.0] {
        pillar(wall, x, 22.0, hex(0x8c6ce0));
    }
    wall.put_in((640.0, 280.0), 1.0, 0.4, show::plain_mirror);
    wall.put((250.0, 284.0), 1.0, show::wrong_mirror);
    wall.put((1_024.0, 284.0), 1.0, show::leaning_mirror);
    wall.put((220.0, 446.0), 1.0, show::tall_mirror);
    wall.put((560.0, 446.0), 1.0, show::plain_mirror);
    wall.put((740.0, 446.0), 1.0, show::wrong_mirror);
    wall.put((1_070.0, 446.0), 1.0, show::tall_mirror);
    wall.put((264.0, 612.0), 1.0, show::leaning_mirror);
    wall.put((524.0, 626.0), 0.8, show::wide_mirror);
    wall.put((986.0, 612.0), 1.0, show::plain_mirror);
}

fn jungle(wall: &mut Wall) {
    let sun = vec2(640.0, 260.0);
    rings(wall, sun, &[600.0, 470.0, 350.0, 240.0], hex(0xa8e040));
    // Trunks, a long way off and then nearer.
    for (x, wide, haze) in [
        (210.0, 40.0, 0.78),
        (520.0, 34.0, 0.78),
        (800.0, 38.0, 0.78),
        (1_080.0, 42.0, 0.78),
        (60.0, 62.0, 0.62),
        (1_226.0, 62.0, 0.62),
    ] {
        let bark = wall.tone(hex(0x7c4c30), haze);
        wall.shape(
            &[
                (x - wide * 0.4, -20.0),
                (x + wide * 0.4, -20.0),
                (x + wide * 0.5, 600.0),
                (x + wide, 740.0),
                (x - wide, 740.0),
                (x - wide * 0.5, 600.0),
            ],
            bark,
        );
        wall.ink.rect(
            x + wide * 0.14,
            -20.0,
            wide * 0.24,
            640.0,
            mix(bark, INK, 0.3),
        );
    }
    // Creepers.
    for k in 0..7_i64 {
        let (from, long) = (
            vec2(90.0 + 180.0 * k as f32, 50.0),
            90.0 + 180.0 * hash(21, k),
        );
        let paint = wall.tone(hex(0x58a838), 0.56);
        let line: Vec<Vec2> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                from + vec2(16.0 * (t * 6.0 + k as f32).sin(), long * t)
            })
            .collect();
        wall.ink.stroke(&line, 4.0, paint, false);
        for (i, &at) in line.iter().enumerate().skip(2).step_by(2) {
            leaf(wall, at, if i % 4 == 0 { 0.5 } else { 2.6 }, 30.0, LEAF);
        }
    }
    let greens = [LEAF, hex(0x1c8c5c), hex(0x74b02c)];
    for (at, turns, count, long) in [
        ((-20.0, 730.0), (-1.5, -0.1), 5, 260.0),
        ((1_300.0, 730.0), (-PI + 0.1, -PI + 1.5), 5, 260.0),
        ((-20.0, 60.0), (-0.1, 1.4), 5, 210.0),
        ((1_300.0, 60.0), (PI - 1.4, PI + 0.1), 5, 210.0),
        ((450.0, 740.0), (-2.4, -0.7), 5, 160.0),
        ((840.0, 740.0), (-2.4, -0.7), 5, 160.0),
    ] {
        clump(wall, at, turns, count, long, &greens);
    }
    for (x, y, paint) in [
        (300.0, 640.0, PINK),
        (640.0, 650.0, hex(0xff7a28)),
        (1_010.0, 640.0, PINK),
        (240.0, 96.0, hex(0xff7a28)),
        (1_040.0, 96.0, PINK),
    ] {
        let (petal, heart) = (wall.tone(paint, 0.42), wall.tone(GOLD, 0.4));
        flower(wall.ink, vec2(x, y), 30.0, 7, 0.4, petal);
        wall.ink.circle(vec2(x, y), 9.0, heart);
    }
    wall.put((640.0, 280.0), 1.5, show::sloth);
    wall.put((230.0, 290.0), 1.05, show::toucan);
    wall.put((1_120.0, 290.0), 0.95, show::snake);
    wall.put((410.0, 446.0), 1.05, show::chameleon);
    wall.put((880.0, 440.0), -1.0, show::toucan);
    wall.put((1_160.0, 518.0), 1.05, show::monkey);
    wall.put((282.0, 518.0), 1.05, show::monkey);
    wall.put((250.0, 678.0), 1.15, show::tree_frog);
    wall.put((760.0, 678.0), 1.15, show::tree_frog);
    wall.put((1_014.0, 610.0), -0.86, show::chameleon);
}

fn robots(wall: &mut Wall) {
    // Panels, pipes and wheels.
    for row in 0..6 {
        for column in 0..9 {
            let at = vec2(150.0 * column as f32 - 34.0, 56.0 + 116.0 * row as f32);
            let shade = [0.9, 0.84, 0.87][(row * 2 + column) % 3];
            let paint = wall.tone(hex(0x88c0e0), shade);
            wall.ink.rect(at.x, at.y, 144.0, 110.0, paint);
            let bolt = wall.tone(hex(0xa8d0e8), 0.7);
            for (x, y) in [(9.0, 9.0), (135.0, 9.0), (9.0, 101.0), (135.0, 101.0)] {
                wall.ink
                    .rect(at.x + x - 2.5, at.y + y - 2.5, 5.0, 5.0, bolt);
            }
        }
    }
    for (x, y, r, count) in [
        (110.0, 130.0, 74.0, 13),
        (1_176.0, 134.0, 74.0, 13),
        (250.0, 640.0, 54.0, 10),
        (1_030.0, 640.0, 54.0, 10),
    ] {
        gear(wall, vec2(x, y), r, count, hex(0xe07c30));
    }
    let copper = wall.tone(hex(0xe87840), 0.5);
    for pipe in [
        &[(-20.0, 408.0), (90.0, 408.0), (90.0, 740.0)][..],
        &[(1_300.0, 408.0), (1_190.0, 408.0), (1_190.0, 740.0)],
        &[(330.0, 40.0), (330.0, 180.0), (420.0, 180.0)],
        &[(950.0, 40.0), (950.0, 180.0), (860.0, 180.0)],
    ] {
        let line: Vec<Vec2> = pipe.iter().map(|&(x, y)| vec2(x, y)).collect();
        wall.ink.stroke(&line, 20.0, mix(copper, INK, 0.45), false);
        wall.ink.stroke(&line, 14.0, copper, false);
        for &at in &line {
            wall.ink.circle(at, 13.0, mix(copper, CREAM, 0.18));
        }
    }
    // Lights that say nothing in particular.
    for k in 0..30_i64 {
        let at = vec2(1_260.0 * hash(51, k) + 10.0, 74.0 + 590.0 * hash(52, k));
        let paint = [TEAL, hex(0xff5c4c), GOLD][(k % 3) as usize];
        let (edge, light) = (mix(wall.colour, INK, 0.4), wall.tone(paint, 0.35));
        wall.ink.circle(at, 6.5, edge);
        wall.ink.circle(at, 4.0, light);
    }
    wall.put_in((640.0, 318.0), 1.0, 0.42, show::giant_robot);
    wall.put((200.0, 358.0), 1.05, show::wheel_robot);
    wall.put((1_080.0, 358.0), 1.05, show::box_robot);
    wall.put((160.0, 518.0), 1.0, show::robot_dog);
    wall.put((1_120.0, 518.0), -1.0, show::robot_dog);
    wall.put((400.0, 484.0), 0.8, show::drone);
    wall.put((880.0, 484.0), 0.8, show::drone);
    wall.put((380.0, 678.0), 1.05, show::box_robot);
    wall.put((880.0, 678.0), 1.05, show::wheel_robot);
}

/// Shelves of books, from one side to the other.
fn shelves(wall: &mut Wall, left: f32, right: f32, top: f32, rows: usize, seed: u64) {
    let wood = wall.tone(hex(0x9c5838), 0.6);
    let dark = mix(wall.colour, INK, 0.5);
    let high = 74.0;
    wall.ink.rect(
        left - 9.0,
        top - 14.0,
        right - left + 18.0,
        high * rows as f32 + 22.0,
        wood,
    );
    let books = [
        hex(0xb83c50),
        hex(0x2c7c74),
        hex(0xc88830),
        hex(0x5c48a8),
        hex(0x7c9c40),
        hex(0xa04880),
    ];
    for row in 0..rows {
        let y = top + high * row as f32;
        wall.ink.rect(left, y, right - left, high - 9.0, dark);
        let mut x = left + 3.0;
        let mut k = 100 * row as i64;
        while x < right - 20.0 {
            k += 1;
            let wide = 9.0 + 11.0 * hash(seed, k);
            let tall = 40.0 + 20.0 * hash(seed + 1, k);
            // Here and there is a gap, for whoever has taken a book.
            if hash(seed + 2, k) > 0.1 {
                let paint = wall.tone(books[(hash(seed + 3, k) * 5.99) as usize], 0.64);
                let foot = y + high - 9.0;
                wall.ink.rect(x, foot - tall, wide, tall, paint);
                wall.ink
                    .rect(x, foot - tall + 7.0, wide, 3.0, mix(paint, GOLD, 0.35));
            }
            x += wide + 1.6;
        }
    }
}

fn library(wall: &mut Wall) {
    wall.ink.hard = true;
    shelves(wall, -20.0, 220.0, 74.0, 8, 71);
    shelves(wall, 1_060.0, 1_300.0, 74.0, 8, 75);
    shelves(wall, 380.0, 520.0, 74.0, 8, 79);
    shelves(wall, 760.0, 900.0, 74.0, 8, 83);
    wall.ink.hard = false;
    // A tall window, with the moon in it.
    let moon = vec2(640.0, 220.0);
    let edge = wall.tone(hex(0x9c5838), 0.45);
    let sky = wall.tone(hex(0x2c78a0), 0.42);
    wall.ink.circle(moon, 96.0, edge);
    wall.ink.rect(544.0, 220.0, 192.0, 300.0, edge);
    wall.ink.circle(moon, 85.0, sky);
    wall.ink.rect(555.0, 220.0, 170.0, 290.0, sky);
    wall.ink.circle(moon, 50.0, wall.tone(hex(0xe8ffc8), 0.2));
    for (x, y, r) in [(-14.0, -12.0, 10.0), (16.0, 8.0, 13.0), (-12.0, 22.0, 7.0)] {
        wall.ink
            .circle(moon + vec2(x, y), r, wall.tone(hex(0xb8d8a0), 0.25));
    }
    wall.ink.rect(636.0, 134.0, 8.0, 380.0, edge);
    wall.ink.rect(550.0, 300.0, 180.0, 8.0, edge);
    wall.ink.rect(550.0, 410.0, 180.0, 8.0, edge);
    // Cobwebs in the corners.
    for (x, way) in [(0.0, 1.0), (1_280.0, -1.0)] {
        let web = wall.tone(CREAM, 0.6);
        let at = vec2(x, 60.0);
        let ray = |k: usize, long: f32| {
            let turn = Vec2::from_angle(k as f32 / 4.0 * PI / 2.0);
            at + turn * vec2(way, 1.0) * long
        };
        for k in 0..=4 {
            wall.ink.line(at, ray(k, 118.0), 1.8, web);
        }
        for long in [44.0, 76.0, 106.0] {
            let ring: Vec<Vec2> = (0..=4).map(|k| ray(k, long)).collect();
            wall.ink.stroke(&ring, 1.8, web, false);
        }
    }
    wall.put_in((640.0, 440.0), 1.2, 0.36, show::ghost);
    wall.put((240.0, 358.0), 1.05, show::owl);
    wall.put((1_020.0, 358.0), 1.05, show::armchair);
    wall.put((450.0, 358.0), 1.0, show::candle);
    wall.put((830.0, 358.0), 1.0, show::biting_book);
    wall.put((190.0, 446.0), 1.0, show::reader);
    wall.put((1_060.0, 446.0), 1.0, show::ghost);
    wall.put((430.0, 678.0), 1.05, show::armchair);
    wall.put((180.0, 678.0), 1.0, show::biting_book);
    wall.put((842.0, 678.0), 1.0, show::owl);
    wall.put((1_060.0, 678.0), 1.05, show::candle);
}

fn volcano(wall: &mut Wall) {
    let top = vec2(640.0, 230.0);
    rings(wall, top, &[640.0, 500.0, 370.0, 250.0], hex(0xff6030));
    // What comes out of it.
    for (k, (reach, paint)) in [
        (170.0, hex(0xff5c20)),
        (120.0, hex(0xff9c30)),
        (66.0, hex(0xffe080)),
    ]
    .into_iter()
    .enumerate()
    {
        let paint = wall.tone(paint, 0.4 - 0.04 * k as f32);
        for i in 0..7 {
            let turn = -PI * (0.2 + 0.6 * i as f32 / 6.0);
            let way = Vec2::from_angle(turn);
            let long = reach * [0.7, 1.0, 0.8, 1.15, 0.8, 1.0, 0.7][i];
            let side = way.perp() * reach * 0.13;
            let base = top + vec2(0.0, 26.0);
            wall.ink.convex(
                &[
                    base - side,
                    base + way * long * 0.7 - side,
                    base + way * long,
                    base + way * long * 0.7 + side,
                    base + side,
                ],
                paint,
            );
        }
    }
    let hill = wall.tone(hex(0xa03c5c), 0.42);
    wall.shape(
        &[
            (550.0, 236.0),
            (600.0, 250.0),
            (680.0, 246.0),
            (730.0, 236.0),
            (850.0, 440.0),
            (1_040.0, 740.0),
            (240.0, 740.0),
            (430.0, 440.0),
        ],
        hill,
    );
    wall.shape(
        &[
            (692.0, 244.0),
            (730.0, 236.0),
            (850.0, 440.0),
            (1_040.0, 740.0),
            (830.0, 740.0),
            (740.0, 440.0),
        ],
        mix(hill, INK, 0.32),
    );
    let lava = wall.tone(hex(0xff7a24), 0.3);
    let hot = wall.tone(hex(0xffd060), 0.3);
    for run in [
        [
            (566.0, 240.0),
            (520.0, 330.0),
            (500.0, 430.0),
            (420.0, 560.0),
            (400.0, 740.0),
        ],
        [
            (716.0, 240.0),
            (770.0, 340.0),
            (800.0, 450.0),
            (880.0, 570.0),
            (890.0, 740.0),
        ],
    ] {
        let line: Vec<Vec2> = run.iter().map(|&(x, y)| vec2(x, y)).collect();
        wall.ink.ribbon(&line, |k| (18.0 + 9.0 * k as f32, lava));
        wall.ink.ribbon(&line, |k| (6.0 + 3.0 * k as f32, hot));
    }
    // Cracks in the rock on both sides, with fire in them.
    for (k, crack) in [
        [
            (-10.0, 470.0),
            (70.0, 440.0),
            (110.0, 480.0),
            (190.0, 450.0),
        ],
        [
            (1_290.0, 470.0),
            (1_210.0, 440.0),
            (1_170.0, 480.0),
            (1_100.0, 446.0),
        ],
        [
            (-10.0, 640.0),
            (90.0, 610.0),
            (150.0, 650.0),
            (240.0, 620.0),
        ],
        [
            (1_290.0, 640.0),
            (1_200.0, 606.0),
            (1_130.0, 650.0),
            (1_060.0, 620.0),
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let line: Vec<Vec2> = crack.iter().map(|&(x, y)| vec2(x, y)).collect();
        wall.ink
            .ribbon(&line, |i| (15.0 - 4.0 * i as f32 + k as f32, lava));
    }
    for k in 0..26_i64 {
        let at = vec2(1_280.0 * hash(61, k), 70.0 + 430.0 * hash(62, k));
        let spark = wall.tone(hex(0xffb040), 0.3);
        wall.ink.circle(at, 2.0 + 3.0 * hash(63, k), spark);
    }
    wall.put_in((640.0, 440.0), 1.05, 0.3, show::mountain);
    wall.put((160.0, 290.0), 1.05, show::lava_bomb);
    wall.put((1_120.0, 290.0), -1.05, show::lava_bomb);
    wall.put((430.0, 296.0), 0.8, show::lava_bomb);
    wall.put((200.0, 128.0), 0.95, show::smoke);
    wall.put((1_060.0, 128.0), 0.95, show::smoke);
    wall.put((120.0, 518.0), 1.05, show::columns);
    wall.put((1_170.0, 518.0), -1.05, show::columns);
    wall.put((372.0, 678.0), -1.1, show::fire_lizard);
    wall.put((908.0, 678.0), 1.1, show::fire_lizard);
    wall.put((740.0, 678.0), 1.05, show::columns);
}

fn dome(wall: &mut Wall) {
    // The inside of a painted roof, seen from below, with a window at the top.
    let eye = vec2(640.0, 240.0);
    let gold = wall.tone(GOLD, 0.45);
    rings(wall, eye, &[640.0, 520.0], hex(0x5078ff));
    for (radius, paint) in [
        (436.0, hex(0x7c50e0)),
        (330.0, hex(0x3c70f0)),
        (214.0, hex(0x8c5cf0)),
    ] {
        let paint = wall.tone(paint, 0.64);
        wall.ink.circle(eye, radius + 7.0, gold);
        wall.ink.circle(eye, radius, paint);
    }
    for k in 0..24 {
        let way = Vec2::from_angle((k as f32 + 0.5) / 24.0 * TAU);
        wall.ink
            .line(eye + way * 116.0, eye + way * 436.0, 4.0, gold);
        let next = Vec2::from_angle((k as f32 + 1.0) / 24.0 * TAU);
        let light = wall.tone(hex(0xffe8a0), 0.42);
        star(
            wall.ink,
            eye + next * 384.0,
            17.0,
            5,
            next.y.atan2(next.x),
            light,
        );
        wall.ink.circle(eye + next * 274.0, 4.0, light);
        wall.ink.circle(eye + next * 172.0, 6.0, light);
    }
    wall.ink.circle(eye, 124.0, gold);
    wall.ink.circle(eye, 112.0, wall.tone(hex(0x081040), 0.3));
    stars(
        wall.ink,
        vec2(556.0, 156.0),
        vec2(168.0, 168.0),
        20,
        8,
        wall.tone(CREAM, 0.2),
    );
    // The cornice that the roof stands on.
    let marble = wall.tone(hex(0xd8d0f0), 0.62);
    for x in [40.0, 380.0, 900.0, 1_240.0] {
        pillar(wall, x, 24.0, hex(0x90a0e0));
    }
    wall.ink.rect(-20.0, 520.0, 1_320.0, 26.0, marble);
    wall.ink
        .rect(-20.0, 540.0, 1_320.0, 6.0, mix(marble, INK, 0.4));
    for k in 0..33 {
        wall.ink.rect(
            40.0 * k as f32 - 10.0,
            546.0,
            20.0,
            10.0,
            mix(marble, INK, 0.2),
        );
    }
    wall.put_in((500.0, 256.0), 0.9, 0.4, show::chandelier);
    wall.put_in((780.0, 256.0), 0.9, 0.4, show::chandelier);
    wall.put((300.0, 290.0), 1.1, show::star_bear);
    wall.put((980.0, 290.0), -1.1, show::star_bear);
    wall.put((130.0, 126.0), 0.9, show::comet);
    wall.put((1_150.0, 126.0), -0.9, show::comet);
    wall.put((180.0, 518.0), 1.0, show::atlas);
    wall.put((1_100.0, 518.0), 1.0, show::atlas);
    wall.put((480.0, 518.0), 1.05, show::globe);
    wall.put((800.0, 518.0), 1.05, show::globe);
    wall.put((280.0, 678.0), 1.0, show::telescope);
    wall.put((1_010.0, 678.0), -1.0, show::telescope);
    wall.put((480.0, 678.0), 0.96, show::atlas);
    wall.put((790.0, 678.0), 0.96, show::atlas);
}
