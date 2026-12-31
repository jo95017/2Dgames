//! The walls of the eight halls. Each has one great thing in it, and a colour of its own.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{BRASS, CREAM, DARK, MOON, WARM, clip, smooth};
use super::scenery::{
    Floors, Night, SPARE, arch, board, brush, build, column, corners, moonbeam, night, sconce,
    sweep, wall, window,
};
use crate::museum_night::{HEIGHT, Layout, WIDTH};
use crate::shared::ink::{Ink, Print, fade, hex, mix};

struct Hall {
    floors: Floors,
    /// Laid over the walls, so that they stay behind whoever is in front of them.
    veil: (Color, f32),
    draw: fn(&mut Ink),
}

const HALLS: [Hall; 8] = [
    Hall {
        floors: Floors {
            body: hex(0x8c2c78),
            tiles: [hex(0x3c4ca8), hex(0x2c2c78)],
        },
        veil: (hex(0x141858), 0.22),
        draw: entrance,
    },
    Hall {
        floors: Floors {
            body: hex(0x8c5430),
            tiles: [hex(0x2c7c64), hex(0x18504c)],
        },
        veil: (hex(0x04303c), 0.24),
        draw: fossils,
    },
    Hall {
        floors: Floors {
            body: hex(0x147c8c),
            tiles: [hex(0x9c5c3c), hex(0x6c3438)],
        },
        veil: (hex(0x381440), 0.26),
        draw: egypt,
    },
    Hall {
        floors: Floors {
            body: hex(0x7c3c2c),
            tiles: [hex(0x286c80), hex(0x18445c)],
        },
        veil: (hex(0x04243c), 0.26),
        draw: clocks,
    },
    Hall {
        floors: Floors {
            body: hex(0x6c2ca0),
            tiles: [hex(0x54608c), hex(0x343c64)],
        },
        veil: (hex(0x14183c), 0.26),
        draw: vault,
    },
    Hall {
        floors: Floors {
            body: hex(0xb05838),
            tiles: [hex(0x188ca0), hex(0x0c5c80)],
        },
        veil: (hex(0x042c58), 0.24),
        draw: ocean,
    },
    Hall {
        floors: Floors {
            body: hex(0x14889c),
            tiles: [hex(0x44307c), hex(0x281c58)],
        },
        veil: (hex(0x100840), 0.2),
        draw: space,
    },
    Hall {
        floors: Floors {
            body: hex(0x2c7040),
            tiles: [hex(0x743c7c), hex(0x48245c)],
        },
        veil: (hex(0x20103c), 0.24),
        draw: dinosaurs,
    },
];

/// A hall, from its walls to its floors. `hall` counts from 1.
pub fn print(render_scale: f32, hall: usize, layout: &Layout) -> Print {
    let it = &HALLS[hall - 1];
    Print::new(render_scale, |ink| {
        (it.draw)(ink);
        ink.rect(
            -SPARE,
            -SPARE,
            WIDTH + SPARE * 2.0,
            HEIGHT + SPARE * 2.0,
            fade(it.veil.0, it.veil.1),
        );
        build(ink, layout, &it.floors);
    })
}

/// Floors that stick out into a shaft are drawn again, in front of its lift.
pub fn over_lifts(ink: &mut Ink, hall: usize, layout: &Layout) {
    for floor in &layout.floors {
        let mut shafts = layout.shafts.iter();
        if floor.y < 670.0 && shafts.any(|it| floor.left < it.x + 38.0 && floor.right > it.x - 38.0)
        {
            board(ink, floor, &HALLS[hall - 1].floors);
        }
    }
}

const BLUE: [Color; 4] = [hex(0x141858), hex(0x1c2c80), hex(0x2844a8), hex(0x3c64cc)];

fn entrance(ink: &mut Ink) {
    let stone = hex(0x5064b4);
    wall(ink, hex(0x24348c));
    let sky = Night {
        moon: vec2(640.0, 270.0),
        radius: 96.0,
        rings: BLUE,
        face: hex(0xc8d8ff),
        day: false,
    };
    window(ink, 640.0, 160.0, 84.0, 640.0, &sky, stone);
    for x in [300.0, 980.0] {
        window(ink, x, 92.0, 110.0, 640.0, &sky, stone);
    }
    // Banners, with an ammonite on each.
    for x in [150.0, 1130.0] {
        banner(ink, x, hex(0x0c7c84));
    }
    for x in [40.0, 442.0, 838.0, 1240.0] {
        column(ink, x, 25.0, 75.0, stone, mix(BRASS, stone, 0.25));
    }
    for x in [300.0, 640.0, 980.0] {
        moonbeam(
            ink,
            x,
            if x == 640.0 { 150.0 } else { 86.0 },
            75.0,
            170.0,
            0.075,
        );
    }
    // The chandelier.
    let (x, y) = (640.0, 150.0);
    for (reach, strength) in [(120.0, 0.1), (74.0, 0.12)] {
        ink.circle(vec2(x, y), reach, fade(WARM, strength));
    }
    ink.rect(x - 2.0, 56.0, 4.0, 70.0, BRASS);
    for (wide, down) in [(76.0, 0.0), (44.0, -26.0)] {
        ink.convex(
            &[
                vec2(x - wide, y + down),
                vec2(x + wide, y + down),
                vec2(x + wide * 0.8, y + down + 11.0),
                vec2(x - wide * 0.8, y + down + 11.0),
            ],
            BRASS,
        );
        for k in -2..=2 {
            let at = vec2(x + wide * 0.46 * k as f32, y + down - 8.0);
            ink.ellipse(at, vec2(4.0, 8.0), hex(0xffe49c));
        }
    }
    for x in [442.0, 838.0] {
        sconce(ink, x, 300.0);
        sconce(ink, x, 455.0);
    }
}

fn banner(ink: &mut Ink, x: f32, cloth: Color) {
    let (top, low) = (104.0, 420.0);
    ink.rect(x - 46.0, top - 8.0, 92.0, 7.0, BRASS);
    ink.convex(
        &[
            vec2(x - 38.0, top),
            vec2(x + 38.0, top),
            vec2(x + 38.0, low),
            vec2(x, low + 40.0),
            vec2(x - 38.0, low),
        ],
        cloth,
    );
    ink.convex(
        &[
            vec2(x + 14.0, top),
            vec2(x + 38.0, top),
            vec2(x + 38.0, low),
            vec2(x + 14.0, low + 24.0),
        ],
        mix(cloth, DARK, 0.35),
    );
    ink.stroke(
        &[
            vec2(x - 30.0, top),
            vec2(x - 30.0, low - 4.0),
            vec2(x, low + 28.0),
            vec2(x + 30.0, low - 4.0),
            vec2(x + 30.0, top),
        ],
        2.5,
        BRASS,
        false,
    );
    ammonite(
        ink,
        vec2(x, 280.0),
        27.0,
        mix(BRASS, cloth, 0.15),
        mix(cloth, DARK, 0.4),
    );
}

