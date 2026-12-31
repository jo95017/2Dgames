//! The prize: a finished dinosaur on its stand, with somebody small beside it.

use macroquad::math::{Vec2, vec2};

use super::brush::{CREAM, DARK, GOLD};
use super::dinosaurs::{Kit, Stand};
use super::halls::ALL;
use super::kid::{Doing, Kid};
use crate::museum_night::{HALLS, PARTS, Phase, World};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, raised};

/// Where the feet stand.
const FLOOR: f32 = 562.0;

/// When the first part comes in, how long after it the next, and how long each takes.
const FIRST: f32 = 0.1;
const NEXT: f32 = 0.11;
const FLIGHT: f32 = 0.24;

/// When a part clicks into its place.
pub fn clicks_at(which: usize) -> f32 {
    FIRST + NEXT * which as f32 + FLIGHT
}

/// When the last one has.
pub fn whole_at() -> f32 {
    clicks_at(PARTS.len() - 1)
}

/// How tall the player is, in metres.
const TALL: f32 = 1.2;

/// How tall they may look, how wide they are for their height, and how far they keep away.
const TALLEST: f32 = 384.0;
const WIDE: f32 = 0.58;
const GAP: f32 = 28.0;

pub struct Page {
    back: Print,
    kit: Kit,
    /// Where the player stands, and how tall they look beside it.
    visitor: (Vec2, f32),
}

impl Page {
    pub fn new(hall: usize) -> Self {
        // Both are at the same scale, so whichever is larger says what that is.
        let fits = Stand::new(hall, vec2(0.0, FLOOR), vec2(990.0, 400.0));
        let shrink = (TALLEST / (fits.metre * TALL)).min(1.0);
        let room = vec2(990.0, 400.0) * shrink;
        let tall = fits.metre * TALL * shrink;
        let half = fits.half(hall) * shrink;
        let left = 640.0 - (half * 2.0 + GAP + tall * WIDE) / 2.0;
        let stand = Stand::new(hall, vec2(left + half, FLOOR), room);
        let beside = left + half * 2.0 + GAP + tall * WIDE / 2.0;
        Self {
            back: Print::new(1.5, |ink| stage(ink, hall)),
            kit: Kit::new(hall, stand),
            visitor: (vec2(beside, FLOOR), tall),
        }
    }

