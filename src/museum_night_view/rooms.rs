//! The eight halls behind the floors: their walls, and everybody who is on show there. They
//! are printed once, part of the way to the colour of the wall so that they stay behind. Only
//! their eyes are drawn anew, because those follow Bonny.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::exhibits::{self as show, Sitter};
use super::figure::{Figure, fill};
use super::hall::Tiles;
use super::paint::{CREAM, GOLD, INK, LEAF, Slim, rays, star, stars, still};
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::random::{hash, noise};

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
        wall: hex(0x36104e),
        tiles: (hex(0xb01c4c), hex(0xff8c2c)),
        glow: hex(0xb02068),
        paint: entrance,
    },
    Room {
        wall: hex(0x4c1622),
        tiles: (hex(0x9c5424), hex(0xf0b050)),
        glow: hex(0xd04c1c),
        paint: fossils,
    },
    Room {
        wall: hex(0x083c54),
        tiles: (hex(0x1450a8), hex(0xf0b030)),
        glow: hex(0x1488b4),
        paint: egypt,
    },
    Room {
        wall: hex(0x0a3a34),
        tiles: (hex(0x8c3424), hex(0xf4a838)),
        glow: hex(0x109c74),
        paint: clocks,
    },
    Room {
        wall: hex(0x1a0c36),
        tiles: (hex(0x6c2cac), hex(0x40e0e0)),
        glow: hex(0x7c34d8),
        paint: gems,
    },
    Room {
        wall: hex(0x06305e),
        tiles: (hex(0x0c7c8c), hex(0xff8068)),
        glow: hex(0x1494b8),
        paint: ocean,
    },
    Room {
        wall: hex(0x0c0c3a),
        tiles: (hex(0x3448a8), hex(0xff5c9c)),
        glow: hex(0x4c40d0),
        paint: space,
    },
    Room {
        wall: hex(0x4c1034),
        tiles: (hex(0x1c7044), hex(0xffc838)),
        glow: hex(0xd42c4c),
        paint: dinosaurs,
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

    /// A picture in a gold frame.
    fn hang(&mut self, at: (f32, f32), who: fn(&mut Figure) -> Sitter, paper: Color) {
        let (x, y) = at;
        let far = |colour: Color| mix(colour, self.colour, 0.4);
        let (w, h) = (48.0, 58.0);
        let ink = &mut *self.ink;
        ink.rect(x - w + 6.0, y - h + 8.0, w * 2.0, h * 2.0, fade(INK, 0.5));
        ink.rect(x - w, y - h, w * 2.0, h * 2.0, mix(self.colour, INK, 0.6));
        ink.rect(
            x - w + 2.0,
            y - h + 2.0,
            w * 2.0 - 4.0,
            h * 2.0 - 4.0,
            far(hex(0xb87820)),
        );
        ink.rect(x - w + 2.0, y - h + 2.0, w * 2.0 - 4.0, 3.0, far(CREAM));
        ink.rect(x - w + 2.0, y - h + 2.0, 3.0, h * 2.0 - 4.0, far(CREAM));
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            star(
                ink,
                vec2(x + sx * (w - 4.0), y + sy * (h - 4.0)),
                9.0,
                8,
                0.0,
                far(GOLD),
            );
        }
        ink.rect(
            x - w + 9.0,
            y - h + 9.0,
            w * 2.0 - 18.0,
            h * 2.0 - 18.0,
            mix(paper, INK, 0.45),
        );
        ink.ellipse(
            vec2(x, y - 6.0),
            vec2(35.0, 40.0),
            mix(paper, self.colour, 0.3),
        );
        self.put((x, y + h - 9.0), 1.0, who);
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

fn entrance(wall: &mut Wall) {
    // A rose window, with the moon in it.
    let moon = vec2(640.0, 300.0);
    rings(wall, moon, &[520.0, 400.0, 300.0], hex(0xc03c9c));
    let far = |colour: Color| mix(colour, hex(0x36104e), 0.4);
    wall.ink.circle(moon, 214.0, mix(hex(0x36104e), INK, 0.7));
    wall.ink.circle(moon, 204.0, far(hex(0xa8602c)));
    wall.ink.circle(moon, 194.0, mix(hex(0x36104e), INK, 0.7));
    let glass = [hex(0x2838b0), hex(0x7c1c8c), hex(0x1c6cb8), hex(0xb02470)];
    for k in 0..12 {
        let (a, b) = (
            (k as f32 + 0.06) / 12.0 * TAU,
            (k as f32 + 0.94) / 12.0 * TAU,
        );
        let at = |turn: f32, far: f32| moon + Vec2::from_angle(turn) * far;
        let middle = (a + b) / 2.0;
        let paint = far(glass[k % 4]);
        wall.ink.convex(
            &[
                at(a, 108.0),
                at(a, 160.0),
                at(middle, 186.0),
                at(b, 160.0),
                at(b, 108.0),
                at(middle, 104.0),
            ],
            paint,
        );
        wall.ink
            .circle(at(middle, 140.0), 12.0, mix(paint, CREAM, 0.3));
    }
    wall.ink.circle(moon, 94.0, far(hex(0xffe4a0)));
    wall.ink.crescent(
        &super::figure::ring(moon, 94.0, 40),
        vec2(0.7, 0.7),
        0.26,
        40.0,
        far(hex(0xe8a060)),
    );
    for (x, y, r) in [
        (-30.0, -26.0, 17.0),
        (24.0, 12.0, 22.0),
        (-22.0, 40.0, 11.0),
    ] {
        wall.ink.circle(moon + vec2(x, y), r, far(hex(0xe8b878)));
    }
    for x in [60.0, 380.0, 900.0, 1_220.0] {
        pillar(wall, x, 26.0, hex(0x7c3490));
    }
    // Curtains along the top.
    for k in 0..11 {
        let x = 128.0 * k as f32;
        let paint = wall.tone(hex(0xc01c48), 0.42);
        let dark = wall.tone(hex(0x6c1038), 0.3);
        wall.ink.ellipse(vec2(x, 44.0), vec2(74.0, 48.0), dark);
        wall.ink.ellipse(vec2(x, 38.0), vec2(66.0, 44.0), paint);
        wall.ink
            .rect(x - 60.0, 80.0, 120.0, 3.0, wall.tone(GOLD, 0.5));
    }
    wall.hang((150.0, 290.0), show::queen, hex(0x1c6c70));
    wall.hang((290.0, 288.0), show::admiral, hex(0x8c3050));
    wall.hang((1_050.0, 290.0), show::lord_cat, hex(0x30509c));
    wall.hang((1_166.0, 286.0), show::wig, hex(0x1c7c50));
    wall.hang((470.0, 606.0), show::admiral, hex(0x30509c));
    wall.hang((770.0, 606.0), show::queen, hex(0x8c5020));
    wall.put((260.0, 516.0), 1.0, show::bust);
    wall.put((1_010.0, 516.0), -1.0, show::bust);
    wall.put((1_170.0, 678.0), -1.05, show::lion);
}

fn fossils(wall: &mut Wall) {
    // Layers of rock, the oldest at the foot.
    let paints = [
        hex(0xc0481c),
        hex(0x8c1c50),
        hex(0xd88418),
        hex(0x14606c),
        hex(0xb03424),
        hex(0x701c60),
    ];
    for (k, paint) in paints.into_iter().enumerate() {
        let top = 60.0 + 118.0 * k as f32;
        let tops: Vec<f32> = (0..=33)
            .map(|i| {
                let x = i as f32 * 40.0;
                top + 34.0 * noise(40 + k as u64, x / 330.0) + 10.0 * noise(60 + k as u64, x / 90.0)
            })
            .collect();
        let paint = wall.tone(paint, 0.56);
        wall.ink
            .skyline(-10.0, 40.0, &tops, |_| (760.0, paint, paint));
        let line = mix(paint, CREAM, 0.16);
        let edge: Vec<Vec2> = tops
            .iter()
            .enumerate()
            .map(|(i, &y)| vec2(i as f32 * 40.0 - 10.0, y + 3.0))
            .collect();
        wall.ink
            .ribbon(&edge, |i| (3.0 + 2.0 * hash(7, i as i64), line));
        for i in 0..14 {
            let x = 1_280.0 * hash(80 + k as u64, i);
            let y = top + 45.0 + 60.0 * hash(90 + k as u64, i);
            let r = 3.0 + 7.0 * hash(95, i);
            wall.ink
                .ellipse(vec2(x, y), vec2(r * 1.6, r), mix(paint, INK, 0.22));
        }
    }
    wall.put((640.0, 330.0), 2.0, show::sea_reptile);
    wall.put((200.0, 300.0), 1.15, show::ammonite);
    wall.put((1_060.0, 296.0), -1.1, show::ammonite);
    wall.put((390.0, 124.0), 1.0, show::fish_bones);
    wall.put((860.0, 128.0), -1.0, show::fish_bones);
    wall.put((190.0, 450.0), 1.0, show::trilobite);
    wall.put((940.0, 446.0), 1.05, show::trilobite);
    wall.put((340.0, 612.0), 1.3, show::ammonite);
    wall.put((1_060.0, 606.0), 1.25, show::trilobite);
    wall.put((780.0, 620.0), 1.1, show::fish_bones);
}

fn egypt(wall: &mut Wall) {
    let sun = vec2(640.0, 270.0);
    rings(wall, sun, &[560.0, 430.0, 320.0], hex(0x20a8b0));
    rays(wall.ink, sun, 620.0, 24, 0.0, fade(hex(0x40c8c0), 0.08));
    let gold = wall.tone(hex(0xf0a030), 0.45);
    let dark = wall.tone(hex(0x9c5020), 0.4);
    for (x, half, high) in [
        (280.0, 330.0, 340.0),
        (1_000.0, 330.0, 340.0),
        (640.0, 430.0, 440.0),
    ] {
        let foot = 740.0;
        let paint = wall.tone(hex(0x5c2ca0), 0.42);
        wall.shape(
            &[(x, foot - high), (x + half, foot), (x - half, foot)],
            paint,
        );
        wall.shape(
            &[(x, foot - high), (x + half, foot), (x + half * 0.24, foot)],
            mix(paint, INK, 0.3),
        );
        for k in 1..6 {
            let t = k as f32 / 6.0;
            wall.ink.rect(
                x - half * t,
                foot - high * (1.0 - t),
                half * t * 1.24,
                2.0,
                mix(paint, INK, 0.25),
            );
        }
    }
    // The sun is an eye as well.
    wall.ink.circle(sun, 104.0, dark);
    wall.ink.circle(sun, 96.0, gold);
    wall.put_in((640.0, 270.0), 1.0, 0.4, show::sun_eye);
    // Pictures instead of words.
    for (row, y) in [70.0, 92.0].into_iter().enumerate() {
        wall.ink.rect(
            -10.0,
            y - 11.0,
            1_300.0,
            22.0,
            wall.tone(
                if row == 0 {
                    hex(0x6c30b0)
                } else {
                    hex(0x1c5cb0)
                },
                0.45,
            ),
        );
        for k in 0..32 {
            let at = vec2(20.0 + 40.0 * k as f32, y);
            let paint = wall.tone(if row == 0 { hex(0x2cc8c0) } else { GOLD }, 0.35);
            match (k + row * 3) % 4 {
                0 => wall.ink.circle(at, 6.0, paint),
                1 => wall.ink.convex(
                    &[
                        at + vec2(-7.0, 6.0),
                        at + vec2(7.0, 6.0),
                        at + vec2(0.0, -7.0),
                    ],
                    paint,
                ),
                2 => {
                    let wave: Vec<Vec2> = (0..6)
                        .map(|i| {
                            at + vec2(-12.0 + 5.0 * i as f32, if i % 2 == 0 { 4.0 } else { -4.0 })
                        })
                        .collect();
                    wall.ink.stroke(&wave, 3.0, paint, false);
                }
                _ => star(wall.ink, at, 8.0, 5, -PI / 2.0, paint),
            }
        }
    }
    for x in [104.0, 1_176.0] {
        pillar(wall, x, 24.0, hex(0x7434b4));
        for k in 0..9 {
            let paint = wall.tone([hex(0x1c60c0), hex(0xc83c3c), hex(0x1c9c80)][k % 3], 0.45);
            wall.ink
                .rect(x - 24.0, 130.0 + 58.0 * k as f32, 48.0, 13.0, paint);
        }
    }
    wall.put((390.0, 358.0), 1.0, show::jackal);
    wall.put((890.0, 358.0), -1.0, show::jackal);
    wall.put((320.0, 516.0), 0.94, show::coffin);
    wall.put((960.0, 516.0), 0.94, show::coffin);
    wall.put((420.0, 676.0), 1.0, show::mummy);
    wall.put((860.0, 676.0), -1.0, show::mummy);
    wall.put((190.0, 676.0), 1.0, show::temple_cat);
    wall.put((1_110.0, 676.0), -1.0, show::temple_cat);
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

fn clocks(wall: &mut Wall) {
    let dial = vec2(640.0, 300.0);
    rings(wall, dial, &[560.0, 440.0, 340.0], hex(0x30b890));
    let brass = hex(0xe8a038);
    for (x, y, r, count) in [
        (140.0, 560.0, 96.0, 16),
        (282.0, 640.0, 62.0, 11),
        (1_150.0, 560.0, 104.0, 17),
        (1_010.0, 654.0, 56.0, 10),
        (60.0, 120.0, 88.0, 14),
        (1_226.0, 120.0, 88.0, 14),
        (330.0, 150.0, 50.0, 10),
        (950.0, 150.0, 50.0, 10),
    ] {
        gear(wall, vec2(x, y), r, count, brass);
    }
    let far = |colour: Color| mix(colour, hex(0x0a3a34), 0.42);
    wall.ink.circle(dial, 232.0, mix(hex(0x0a3a34), INK, 0.6));
    wall.ink.circle(dial, 224.0, far(hex(0xb86c20)));
    wall.ink.crescent(
        &super::figure::ring(dial, 224.0, 60),
        vec2(-0.6, -0.8),
        0.1,
        8.0,
        far(CREAM),
    );
    wall.ink.circle(dial, 200.0, far(hex(0xd8c8a0)));
    for k in 0..12 {
        let way = Vec2::from_angle(k as f32 / 12.0 * TAU);
        let long = if k % 3 == 0 { 34.0 } else { 20.0 };
        wall.ink.line(
            dial + way * 186.0,
            dial + way * (186.0 - long),
            if k % 3 == 0 { 11.0 } else { 6.0 },
            far(hex(0x402040)),
        );
    }
    wall.put_in((640.0, 300.0), 1.0, 0.42, show::dial_face);
    wall.put((180.0, 358.0), 1.0, show::tall_clock);
    wall.put((1_100.0, 358.0), -1.0, show::tall_clock);
    wall.put((340.0, 300.0), 1.0, show::cuckoo);
    wall.put((940.0, 300.0), -1.0, show::cuckoo);
    wall.put((300.0, 516.0), 1.0, show::alarm);
    wall.put((1_000.0, 516.0), -1.0, show::alarm);
    wall.put((420.0, 678.0), 1.0, show::tall_clock);
    wall.put((820.0, 678.0), 1.0, show::tall_clock);
}

fn gems(wall: &mut Wall) {
    // The great round door of the vault.
    let door = vec2(640.0, 330.0);
    rings(wall, door, &[560.0, 450.0, 350.0], hex(0x9c40f0));
    let steel = wall.tone(hex(0x7c78d0), 0.55);
    wall.ink.circle(door, 250.0, mix(wall.colour, INK, 0.7));
    wall.ink.circle(door, 240.0, steel);
    wall.ink.crescent(
        &super::figure::ring(door, 240.0, 60),
        vec2(-0.6, -0.8),
        0.1,
        10.0,
        mix(steel, CREAM, 0.35),
    );
    wall.ink.circle(door, 204.0, mix(steel, INK, 0.45));
    wall.ink.circle(door, 190.0, mix(steel, INK, 0.15));
    for k in 0..16 {
        let way = Vec2::from_angle(k as f32 / 16.0 * TAU);
        wall.ink
            .circle(door + way * 222.0, 8.0, mix(steel, CREAM, 0.3));
    }
    for k in 0..6 {
        let way = Vec2::from_angle(k as f32 / 6.0 * TAU + 0.3);
        wall.ink
            .line(door, door + way * 120.0, 16.0, mix(steel, INK, 0.5));
        wall.ink
            .circle(door + way * 124.0, 17.0, mix(steel, CREAM, 0.2));
    }
    // Crystals grow from every side.
    let paints = [
        hex(0x28d0c8),
        hex(0xe83c94),
        hex(0x5c6cff),
        hex(0xf0a030),
        hex(0x38c868),
    ];
    for k in 0..22_i64 {
        let left = k % 2 == 0;
        let y = 90.0 + 62.0 * (k / 2) as f32 + 20.0 * hash(5, k);
        let long = 70.0 + 100.0 * hash(6, k);
        let x = if left { -10.0 } else { 1_290.0 };
        let turn = (hash(7, k) - 0.5) * 0.9 + if left { 0.0 } else { PI };
        let (way, wide) = (Vec2::from_angle(turn), 14.0 + 12.0 * hash(8, k));
        let (at, side) = (vec2(x, y), way.perp() * wide);
        let paint = wall.tone(paints[(k % 5) as usize], 0.55);
        let shoulder = at + way * long * 0.78;
        wall.ink.convex(
            &[
                at + side,
                shoulder + side,
                at + way * long,
                shoulder - side,
                at - side,
            ],
            paint,
        );
        wall.ink.convex(
            &[
                at + side * 0.1,
                shoulder + side * 0.2,
                at + way * long,
                shoulder - side,
                at - side,
            ],
            mix(paint, INK, 0.35),
        );
        wall.ink
            .line(shoulder + side * 0.2, at, 2.0, mix(paint, CREAM, 0.4));
    }
    wall.put((310.0, 292.0), 1.1, show::diamond);
    wall.put((884.0, 292.0), 1.0, show::ruby);
    wall.put((640.0, 330.0), 1.25, show::emerald);
    wall.put((214.0, 440.0), 0.95, show::sapphire);
    wall.put((1_064.0, 440.0), 0.95, show::amber);
    wall.put((470.0, 676.0), 1.0, show::crown);
    wall.put((840.0, 676.0), 1.0, show::crown);
    wall.put((120.0, 620.0), 1.0, show::ruby);
    wall.put((1_150.0, 616.0), 1.1, show::diamond);
    wall.put((640.0, 122.0), 0.75, show::sapphire);
}

fn ocean(wall: &mut Wall) {
    for (k, half) in [420.0, 300.0, 180.0].into_iter().enumerate() {
        let paint = wall.tone(hex(0x20a8d8), 0.84 - 0.08 * k as f32);
        wall.shape(
            &[
                (640.0 - half * 0.4, -20.0),
                (640.0 + half * 0.4, -20.0),
                (640.0 + half * 1.6, 740.0),
                (640.0 - half * 1.6, 740.0),
            ],
            paint,
        );
    }
    // Weed and coral from the floor of the sea.
    for k in 0..15_i64 {
        let x = 40.0 + 88.0 * k as f32 + 30.0 * hash(3, k);
        let high = 90.0 + 150.0 * hash(4, k);
        let paint = wall.tone(
            [hex(0x18a070), hex(0xd84c78), hex(0x0c7c80), hex(0xe88040)][(k % 4) as usize],
            0.62,
        );
        let lean = 40.0 * (hash(5, k) - 0.5);
        let stem: Vec<Vec2> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                vec2(
                    x + lean * t + 13.0 * (t * 7.0 + k as f32).sin(),
                    700.0 - high * t,
                )
            })
            .collect();
        wall.ink.ribbon(&stem, |i| (17.0 - 1.7 * i as f32, paint));
    }
    for k in 0..36_i64 {
        let at = vec2(1_280.0 * hash(11, k), 70.0 + 600.0 * hash(12, k));
        let r = 3.0 + 8.0 * hash(13, k);
        wall.ink.ring(at, r, 1.8, wall.tone(hex(0x80e8f8), 0.66));
    }
    wall.put((620.0, 296.0), 2.3, show::whale);
    wall.put((190.0, 292.0), 1.2, show::octopus);
    wall.put((1_096.0, 300.0), 1.1, show::jellyfish);
    wall.put((240.0, 446.0), 1.05, show::puffer);
    wall.put((1_076.0, 436.0), -0.9, show::angler);
    wall.put((640.0, 456.0), 1.0, show::turtle);
    wall.put((290.0, 612.0), 1.1, show::angler);
    wall.put((790.0, 616.0), 1.1, show::octopus);
    wall.put((1_130.0, 616.0), -1.05, show::puffer);
    wall.put((420.0, 126.0), 0.9, show::jellyfish);
}