/// A coiled shell with ribs.
fn ammonite(ink: &mut Ink, at: Vec2, size: f32, shell: Color, line: Color) {
    let turns = 2.6;
    let count = (size.sqrt() * 9.0) as usize;
    let place = |t: f32, out: f32| {
        let reach = size * (0.1 + 0.9 * t.powf(1.5)) + out;
        at + Vec2::from_angle(-0.4 + t * turns * TAU) * reach
    };
    ink.circle(at, size * 0.92, mix(shell, line, 0.35));
    let points: Vec<Vec2> = (0..=count)
        .map(|k| place(k as f32 / count as f32, 0.0))
        .collect();
    let wide = |t: f32| size * (0.06 + 0.4 * t.powf(1.3));
    ink.ribbon(&points, |k| (wide(k as f32 / count as f32), line));
    ink.ribbon(&points, |k| (wide(k as f32 / count as f32) * 0.84, shell));
    let lit: Vec<Vec2> = points
        .iter()
        .map(|&p| p - vec2(0.05, 0.07) * size)
        .collect();
    ink.ribbon(&lit, |k| {
        (wide(k as f32 / count as f32) * 0.34, mix(shell, CREAM, 0.3))
    });
    ink.hard = true;
    let ribs = (size.sqrt() * 5.0) as usize;
    for k in 6..ribs {
        let t = k as f32 / ribs as f32;
        let half = wide(t) * 0.4;
        ink.line(place(t, -half), place(t + 0.006, half), size * 0.022, line);
    }
    ink.hard = false;
}

fn fossils(ink: &mut Ink) {
    let rock = hex(0x1c7468);
    wall(ink, rock);
    // Layers of rock, as in a cliff that has been cut through.
    let layers = [
        (120.0, hex(0x2c8c6c)),
        (205.0, hex(0x1c6c70)),
        (300.0, hex(0x40906c)),
        (365.0, hex(0x18585c)),
        (470.0, hex(0x2c7c64)),
        (560.0, hex(0x144c54)),
        (630.0, hex(0x24685c)),
    ];
    for (k, (y, paint)) in layers.into_iter().enumerate() {
        let k = k as f32;
        let tops: Vec<f32> = (0..=34)
            .map(|i| {
                let x = i as f32 * 0.32;
                y + 22.0 * (x + k * 1.7).sin() + 9.0 * (x * 2.3 + k).sin()
            })
            .collect();
        ink.skyline(-SPARE, 39.2, &tops, |_| (HEIGHT + SPARE, paint, paint));
        let edge: Vec<Vec2> = tops
            .iter()
            .enumerate()
            .map(|(i, &y)| vec2(-SPARE + 39.2 * i as f32, y + 2.0))
            .collect();
        ink.stroke(&edge, 4.0, mix(paint, CREAM, 0.2), false);
    }
    let (shell, line) = (hex(0x78a87c), hex(0x144848));
    ammonite(ink, vec2(640.0, 392.0), 150.0, shell, line);
    ammonite(ink, vec2(210.0, 268.0), 64.0, hex(0x6c9c80), line);
    ammonite(ink, vec2(1110.0, 596.0), 62.0, hex(0x5c9478), line);
    fish(ink, vec2(1040.0, 285.0), 1.0, hex(0x90b888), line);
    fish(ink, vec2(300.0, 600.0), -0.9, hex(0x7cac88), line);
    trilobite(ink, vec2(385.0, 440.0), 46.0, hex(0x74a480), line);
    trilobite(ink, vec2(905.0, 130.0), 38.0, hex(0x80ac80), line);
    fern(ink, vec2(900.0, 640.0), 190.0, hex(0x68a07c));
    fern(ink, vec2(120.0, 500.0), 130.0, hex(0x5c9878));
    for x in [250.0, 700.0, 1080.0] {
        moonbeam(ink, x, 66.0, 75.0, 210.0, 0.1);
    }
    for (x, y) in [
        (500.0, 270.0),
        (760.0, 610.0),
        (1210.0, 430.0),
        (60.0, 430.0),
    ] {
        sconce(ink, x, y);
    }
}

fn fish(ink: &mut Ink, at: Vec2, way: f32, bone: Color, line: Color) {
    let place = |x: f32, y: f32| at + vec2(x * way, y * way.abs());
    let body: Vec<Vec2> = [
        (-90.0, 0.0),
        (-40.0, -34.0),
        (30.0, -36.0),
        (88.0, -4.0),
        (30.0, 30.0),
        (-40.0, 26.0),
    ]
    .map(|(x, y)| place(x, y))
    .to_vec();
    ink.convex(&body, fade(line, 0.6));
    ink.line(place(-120.0, 0.0), place(60.0, -2.0), 4.0, bone);
    ink.hard = true;
    for k in 0..13 {
        let x = -84.0 + 11.0 * k as f32;
        let long = 28.0 * (1.0 - (x / 95.0).powi(2)).max(0.1);
        ink.line(place(x, -2.0), place(x - 9.0, -long), 2.6, bone);
        ink.line(place(x, 2.0), place(x - 9.0, long), 2.6, bone);
    }
    ink.hard = false;
    ink.convex(
        &[
            place(58.0, -24.0),
            place(94.0, -4.0),
            place(58.0, 18.0),
            place(48.0, 0.0),
        ],
        bone,
    );
    ink.circle(place(70.0, -8.0), 5.0, line);
    for up in [-1.0, 1.0] {
        ink.convex(
            &[
                place(-112.0, 0.0),
                place(-146.0, 34.0 * up),
                place(-130.0, 4.0 * up),
            ],
            bone,
        );
    }
}

fn trilobite(ink: &mut Ink, at: Vec2, size: f32, shell: Color, line: Color) {
    let body: Vec<Vec2> = (0..28)
        .map(|k| at + Vec2::from_angle(k as f32 / 28.0 * TAU) * vec2(0.66, 1.0) * size)
        .collect();
    ink.convex(&body, shell);
    ink.crescent(
        &body,
        vec2(0.6, 0.8),
        0.3,
        size * 0.4,
        mix(shell, line, 0.45),
    );
    ink.hard = true;
    for k in 0..8 {
        let y = at.y - size * 0.3 + size * 0.15 * k as f32;
        let wide = size * 0.6 * (1.0 - ((y - at.y) / size).powi(2)).sqrt();
        ink.line(
            vec2(at.x - wide, y + 5.0),
            vec2(at.x + wide, y + 5.0),
            size * 0.035,
            line,
        );
    }
    for x in [-0.2, 0.2] {
        ink.line(
            at + vec2(x, -0.4) * size,
            at + vec2(x * 0.7, 0.92) * size,
            size * 0.045,
            line,
        );
    }
    ink.hard = false;
    for x in [-0.34, 0.34] {
        ink.circle(at + vec2(x, -0.58) * size, size * 0.1, line);
    }
}