    pub fn draw(&self, ink: &mut Ink, world: &World, time: f32) {
        let age = age(world);
        ink.print(&self.back);
        let stand = &self.kit.stand;
        let whole = age - whole_at();
        // All of it hops once when it is whole.
        let hop = if (0.0..0.36).contains(&whole) {
            (whole / 0.36 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let breath = if whole > 0.36 {
            0.006 * (time * 2.2).sin()
        } else {
            0.0
        };
        self.kit.show(ink, |which| {
            let t = (age - clicks_at(which) + FLIGHT) / FLIGHT;
            if t <= 0.0 {
                return None;
            }
            let t = t.min(1.0);
            let left = (1.0 - t).powi(2);
            let from = Vec2::from_angle(-0.3 - 0.42 * which as f32) * 900.0;
            let turn = Vec2::from_angle(left * if which % 2 == 0 { 2.4 } else { -2.4 });
            let middle = stand.foot - vec2(0.0, 180.0);
            let foot = stand.foot;
            Some(move |at: Vec2| {
                let at = middle + turn.rotate(at - middle) + from * left;
                vec2(at.x, foot.y + (at.y - foot.y) * (1.0 + breath) - 22.0 * hop)
            })
        });
        let (at, tall) = self.visitor;
        let doing = if (0.0..1.6).contains(&whole) {
            Doing::Cheering
        } else {
            Doing::Gazing
        };
        Kid::new(doing, -1.0, time).draw(ink, at, tall, tall < 80.0);
    }
}

fn ray(at: Vec2, from: f32, to: f32, long: f32) -> [Vec2; 3] {
    [
        at,
        at + Vec2::from_angle(from) * long,
        at + Vec2::from_angle(to) * long,
    ]
}

/// The great room of the museum, in the colours of the hall.
fn stage(ink: &mut Ink, hall: usize) {
    let colours = &ALL[hall - 1];
    let wall = mix(colours.storeys[0][0].1, colours.dusk, 0.34);
    ink.rect(-20.0, 40.0, 1_320.0, 720.0, wall);
    // A great sunburst behind it.
    let sun = vec2(640.0, 410.0);
    ink.hard = true;
    let lit = mix(wall, CREAM, 0.1);
    for k in 0..15 {
        let turn = k as f32 / 15.0 * std::f32::consts::TAU;
        ink.convex(&ray(sun, turn, turn + 0.21, 1_100.0), lit);
    }
    ink.hard = false;
    ink.circle(sun, 330.0, mix(wall, DARK, 0.3));
    ink.circle(sun, 306.0, mix(wall, DARK, 0.46));
    // Curtains.
    let cloth = mix(colours.trim, DARK, 0.18);
    for side in [-1.0, 1.0] {
        let edge = |x: f32| 640.0 + side * x;
        for k in 0..4 {
            let paint = if k % 2 == 0 {
                cloth
            } else {
                mix(cloth, DARK, 0.32)
            };
            let (a, b) = (662.0 - 24.0 * k as f32, 638.0 - 24.0 * k as f32);
            ink.convex(
                &[
                    vec2(edge(a), 40.0),
                    vec2(edge(b), 40.0),
                    vec2(edge(b + 30.0), 380.0),
                    vec2(edge(b + 12.0), FLOOR + 30.0),
                    vec2(edge(a), FLOOR + 30.0),
                ],
                paint,
            );
        }
    }
    // The stand.
    ink.rect(
        -20.0,
        FLOOR + 26.0,
        1_320.0,
        200.0,
        mix(colours.ground, DARK, 0.2),
    );
    let stone = mix(colours.trim, DARK, 0.1);
    let stand = [
        vec2(40.0, FLOOR),
        vec2(1_240.0, FLOOR),
        vec2(1_262.0, FLOOR + 40.0),
        vec2(18.0, FLOOR + 40.0),
    ];
    ink.convex(&stand, stone);
    ink.rect(40.0, FLOOR - 2.0, 1_200.0, 6.0, CREAM);
    ink.convex(
        &[
            vec2(30.0, FLOOR + 18.0),
            vec2(1_250.0, FLOOR + 18.0),
            vec2(1_262.0, FLOOR + 40.0),
            vec2(18.0, FLOOR + 40.0),
        ],
        mix(stone, DARK, 0.4),
    );
    ink.convex_blend(
        &[
            vec2(120.0, FLOOR + 4.0),
            vec2(1_060.0, FLOOR + 4.0),
            vec2(1_000.0, FLOOR + 16.0),
            vec2(180.0, FLOOR + 16.0),
        ],
        (0.0, fade(DARK, 0.35)),
        (1.0, fade(DARK, 0.35)),
    );
}

/// Seconds that the page has been open. The last one stays built while the game is won.
fn age(world: &World) -> f32 {
    world.phase_time + if world.phase == Phase::Won { 60.0 } else { 0.0 }
}

/// Its name, what the museum says about it, and how to go on.
pub fn words(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    let age = age(world);
    let it = world.dinosaur();
    let pop = ((age - 0.1) / 0.2).clamp(0.0, 1.0);
    let style = Style::new(52.0 * pop.max(0.02), GOLD)
        .weight(0.2)
        .spread(0.05)
        .centred()
        .light();
    if pop > 0.0 {
        raised(ink, letters, it.name, vec2(640.0, 76.0), &style, DARK);
    }
    panel(ink, vec2(70.0, 594.0), vec2(1_140.0, 120.0), hex(0x241668));
    let style = Style::new(21.0, CREAM)
        .weight(0.18)
        .spread(0.045)
        .narrow(0.96)
        .light()
        .centred();
    let lines = letters.lines(it.fact, &style, 1_060.0);
    let top = if lines.len() > 1 { 613.0 } else { 627.0 };
    for (k, line) in lines.iter().enumerate() {
        letters.write(ink, line, vec2(640.0, top + 31.0 * k as f32), &style);
    }
    if age > 1.0 && world.phase != Phase::Won {
        let glow = 0.75 + 0.25 * (time * 4.0).sin();
        let last = world.hall == HALLS;
        let next = if last {
            "PRESS SPACE"
        } else {
            "PRESS SPACE FOR THE NEXT HALL"
        };
        let style = Style::new(14.0, fade(GOLD, glow))
            .weight(0.2)
            .spread(0.07)
            .light()
            .centred();
        letters.write(ink, next, vec2(640.0, 676.0), &style);
    }
}