fn space(wall: &mut Wall) {
    stars(
        wall.ink,
        vec2(0.0, 60.0),
        vec2(1_280.0, 620.0),
        130,
        21,
        wall.tone(CREAM, 0.35),
    );
    let far = |colour: Color, much: f32| mix(colour, hex(0x0c0c3a), much);
    // A great planet, with its rings.
    let at = vec2(640.0, 380.0);
    rings(wall, at, &[430.0, 350.0], hex(0x7048e0));
    let tilt = |t: f32, wide: f32, high: f32| {
        at + Vec2::from_angle(-0.28).rotate(vec2(t.cos() * wide, t.sin() * high))
    };
    let half = |from: f32, wide: f32| -> Vec<Vec2> {
        (0..=30)
            .map(|k| tilt(from + PI * k as f32 / 30.0, wide, wide * 0.26))
            .collect()
    };
    for (wide, paint) in [(388.0, hex(0xff9c4c)), (346.0, hex(0xe84c8c))] {
        wall.ink
            .stroke(&half(PI, wide), 24.0, far(paint, 0.58), false);
    }
    let globe = super::figure::ring(at, 230.0, 60);
    wall.ink.convex(&globe, far(hex(0xc8407c), 0.52));
    for (y, high, paint) in [
        (-120.0, 26.0, hex(0xf08c50)),
        (-40.0, 34.0, hex(0xa0308c)),
        (60.0, 30.0, hex(0xf08c50)),
        (130.0, 20.0, hex(0xa0308c)),
    ] {
        let edge = |y: f32| (228.0_f32 * 228.0 - y * y).max(0.0).sqrt();
        let (a, b) = (y - high / 2.0, y + high / 2.0);
        wall.ink.convex(
            &[
                at + vec2(-edge(a), a),
                at + vec2(edge(a), a),
                at + vec2(edge(b), b),
                at + vec2(-edge(b), b),
            ],
            far(paint, 0.52),
        );
    }
    wall.ink
        .crescent(&globe, vec2(0.6, 0.8), 0.32, 130.0, far(hex(0x5c1c6c), 0.4));
    wall.ink.crescent(
        &globe,
        vec2(-0.6, -0.8),
        0.08,
        12.0,
        far(hex(0xffc8a0), 0.5),
    );
    for (wide, paint) in [(388.0, hex(0xff9c4c)), (346.0, hex(0xe84c8c))] {
        wall.ink
            .stroke(&half(0.0, wide), 24.0, far(paint, 0.52), false);
    }
    wall.put_in((640.0, 330.0), 1.4, 0.5, show::planet_face);
    wall.put((110.0, 290.0), 1.3, show::moon_face);
    wall.put((1_100.0, 292.0), 1.0, show::saucer);
    wall.put((330.0, 516.0), 0.95, show::rocket);
    wall.put((906.0, 516.0), 0.95, show::astronaut);
    wall.put((430.0, 676.0), 1.0, show::astronaut);
    wall.put((880.0, 676.0), 1.0, show::rocket);
    wall.put((1_190.0, 440.0), 1.0, show::satellite);
    wall.put((90.0, 446.0), -0.95, show::satellite);
    wall.put((1_190.0, 124.0), 0.7, show::moon_face);
    wall.put((130.0, 126.0), 0.72, show::saucer);
}