fn fern(ink: &mut Ink, foot: Vec2, high: f32, leaf: Color) {
    let stem = |t: f32| foot + vec2(40.0 * t * t, -high * t);
    let points: Vec<Vec2> = (0..=8).map(|k| stem(k as f32 / 8.0)).collect();
    ink.stroke(&points, 3.5, leaf, false);
    ink.hard = true;
    for k in 1..16 {
        let t = k as f32 / 16.0;
        let long = high * 0.3 * (1.0 - t).powf(0.7);
        for side in [-1.0, 1.0] {
            let at = stem(t);
            let tip = at + vec2(long * side, -long * 0.45);
            ink.convex(
                &[
                    at,
                    at + (tip - at) * 0.5 + vec2(0.0, -5.0),
                    tip,
                    at + vec2(0.0, 6.0),
                ],
                leaf,
            );
        }
    }
    ink.hard = false;
}

fn egypt(ink: &mut Ink) {
    let sand = hex(0xa0603c);
    wall(ink, hex(0x8c4c3c));
    // The desert at night, between the columns.
    let sky = Night {
        moon: vec2(700.0, 200.0),
        radius: 74.0,
        rings: [hex(0x28205c), hex(0x38307c), hex(0x504898), hex(0x7060b4)],
        face: hex(0xffe4b0),
        day: false,
    };
    let view = corners(238.0, 84.0, 804.0, 470.0);
    night(ink, &view, &sky);
    for (x, half, high, lit) in [
        (460.0, 190.0, 240.0, hex(0xb87848)),
        (860.0, 230.0, 300.0, hex(0xc88850)),
        (640.0, 110.0, 130.0, hex(0xa86c48)),
    ] {
        let tip = vec2(x, 540.0 - high);
        ink.convex(&[vec2(x - half, 545.0), tip, vec2(x + half, 545.0)], lit);
        ink.convex(
            &[tip, vec2(x + half, 545.0), vec2(x + half * 0.18, 545.0)],
            mix(lit, hex(0x4c2460), 0.6),
        );
        ink.hard = true;
        for k in 1..7 {
            let t = k as f32 / 7.0;
            let y = 540.0 - high + high * t;
            ink.line(
                vec2(x - half * t, y),
                vec2(x + half * 0.18 * t, y),
                1.8,
                mix(lit, DARK, 0.25),
            );
        }
        ink.hard = false;
    }
    ink.rect(224.0, 540.0, 832.0, 40.0, mix(sand, DARK, 0.2));
    ink.rect(224.0, 540.0, 832.0, 5.0, sand);
    // Rows of picture writing.
    for (y, x0, x1) in [
        (600.0, 60.0, 1250.0),
        (92.0, 24.0, 220.0),
        (92.0, 1064.0, 1260.0),
    ] {
        writing(ink, x0, x1, y, hex(0x5c2c3c), hex(0xd89c54));
    }
    // Two gods, who weigh hearts and dislike running in the halls.
    for (x, way) in [(140.0, 1.0), (1140.0, -1.0)] {
        anubis(ink, x, way);
    }
    for x in [262.0, 470.0, 810.0, 1018.0] {
        papyrus(ink, x);
    }
    moonbeam(ink, 640.0, 120.0, 75.0, -120.0, 0.07);
    moonbeam(ink, 380.0, 70.0, 75.0, -120.0, 0.07);
    for x in [366.0, 914.0] {
        sconce(ink, x, 620.0);
    }
    for x in [40.0, 1240.0] {
        sconce(ink, x, 290.0);
    }
}

fn writing(ink: &mut Ink, from: f32, to: f32, y: f32, paper: Color, line: Color) {
    ink.rect(from - 8.0, y - 8.0, to - from + 16.0, 52.0, paper);
    ink.rect(from - 8.0, y - 8.0, to - from + 16.0, 3.0, line);
    ink.rect(from - 8.0, y + 41.0, to - from + 16.0, 3.0, line);
    ink.hard = true;
    let mut x = from + 14.0;
    let mut k = 0;
    while x < to - 12.0 {
        let at = vec2(x, y + 18.0);
        match k % 7 {
            0 => {
                // An eye.
                ink.convex(
                    &[
                        at + vec2(-14.0, 0.0),
                        at + vec2(0.0, -8.0),
                        at + vec2(14.0, 0.0),
                        at + vec2(0.0, 7.0),
                    ],
                    line,
                );
                ink.circle(at, 4.0, paper);
                ink.line(at + vec2(0.0, 6.0), at + vec2(-5.0, 15.0), 2.4, line);
            }
            1 => {
                // Water.
                for row in 0..3 {
                    let y = -9.0 + 9.0 * row as f32;
                    let wave: Vec<Vec2> = (0..7)
                        .map(|i| {
                            at + vec2(
                                -12.0 + 4.0 * i as f32,
                                y + if i % 2 == 0 { 2.5 } else { -2.5 },
                            )
                        })
                        .collect();
                    ink.stroke(&wave, 2.0, line, false);
                }
            }
            2 => {
                // An ankh.
                ink.ring(at + vec2(0.0, -7.0), 5.5, 2.8, line);
                ink.rect(at.x - 1.6, at.y - 2.0, 3.2, 17.0, line);
                ink.rect(at.x - 8.0, at.y + 1.0, 16.0, 3.2, line);
            }
            3 => {
                // A bird.
                ink.convex(
                    &[
                        at + vec2(-12.0, 4.0),
                        at + vec2(-2.0, -5.0),
                        at + vec2(8.0, 0.0),
                        at + vec2(4.0, 8.0),
                    ],
                    line,
                );
                ink.circle(at + vec2(7.0, -7.0), 4.5, line);
                ink.convex(
                    &[
                        at + vec2(10.0, -9.0),
                        at + vec2(16.0, -5.0),
                        at + vec2(9.0, -4.0),
                    ],
                    line,
                );
                ink.rect(at.x, at.y + 7.0, 2.0, 8.0, line);
            }
            4 => {
                ink.convex(
                    &[
                        at + vec2(-10.0, 13.0),
                        at + vec2(0.0, -11.0),
                        at + vec2(10.0, 13.0),
                    ],
                    line,
                );
            }
            5 => {
                // A beetle.
                ink.ellipse(at + vec2(0.0, 3.0), vec2(8.0, 10.0), line);
                ink.rect(at.x - 0.8, at.y - 4.0, 1.6, 16.0, paper);
                for side in [-1.0, 1.0] {
                    ink.line(at, at + vec2(12.0 * side, -9.0), 2.0, line);
                    ink.line(at + vec2(0.0, 5.0), at + vec2(12.0 * side, 13.0), 2.0, line);
                }
            }
            _ => {
                for (dx, high) in [(-7.0, 20.0), (0.0, 26.0), (7.0, 15.0)] {
                    ink.rect(at.x + dx - 1.6, at.y + 14.0 - high, 3.2, high, line);
                }
            }
        }
        k += 1;
        x += 38.0;
    }
    ink.hard = false;
}

