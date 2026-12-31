//! The eyes on the walls. They follow Bonny, cheer when she finds a bone and wince when she is
//! bumped. When she waits, they look at the nearest bone instead, which is a hint.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::paint::{CREAM, INK};
use super::rooms::Watcher;
use crate::shared::ink::{Ink, mix};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Watching,
    Cheering,
    Wincing,
}

/// A bow through three places.
fn bow(at: Vec2, wide: f32, lift: f32) -> [Vec2; 5] {
    [
        at + vec2(-wide, 0.0),
        at + vec2(-wide * 0.6, -lift * 0.7),
        at + vec2(0.0, -lift),
        at + vec2(wide * 0.6, -lift * 0.7),
        at + vec2(wide, 0.0),
    ]
}

fn spot(ink: &mut Ink, at: Vec2, radius: f32, count: usize, colour: Color) {
    ink.convex(&super::figure::ring(at, radius, count), colour);
}

pub fn draw(ink: &mut Ink, seen: &[Watcher], wall: Color, to: Vec2, mood: Mood, time: f32) {
    let white = mix(CREAM, wall, 0.16);
    let dark = mix(INK, wall, 0.1);
    for (k, watcher) in seen.iter().enumerate() {
        let blinks = (time + k as f32 * 1.37) % 4.1 < 0.13;
        for &(at, size) in &watcher.eyes {
            spot(ink, at, size + 1.6, 10, dark);
            let lid = mix(wall, INK, 0.35);
            match mood {
                Mood::Cheering => {
                    let hop = 1.5 * (time * 14.0 + k as f32).sin();
                    let bow = bow(at + vec2(0.0, size * 0.3 + hop), size * 0.72, size * 0.8);
                    ink.stroke(&bow, size * 0.36, white, false);
                }
                Mood::Wincing => {
                    let side = size * 0.6;
                    ink.stroke(
                        &[
                            at + vec2(-side, -side * 0.7),
                            at + vec2(side * 0.5, 0.0),
                            at + vec2(-side, side * 0.7),
                        ],
                        size * 0.32,
                        white,
                        false,
                    );
                }
                Mood::Watching if blinks => {
                    spot(ink, at, size, 8, lid);
                    ink.stroke(&bow(at, size * 0.8, -size * 0.3), size * 0.24, dark, false);
                }
                Mood::Watching => {
                    spot(ink, at, size, if size > 9.0 { 20 } else { 11 }, white);
                    let way = ((to - at) / 150.0).clamp_length_max(1.0);
                    spot(
                        ink,
                        at + way * size * 0.46,
                        size * 0.5,
                        if size > 9.0 { 14 } else { 7 },
                        INK,
                    );
                }
            }
        }
        let Some((at, size)) = watcher.mouth else {
            continue;
        };
        match mood {
            Mood::Watching => {
                ink.stroke(&bow(at, size * 0.62, -size * 0.22), size * 0.3, dark, false)
            }
            Mood::Cheering => {
                let mut open = bow(at - vec2(0.0, size * 0.3), size * 1.1, -size * 1.3).to_vec();
                open.push(at - vec2(0.0, size * 0.42));
                ink.convex(&open, dark);
            }
            Mood::Wincing => {
                ink.convex(&super::figure::ring(at, size * 0.6, 8), dark);
            }
        }
    }
}