fn dinosaurs(wall: &mut Wall) {
    let sun = vec2(640.0, 330.0);
    rings(wall, sun, &[620.0, 500.0, 390.0, 290.0], hex(0xff5c3c));
    wall.ink.circle(sun, 190.0, wall.tone(hex(0xffb040), 0.5));
    // A volcano, and what comes out of it.
    let hill = wall.tone(hex(0x7c2460), 0.45);
    wall.shape(
        &[
            (550.0, 330.0),
            (730.0, 330.0),
            (1_010.0, 740.0),
            (270.0, 740.0),
        ],
        hill,
    );
    wall.shape(
        &[
            (670.0, 330.0),
            (730.0, 330.0),
            (1_010.0, 740.0),
            (770.0, 740.0),
        ],
        mix(hill, INK, 0.35),
    );
    wall.ink.ellipse(
        vec2(640.0, 330.0),
        vec2(90.0, 16.0),
        wall.tone(hex(0xffb838), 0.4),
    );
    for (x, long) in [(590.0, 150.0), (640.0, 260.0), (690.0, 120.0)] {
        let run = [
            vec2(x, 330.0),
            vec2(x - 8.0, 330.0 + long * 0.5),
            vec2(x + 6.0, 330.0 + long),
        ];
        let lava = wall.tone(hex(0xff6a28), 0.4);
        wall.ink.ribbon(&run, |k| (20.0 - 7.0 * k as f32, lava));
    }
    for (x, y, r) in [
        (640.0, 280.0, 44.0),
        (596.0, 236.0, 38.0),
        (668.0, 214.0, 50.0),
        (610.0, 170.0, 44.0),
        (690.0, 140.0, 58.0),
    ] {
        wall.ink
            .circle(vec2(x, y), r, wall.tone(hex(0x8c3468), 0.45));
        wall.ink.circle(
            vec2(x - r * 0.2, y - r * 0.2),
            r * 0.7,
            wall.tone(hex(0xc04c70), 0.5),
        );
    }
    // Leaves as large as boats.
    let leaf = |wall: &mut Wall, at: Vec2, turn: f32, long: f32, paint: Color| {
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
        wall.ink.line(
            at,
            place(0.98, 0.0),
            3.0,
            wall.tone(mix(paint, CREAM, 0.4), 0.4),
        );
        for k in 1..5 {
            let t = 0.17 * k as f32 + 0.05;
            wall.ink
                .line(place(t, 0.0), place(t + 0.13, 0.72), 1.8, dark);
        }
    };
    for (x, y, from, to, count, long) in [
        (-20.0, 720.0, -1.5, -0.1, 5, 270.0),
        (1_300.0, 720.0, -PI + 0.1, -PI + 1.5, 5, 270.0),
        (-20.0, 60.0, -0.1, 1.4, 5, 220.0),
        (1_300.0, 60.0, PI - 1.4, PI + 0.1, 5, 220.0),
        (430.0, 740.0, -2.3, -0.8, 5, 150.0),
        (860.0, 740.0, -2.3, -0.8, 5, 150.0),
    ] {
        for k in 0..count {
            let turn = from + (to - from) * k as f32 / (count - 1) as f32;
            let paint = [LEAF, hex(0x1c8c5c), hex(0x64a82c)][k % 3];
            leaf(
                wall,
                vec2(x, y),
                turn,
                long * (0.85 + 0.3 * hash(9, k as i64)),
                paint,
            );
        }
    }
    wall.put((262.0, 366.0), 1.15, show::long_neck);
    wall.put((1_018.0, 366.0), -1.15, show::long_neck);
    wall.put((390.0, 462.0), 1.1, show::tyrant);
    wall.put((890.0, 462.0), -1.1, show::tyrant);
    wall.put((450.0, 126.0), 1.0, show::flier);
    wall.put((830.0, 130.0), -1.0, show::flier);
    wall.put((400.0, 676.0), 1.0, show::hatchling);
    wall.put((900.0, 676.0), -1.0, show::hatchling);
    wall.put((1_020.0, 612.0), -1.0, show::three_horns);
    wall.put((260.0, 612.0), 1.0, show::three_horns);
}