fn papyrus(ink: &mut Ink, x: f32) {
    let stone = hex(0xb47048);
    column(ink, x, 27.0, 120.0, stone, hex(0x2c8c94));
    // A flower for a head.
    let half = |grow: f32, y: f32| [vec2(x - 27.0 - grow, y), vec2(x + 27.0 + grow, y)];
    let [a, b] = half(24.0, 76.0);
    let [d, c] = half(-3.0, 126.0);
    ink.convex(&[a, b, c, d], hex(0x2c8c94));
    ink.hard = true;
    for k in 0..7 {
        let t = (k as f32 + 0.5) / 7.0;
        let (top, foot) = (a.lerp(b, t), d.lerp(c, t));
        ink.convex(
            &[top + vec2(-5.5, 2.0), top + vec2(5.5, 2.0), foot],
            if k % 2 == 0 {
                hex(0xe0a040)
            } else {
                hex(0xb84c48)
            },
        );
    }
    for y in [190.0, 206.0, 330.0, 346.0, 560.0] {
        ink.rect(x - 27.0, y, 54.0, 8.0, hex(0x2c8c94));
        ink.rect(x - 27.0, y + 8.0, 54.0, 3.0, hex(0xe0a040));
    }
    ink.hard = false;
}

fn anubis(ink: &mut Ink, x: f32, way: f32) {
    let (black, gilt) = (hex(0x3c2c6c), hex(0xd09848));
    let mut brush = brush(ink, x, 600.0, 3.05);
    brush.place.scale.x *= way;
    // Seated, with his hands on his knees.
    brush.block(
        &[
            (-26.0, 0.0),
            (-26.0, 58.0),
            (-20.0, 58.0),
            (-18.0, 36.0),
            (20.0, 36.0),
            (20.0, 0.0),
        ],
        mix(gilt, DARK, 0.35),
    );
    brush.block(
        &[
            (16.0, 0.0),
            (13.0, 42.0),
            (24.0, 42.0),
            (25.0, 6.0),
            (36.0, 4.0),
            (36.0, 0.0),
        ],
        black,
    );
    brush.block(
        &[(-16.0, 32.0), (-16.0, 46.0), (24.0, 44.0), (25.0, 32.0)],
        gilt,
    );
    brush.block(
        &[
            (-15.0, 44.0),
            (-19.0, 80.0),
            (-8.0, 88.0),
            (6.0, 86.0),
            (12.0, 78.0),
            (6.0, 44.0),
        ],
        black,
    );
    brush.block(
        &[
            (-17.0, 76.0),
            (-9.0, 90.0),
            (6.0, 89.0),
            (11.0, 78.0),
            (-2.0, 72.0),
        ],
        gilt,
    );
    brush.limb((4.0, 78.0), (8.0, 54.0), 5.5, 4.5, black);
    brush.limb((8.0, 54.0), (22.0, 47.0), 4.5, 4.0, black);
    // The head of a jackal.
    brush.block(
        &[(-13.0, 118.0), (-15.0, 82.0), (-4.0, 86.0), (2.0, 108.0)],
        hex(0x2c7c94),
    );
    brush.block(&[(-10.0, 114.0), (-8.0, 143.0), (-3.0, 122.0)], black);
    brush.block(&[(-3.0, 116.0), (2.0, 142.0), (4.0, 118.0)], black);
    brush.block(
        &[
            (-10.0, 106.0),
            (-9.0, 118.0),
            (4.0, 120.0),
            (12.0, 112.0),
            (30.0, 106.0),
            (30.0, 101.0),
            (10.0, 100.0),
            (-4.0, 98.0),
        ],
        black,
    );
    brush.mark(&[(2.0, 114.0), (8.0, 112.0), (3.0, 110.5)], hex(0xffd870));
}

fn gear(ink: &mut Ink, at: Vec2, radius: f32, count: usize, metal: Color, back: Color) {
    ink.hard = true;
    for k in 0..count {
        let turn = Vec2::from_angle((k as f32 + 0.3) / count as f32 * TAU);
        let side = turn.perp() * radius * PI * 0.46 / count as f32;
        let foot = at + turn * radius * 0.94;
        let tip = at + turn * radius * 1.12;
        ink.convex(
            &[
                foot - side * 1.3,
                foot + side * 1.3,
                tip + side * 0.8,
                tip - side * 0.8,
            ],
            metal,
        );
    }
    ink.hard = false;
    let rim: Vec<Vec2> = sweep((at.x, at.y), radius, 0.0, TAU, 40)[..40].to_vec();
    ink.convex(&rim, metal);
    ink.crescent(
        &rim,
        vec2(-0.6, -0.8),
        0.2,
        radius * 0.1,
        mix(metal, CREAM, 0.35),
    );
    ink.crescent(
        &rim,
        vec2(0.6, 0.8),
        0.2,
        radius * 0.12,
        mix(metal, DARK, 0.4),
    );
    ink.circle(at, radius * 0.72, back);
    for k in 0..5 {
        let turn = Vec2::from_angle(0.3 + k as f32 / 5.0 * TAU);
        ink.line(at, at + turn * radius * 0.76, radius * 0.13, metal);
    }
    ink.circle(at, radius * 0.24, metal);
    ink.circle(at, radius * 0.1, back);
}

fn clocks(ink: &mut Ink) {
    let back = hex(0x1c4c64);
    wall(ink, back);
    let bronze = hex(0xa86c40);
    for (x, y, radius, count, tint) in [
        (120.0, 560.0, 118.0, 20, 0.35),
        (300.0, 640.0, 72.0, 13, 0.2),
        (1160.0, 250.0, 128.0, 22, 0.35),
        (1010.0, 118.0, 62.0, 12, 0.2),
        (180.0, 180.0, 86.0, 15, 0.45),
        (1130.0, 590.0, 96.0, 17, 0.3),
        (970.0, 640.0, 60.0, 11, 0.45),
        (330.0, 120.0, 52.0, 10, 0.25),
    ] {
        gear(
            ink,
            vec2(x, y),
            radius,
            count,
            mix(bronze, back, tint),
            mix(back, DARK, 0.2),
        );
    }
    // The great clock of the tower, seen from behind, with the moon in it.
    let at = vec2(640.0, 372.0);
    let round = |radius: f32| sweep((at.x, at.y), radius, 0.0, TAU, 56)[..56].to_vec();
    ink.convex(&round(300.0), mix(bronze, DARK, 0.45));
    ink.convex(&round(292.0), bronze);
    ink.convex(&round(272.0), mix(bronze, DARK, 0.5));
    let sky = Night {
        moon: vec2(760.0, 250.0),
        radius: 78.0,
        rings: [hex(0x1c3c80), hex(0x28549c), hex(0x3c74b8), hex(0x5c98d0)],
        face: hex(0xe0f0ff),
        day: false,
    };
    night(ink, &round(264.0), &sky);
    let line = hex(0x142850);
    ink.ring(at, 200.0, 4.0, line);
    ink.hard = true;
    for k in 0..60 {
        let turn = Vec2::from_angle(k as f32 / 60.0 * TAU);
        let (from, wide) = if k % 5 == 0 {
            (206.0, 13.0)
        } else {
            (246.0, 3.0)
        };
        ink.line(at + turn * from, at + turn * 262.0, wide, line);
    }
    ink.hard = false;
    // Ten to three.
    for (turn, long, wide) in [(-0.16, 134.0, 17.0), (-2.62, 212.0, 11.0)] {
        let way = Vec2::from_angle(turn);
        let side = way.perp();
        ink.convex(
            &[
                at - way * 44.0 + side * wide * 0.5,
                at + way * long * 0.7 + side * wide,
                at + way * long,
                at + way * long * 0.7 - side * wide,
                at - way * 44.0 - side * wide * 0.5,
            ],
            line,
        );
    }
    ink.circle(at, 20.0, bronze);
    moonbeam(ink, 470.0, 100.0, 75.0, -190.0, 0.06);
    moonbeam(ink, 810.0, 120.0, 75.0, 200.0, 0.07);
    for (x, y) in [
        (60.0, 330.0),
        (1225.0, 440.0),
        (420.0, 640.0),
        (860.0, 640.0),
    ] {
        sconce(ink, x, y);
    }
}

/// A cut stone, seen from the side.
fn gem(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let place = |x: f32, y: f32| at + vec2(x, y) * size;
    let top = [
        place(-0.5, -0.52),
        place(-0.18, -0.52),
        place(0.18, -0.52),
        place(0.5, -0.52),
    ];
    let belt = [
        place(-0.9, -0.14),
        place(-0.34, -0.1),
        place(0.34, -0.1),
        place(0.9, -0.14),
    ];
    let tip = place(0.0, 0.92);
    let (light, dark) = (mix(colour, CREAM, 0.42), mix(colour, DARK, 0.42));
    let faces: [(&[Vec2], Color); 8] = [
        (&[top[0], belt[0], belt[1]], mix(colour, CREAM, 0.6)),
        (&[top[0], belt[1], top[1]], colour),
        (&[top[1], belt[1], belt[2], top[2]], light),
        (&[top[2], belt[2], top[3]], mix(colour, DARK, 0.15)),
        (&[top[3], belt[2], belt[3]], dark),
        (&[belt[0], tip, belt[1]], light),
        (&[belt[1], tip, belt[2]], colour),
        (&[belt[2], tip, belt[3]], mix(colour, DARK, 0.6)),
    ];
    for (points, paint) in faces {
        ink.convex(points, paint);
    }
}

fn vault(ink: &mut Ink) {
    let steel = hex(0x4c5884);
    wall(ink, hex(0x3c466c));
    // Riveted plates.
    ink.hard = true;
    for row in 0..5 {
        for k in 0..8 {
            let (x, y) = (-10.0 + 164.0 * k as f32, 84.0 + 122.0 * row as f32);
            ink.rect(
                x,
                y,
                158.0,
                116.0,
                if (k + row) % 2 == 0 {
                    hex(0x424e78)
                } else {
                    hex(0x465280)
                },
            );
            ink.rect(x, y, 158.0, 3.0, hex(0x6474a4));
            ink.rect(x, y + 113.0, 158.0, 3.0, hex(0x283054));
            for (dx, dy) in [(9.0, 9.0), (149.0, 9.0), (9.0, 107.0), (149.0, 107.0)] {
                ink.rect(x + dx - 3.0, y + dy - 3.0, 6.0, 6.0, hex(0x7484b0));
            }
        }
    }
    ink.hard = false;
    // The door, thick enough for a whale.
    let at = vec2(640.0, 390.0);
    let round = |radius: f32| sweep((at.x, at.y), radius, 0.0, TAU, 56)[..56].to_vec();
    ink.convex(&round(262.0), hex(0x242c50));
    ink.convex(&round(248.0), hex(0x6c7cac));
    let face = round(226.0);
    ink.convex(&face, steel);
    ink.crescent(&face, vec2(0.6, 0.8), 0.3, 70.0, hex(0x384268));
    ink.crescent(&face, vec2(-0.6, -0.8), 0.16, 30.0, hex(0x7c8cbc));
    for k in 0..12 {
        let turn = Vec2::from_angle((k as f32 + 0.5) / 12.0 * TAU);
        let side = turn.perp() * 15.0;
        let (a, b) = (at + turn * 196.0, at + turn * 262.0);
        ink.convex(
            &[a - side, a + side, b + side, b - side],
            mix(BRASS, steel, 0.25),
        );
        ink.convex(&[a, a + side, b + side, b], mix(BRASS, DARK, 0.4));
    }
    ink.ring(at, 176.0, 7.0, hex(0x2c3458));
    // Its wheel.
    for k in 0..5 {
        let turn = Vec2::from_angle(-PI / 2.0 + k as f32 / 5.0 * TAU);
        ink.line(at, at + turn * 128.0, 15.0, BRASS);
        ink.circle(at + turn * 132.0, 15.0, mix(BRASS, CREAM, 0.25));
    }
    ink.ring(at, 92.0, 14.0, BRASS);
    ink.circle(at, 30.0, mix(BRASS, CREAM, 0.2));
    ink.circle(at, 17.0, hex(0x3c2c58));
    // The jewels, each in a lit alcove.
    for (x, y, size, colour) in [
        (150.0, 296.0, 58.0, hex(0xd82c68)),
        (1130.0, 296.0, 58.0, hex(0x18b878)),
        (150.0, 602.0, 50.0, hex(0x3c84f0)),
        (1130.0, 602.0, 50.0, hex(0xf0a028)),
        (640.0, 122.0, 40.0, hex(0xb060f0)),
    ] {
        let (half, high) = (size * 1.3, size * 1.45);
        ink.convex(
            &arch(x, half + 7.0, y - high - 7.0, y + high * 0.85),
            mix(BRASS, steel, 0.3),
        );
        ink.convex(&arch(x, half, y - high, y + high * 0.85), hex(0x1c1c44));
        ink.convex(
            &[
                vec2(x - size * 0.3, y - high),
                vec2(x + size * 0.3, y - high),
                vec2(x + half * 0.9, y + high * 0.85),
                vec2(x - half * 0.9, y + high * 0.85),
            ],
            fade(WARM, 0.2),
        );
        gem(ink, vec2(x, y - 2.0), size, colour);
    }
    // A way in for the moon, with bars.
    for x in [380.0, 900.0] {
        ink.rect(x - 60.0, 86.0, 120.0, 62.0, hex(0x242c50));
        ink.rect(x - 54.0, 92.0, 108.0, 50.0, hex(0x3c64cc));
        for k in 0..6 {
            ink.rect(x - 46.0 + 18.0 * k as f32, 92.0, 5.0, 50.0, hex(0x242c50));
        }
        moonbeam(
            ink,
            x,
            50.0,
            142.0,
            if x < 640.0 { 110.0 } else { -110.0 },
            0.09,
        );
    }
    for (x, y) in [
        (330.0, 430.0),
        (950.0, 430.0),
        (420.0, 640.0),
        (860.0, 640.0),
    ] {
        sconce(ink, x, y);
    }
}

fn ocean(ink: &mut Ink) {
    wall(ink, hex(0x0c5484));
    // A tank as big as the hall, with the light coming down through it.
    let sea = [
        hex(0x2090b0),
        hex(0x187ca4),
        hex(0x106894),
        hex(0x0c5484),
        hex(0x0c4474),
    ];
    for (k, paint) in sea.into_iter().enumerate() {
        let y = 76.0 + 120.0 * k as f32;
        let tops: Vec<f32> = (0..=26)
            .map(|i| y + 10.0 * (i as f32 * 0.9 + k as f32 * 2.0).sin())
            .collect();
        ink.skyline(-SPARE, 51.1, &tops, |_| (HEIGHT + SPARE, paint, paint));
    }
    for (x, half, slant) in [
        (200.0, 50.0, -90.0),
        (520.0, 76.0, -30.0),
        (820.0, 60.0, 50.0),
        (1080.0, 48.0, 110.0),
    ] {
        moonbeam(ink, x, half, 76.0, slant, 0.1);
    }
    kelp(ink, 90.0, 330.0);
    kelp(ink, 1195.0, 380.0);
    kelp(ink, 1130.0, 210.0);
    whale(ink);
    for (x, y, size) in [
        (240.0, 245.0, 0.8),
        (1060.0, 560.0, 1.0),
        (330.0, 600.0, 0.65),
    ] {
        jelly(ink, vec2(x, y), size);
    }
    // A shoal.
    ink.hard = true;
    for k in 0..26 {
        let t = k as f32;
        let at = vec2(
            720.0 + 13.0 * t + 22.0 * (t * 1.9).sin(),
            604.0 + 26.0 * (t * 2.7).sin() - 1.5 * t,
        );
        ink.convex(
            &[
                at + vec2(-9.0, 0.0),
                at + vec2(0.0, -5.0),
                at + vec2(9.0, 0.0),
                at + vec2(0.0, 5.0),
            ],
            hex(0x70c8d0),
        );
        ink.convex(
            &[
                at + vec2(-7.0, 0.0),
                at + vec2(-14.0, -5.0),
                at + vec2(-14.0, 5.0),
            ],
            hex(0x4c9cb8),
        );
    }
    ink.hard = false;
    // Iron ribs hold back the sea.
    for x in [0.0, 426.0, 853.0, 1280.0] {
        ink.rect(x - 9.0, 60.0, 18.0, 620.0, hex(0x0c3c60));
        ink.rect(x - 9.0, 60.0, 4.0, 620.0, hex(0x4c98b4));
        for y in 0..8 {
            ink.circle(vec2(x + 2.0, 110.0 + 76.0 * y as f32), 3.4, hex(0x4c98b4));
        }
    }
    for (x, y) in [
        (426.0, 290.0),
        (853.0, 290.0),
        (560.0, 620.0),
        (853.0, 610.0),
    ] {
        sconce(ink, x, y);
    }
}

fn kelp(ink: &mut Ink, x: f32, high: f32) {
    let stem = |t: f32| vec2(x + 24.0 * (t * 6.0).sin(), 690.0 - high * t);
    let points: Vec<Vec2> = (0..=14).map(|k| stem(k as f32 / 14.0)).collect();
    ink.stroke(&points, 6.0, hex(0x1c7c70), false);
    ink.hard = true;
    for k in 1..14 {
        let at = stem(k as f32 / 14.0);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        ink.convex(
            &[
                at,
                at + vec2(22.0 * side, -18.0),
                at + vec2(42.0 * side, -30.0),
                at + vec2(26.0 * side, -4.0),
            ],
            if k % 2 == 0 {
                hex(0x2c9c80)
            } else {
                hex(0x187468)
            },
        );
    }
    ink.hard = false;
}

fn jelly(ink: &mut Ink, at: Vec2, size: f32) {
    let bell: Vec<Vec2> = sweep((at.x, at.y), 38.0 * size, PI, TAU, 14);
    for k in 0..5 {
        let x = at.x + (-24.0 + 12.0 * k as f32) * size;
        let arm: Vec<Vec2> = (0..7)
            .map(|i| {
                vec2(
                    x + 5.0 * size * (i as f32 * 1.4 + k as f32).sin(),
                    at.y + 15.0 * size * i as f32,
                )
            })
            .collect();
        ink.ribbon(&arm, |i| {
            ((6.0 - 0.7 * i as f32) * size, fade(hex(0xc890e0), 0.7))
        });
    }
    ink.convex(&bell, hex(0xa878d8));
    ink.crescent(&bell, vec2(-0.5, -0.86), 0.3, 12.0 * size, hex(0xe0b8f0));
}

/// The blue whale, which hangs across the whole hall.
fn whale(ink: &mut Ink) {
    let (back, belly) = (hex(0x3c6cb4), hex(0x90bcd8));
    let mut brush = brush(ink, 640.0, 424.0, 1.0);
    brush.form(
        &[
            (-470.0, 34.0),
            (-505.0, 96.0),
            (-560.0, 112.0),
            (-530.0, 66.0),
            (-548.0, 26.0),
            (-588.0, 2.0),
            (-520.0, 4.0),
            (-468.0, 18.0),
        ],
        back,
    );
    brush.form(
        &[
            (-490.0, 32.0),
            (-360.0, 56.0),
            (-160.0, 104.0),
            (60.0, 122.0),
            (270.0, 104.0),
            (430.0, 48.0),
            (486.0, 6.0),
            (470.0, -40.0),
            (380.0, -92.0),
            (200.0, -112.0),
            (0.0, -98.0),
            (-200.0, -50.0),
            (-380.0, 2.0),
            (-490.0, 14.0),
        ],
        back,
    );
    // The pleats of its throat.
    brush.patch(
        &[
            (484.0, 2.0),
            (400.0, -14.0),
            (260.0, -34.0),
            (90.0, -52.0),
            (-60.0, -76.0),
            (60.0, -103.0),
            (200.0, -112.0),
            (380.0, -92.0),
            (468.0, -42.0),
        ],
        belly,
    );
    for k in 0..6 {
        let t = k as f32 / 6.0;
        brush.line(
            &[
                (474.0 - 34.0 * t, -12.0 - 52.0 * t),
                (330.0, -34.0 - 62.0 * t),
                (120.0 + 60.0 * t, -58.0 - 48.0 * t),
            ],
            4.0,
            2.5,
            mix(belly, back, 0.6),
        );
    }
    brush.form(
        &[
            (210.0, -46.0),
            (150.0, -76.0),
            (60.0, -168.0),
            (92.0, -170.0),
            (180.0, -124.0),
            (244.0, -70.0),
        ],
        mix(back, DARK, 0.15),
    );
    brush.form(&[(-250.0, 82.0), (-300.0, 112.0), (-284.0, 74.0)], back);
    brush.dot((356.0, 6.0), 10.0, 8.0, DARK);
    brush.dot((353.0, 9.0), 3.0, 3.0, CREAM);
    brush.line(
        &[(484.0, 4.0), (420.0, 0.0), (350.0, -14.0)],
        4.0,
        2.0,
        mix(back, DARK, 0.5),
    );
}

fn planet(ink: &mut Ink, at: Vec2, radius: f32, bands: [Color; 3]) {
    let face: Vec<Vec2> = sweep((at.x, at.y), radius, 0.0, TAU, 52)[..52].to_vec();
    ink.convex(&face, bands[0]);
    for (from, to, paint) in [
        (-0.62, -0.42, 1),
        (-0.2, 0.08, 2),
        (0.3, 0.44, 1),
        (0.6, 0.8, 2),
    ] {
        let y = at.y + from * radius;
        let band = corners(at.x - radius, y, radius * 2.0, (to - from) * radius);
        ink.convex(&clip(&band, &face), bands[paint]);
    }
    let lit = clip(
        &sweep(
            (at.x - radius * 0.3, at.y - radius * 0.3),
            radius * 1.06,
            0.0,
            TAU,
            52,
        )[..52],
        &face,
    );
    // The night side, and then the day side again.
    ink.crescent(&face, vec2(0.7, 0.7), 0.34, radius * 0.7, fade(DARK, 0.5));
    ink.crescent(
        &lit,
        vec2(-0.7, -0.7),
        0.12,
        radius * 0.12,
        fade(CREAM, 0.35),
    );
}

fn space(ink: &mut Ink) {
    wall(ink, hex(0x24185c));
    // Rings round the sun, as on an old map of the heavens.
    let sun = vec2(470.0, 420.0);
    for (radius, paint) in [
        (560.0, 0x2c2070),
        (420.0, 0x382884),
        (290.0, 0x483498),
        (170.0, 0x6844a8),
    ] {
        ink.circle(sun, radius, hex(paint));
    }
    ink.rect(-SPARE, -SPARE, WIDTH + SPARE * 2.0, 84.0, hex(0x24185c));
    for k in 0..90_i64 {
        let at = vec2(
            crate::shared::random::hash(61, k) * WIDTH,
            80.0 + crate::shared::random::hash(62, k) * 580.0,
        );
        let r = 1.2 + 2.2 * crate::shared::random::hash(63, k).powi(2);
        ink.hard = true;
        ink.convex(
            &[
                at - vec2(0.0, r * 1.8),
                at + vec2(r, 0.0),
                at + vec2(0.0, r * 1.8),
                at - vec2(r, 0.0),
            ],
            fade(CREAM, 0.8),
        );
        ink.hard = false;
    }
    for radius in [170.0, 290.0, 420.0] {
        ink.ring(sun, radius, 2.0, hex(0x9c78d8));
    }
    let face: Vec<Vec2> = sweep((sun.x, sun.y), 84.0, 0.0, TAU, 40)[..40].to_vec();
    ink.hard = true;
    for k in 0..16 {
        let turn = Vec2::from_angle(k as f32 / 16.0 * TAU);
        let side = turn.perp() * 14.0;
        let long = if k % 2 == 0 { 132.0 } else { 112.0 };
        ink.convex(
            &[
                sun + turn * 80.0 - side,
                sun + turn * long,
                sun + turn * 80.0 + side,
            ],
            hex(0xe89438),
        );
    }
    ink.hard = false;
    ink.convex(&face, hex(0xf0b048));
    ink.crescent(&face, vec2(0.6, 0.8), 0.3, 26.0, hex(0xd87838));
    // The ribs of the dome.
    for x in [60.0, 640.0, 1240.0] {
        let bend = (x - 640.0) * 0.16;
        let rib: Vec<Vec2> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                vec2(x + bend * (t * t - 1.0) * 1.6, 60.0 + 620.0 * t)
            })
            .collect();
        ink.stroke(&rib, 13.0, hex(0x443080), false);
        ink.stroke(&rib, 3.5, hex(0x8c6cd0), false);
    }
    planet(
        ink,
        vec2(560.0, 250.0),
        26.0,
        [hex(0xd8784c), hex(0xb85c44), hex(0xe89868)],
    );
    planet(
        ink,
        vec2(250.0, 590.0),
        40.0,
        [hex(0x3c90d0), hex(0x48a878), hex(0x68b8e0)],
    );
    planet(
        ink,
        vec2(230.0, 250.0),
        32.0,
        [hex(0x9c80c8), hex(0x7c60b0), hex(0xb8a0d8)],
    );
    // One with rings, which will not fit in the hall.
    let at = vec2(960.0, 330.0);
    let tilt = |k: f32, reach: Vec2| {
        let turn = Vec2::from_angle(k) * reach;
        at + Vec2::from_angle(-0.36).rotate(turn)
    };
    // Its rings go behind it, and then in front.
    let rings = [
        (272.0, 15.0, 0xc89c70),
        (238.0, 26.0, 0xe0b888),
        (206.0, 10.0, 0xa47c70),
    ];
    for front in [false, true] {
        for (reach, wide, paint) in rings {
            let (from, count) = if front { (0.25, 44) } else { (0.0, 64) };
            let turn = if front { PI - 0.5 } else { TAU };
            let ring: Vec<Vec2> = (0..=count)
                .map(|k| {
                    tilt(
                        from + turn * k as f32 / count as f32,
                        vec2(reach, reach * 0.26),
                    )
                })
                .collect();
            let points = if front { &ring[..] } else { &ring[..count] };
            // Seen from the side, it is thinner near and far than at its ends.
            ink.stroke(points, wide * 0.62, hex(paint), !front);
        }
        if !front {
            planet(
                ink,
                at,
                142.0,
                [hex(0xd89c60), hex(0xb87850), hex(0xe8b880)],
            );
        }
    }
    rocket(ink, 1190.0);
    moonbeam(ink, 760.0, 70.0, 75.0, -170.0, 0.07);
    for (x, y) in [(60.0, 440.0), (640.0, 610.0), (640.0, 300.0)] {
        sconce(ink, x, y);
    }
}

fn rocket(ink: &mut Ink, x: f32) {
    let mut brush = brush(ink, x, 672.0, 1.0);
    let skin = hex(0xb0b4e0);
    for side in [-1.0, 1.0] {
        brush.block(
            &[
                (24.0 * side, 90.0),
                (62.0 * side, 20.0),
                (62.0 * side, -8.0),
                (24.0 * side, 26.0),
            ],
            hex(0xc04c70),
        );
    }
    brush.form(
        &[
            (0.0, 330.0),
            (26.0, 280.0),
            (38.0, 200.0),
            (36.0, 100.0),
            (24.0, 14.0),
            (-24.0, 14.0),
            (-36.0, 100.0),
            (-38.0, 200.0),
            (-26.0, 280.0),
        ],
        skin,
    );
    brush.patch(
        &[
            (0.0, 330.0),
            (17.0, 300.0),
            (26.0, 276.0),
            (0.0, 270.0),
            (-26.0, 276.0),
            (-17.0, 300.0),
        ],
        hex(0xc04c70),
    );
    for y in [220.0, 150.0] {
        brush.oval((0.0, y), 17.0, 17.0, mix(BRASS, skin, 0.2));
        brush.dot((0.0, y), 11.0, 11.0, hex(0x2c3c8c));
    }
    brush.mark(
        &[(-36.0, 90.0), (36.0, 90.0), (35.0, 78.0), (-35.0, 78.0)],
        hex(0xc04c70),
    );
}

fn dinosaurs(ink: &mut Ink) {
    let stone = hex(0x7c4c94);
    wall(ink, hex(0x54306c));
    // Painted all across the wall, under arches of iron.
    let sky = Night {
        moon: vec2(980.0, 150.0),
        radius: 62.0,
        rings: [hex(0x20205c), hex(0x2c3480), hex(0x404ca0), hex(0x5870c0)],
        face: hex(0xf0ecd8),
        day: false,
    };
    night(
        ink,
        &corners(-SPARE, 75.0, WIDTH + SPARE * 2.0, 480.0),
        &sky,
    );
    // The world as it was: a volcano, a lake, and somebody having a drink.
    let far = hex(0x4c3c8c);
    ink.convex(
        &[
            vec2(250.0, 600.0),
            vec2(470.0, 250.0),
            vec2(560.0, 250.0),
            vec2(800.0, 600.0),
        ],
        far,
    );
    ink.convex(
        &[
            vec2(560.0, 250.0),
            vec2(800.0, 600.0),
            vec2(610.0, 600.0),
            vec2(530.0, 250.0),
        ],
        mix(far, DARK, 0.4),
    );
    let (hot, bright) = (hex(0xe06038), hex(0xf8b048));
    ink.ellipse(vec2(515.0, 251.0), vec2(45.0, 9.0), hot);
    ink.ellipse(vec2(515.0, 250.0), vec2(34.0, 5.0), bright);
    for (points, wide) in [
        (
            [
                (500.0, 254.0),
                (486.0, 320.0),
                (452.0, 380.0),
                (440.0, 450.0),
            ],
            17.0,
        ),
        (
            [
                (522.0, 254.0),
                (530.0, 340.0),
                (516.0, 430.0),
                (536.0, 540.0),
            ],
            22.0,
        ),
        (
            [
                (546.0, 254.0),
                (574.0, 320.0),
                (590.0, 390.0),
                (586.0, 400.0),
            ],
            13.0,
        ),
    ] {
        let run: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
        let run = smooth(&run, false, |_| 5);
        let last = run.len() as f32;
        ink.ribbon(&run, |k| (wide * (1.0 - 0.8 * k as f32 / last), hot));
        ink.ribbon(&run, |k| (wide * 0.42 * (1.0 - k as f32 / last), bright));
    }
    for (k, r) in [26.0, 34.0, 44.0, 54.0].into_iter().enumerate() {
        let k = k as f32;
        ink.circle(
            vec2(520.0 + 24.0 * k + 12.0 * k * k, 226.0 - 32.0 * k),
            r,
            mix(hex(0xb05868), far, 0.2 + 0.18 * k),
        );
    }
    let tops: Vec<f32> = (0..=26)
        .map(|i| 520.0 + 26.0 * (i as f32 * 0.7).sin())
        .collect();
    ink.skyline(-SPARE, 51.1, &tops, |_| {
        (HEIGHT + SPARE, hex(0x2c6464), hex(0x2c6464))
    });
    long_neck(ink, 900.0, hex(0x3c8478));
    ink.rect(-SPARE, 610.0, WIDTH + SPARE * 2.0, 80.0, hex(0x245058));
    for (x, high, lean) in [
        (110.0, 330.0, 40.0),
        (1185.0, 370.0, -50.0),
        (330.0, 210.0, -24.0),
        (1060.0, 190.0, 24.0),
    ] {
        palm(ink, x, high, lean);
    }
    for x in [40.0, 640.0, 1240.0] {
        column(ink, x, 23.0, 75.0, stone, mix(BRASS, stone, 0.2));
    }
    for (a, b) in [(40.0, 640.0), (640.0, 1240.0)] {
        let rib = sweep(((a + b) / 2.0, 330.0), 292.0, PI, TAU, 30);
        let rib: Vec<Vec2> = rib
            .iter()
            .map(|at| vec2(at.x, 330.0 - (330.0 - at.y) * 0.84))
            .collect();
        ink.stroke(&rib, 17.0, stone, false);
        ink.stroke(&rib, 4.0, mix(stone, MOON, 0.6), false);
    }
    moonbeam(ink, 960.0, 120.0, 75.0, -250.0, 0.09);
    moonbeam(ink, 330.0, 80.0, 75.0, -170.0, 0.07);
    for (x, y) in [
        (40.0, 300.0),
        (1240.0, 300.0),
        (470.0, 620.0),
        (810.0, 620.0),
    ] {
        sconce(ink, x, y);
    }
}

fn palm(ink: &mut Ink, x: f32, high: f32, lean: f32) {
    let trunk = |t: f32| vec2(x + lean * t * t, 660.0 - high * t);
    let points: Vec<Vec2> = (0..=8).map(|k| trunk(k as f32 / 8.0)).collect();
    ink.ribbon(&points, |k| (17.0 - 1.0 * k as f32, hex(0x6c4468)));
    let lit: Vec<Vec2> = points.iter().map(|&at| at - vec2(4.0, 0.0)).collect();
    ink.ribbon(&lit, |k| (5.0 - 0.3 * k as f32, hex(0x9c6c7c)));
    let head = trunk(1.0);
    for k in 0..9 {
        // Each frond goes up and out, and droops.
        let way = -1.0 + 0.25 * k as f32;
        let long = high * 0.4 + 24.0;
        let up = long * (0.62 - 0.34 * way.abs());
        let frond = [
            head,
            head + vec2(way * long * 0.5, -up),
            head + vec2(way * long * 0.95, -up * 0.75 + long * 0.1),
            head + vec2(way * long * 1.2, long * (0.05 + 0.4 * way.abs())),
        ];
        let line = smooth(&frond, false, |_| 4);
        let last = (line.len() - 1) as f32;
        let leaf = if k % 2 == 0 {
            hex(0x3c9470)
        } else {
            hex(0x286c60)
        };
        ink.ribbon(&line, |k| {
            let t = k as f32 / last;
            (3.0 + high * 0.075 * (t * PI).sin(), leaf)
        });
    }
}

fn long_neck(ink: &mut Ink, x: f32, skin: Color) {
    let mut brush = brush(ink, x, 616.0, 1.0);
    brush.form(
        &[
            (-250.0, 60.0),
            (-140.0, 112.0),
            (-40.0, 156.0),
            (50.0, 150.0),
            (110.0, 176.0),
            (152.0, 262.0),
            (190.0, 292.0),
            (232.0, 276.0),
            (228.0, 264.0),
            (188.0, 262.0),
            (160.0, 176.0),
            (110.0, 96.0),
            (92.0, 60.0),
            (92.0, 0.0),
            (62.0, 0.0),
            (56.0, 56.0),
            (-34.0, 56.0),
            (-40.0, 0.0),
            (-72.0, 0.0),
            (-82.0, 70.0),
            (-150.0, 74.0),
        ],
        skin,
    );
    brush.dot((200.0, 279.0), 4.0, 4.0, DARK);
}
