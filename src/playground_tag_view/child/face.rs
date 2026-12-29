//! Heads: hair, hats and faces.

use std::f32::consts::PI;

use macroquad::math::Vec2;
use macroquad::prelude::WHITE;

use super::{HEAD_SIZE, Hair, Looks, Mood, Pose};
use crate::playground_tag_view::palette::LINE;
use crate::playground_tag_view::pen::Pen;
use crate::shared::ink::{hex, mix};

/// Hair that hangs behind the head.
pub(super) fn back_hair(pen: &mut Pen, looks: &Looks, head: (f32, f32), side: bool) {
    let (x, y) = head;
    let shift = if side { -3.0 } else { 0.0 };
    match looks.style {
        Hair::Puffs => {
            for sign in [-1.0_f32, 1.0] {
                let across = if side { -9.0 + sign * 3.0 } else { sign * 12.5 };
                pen.lined_disc(x + across, y + 10.0, 7.5, 7.5, looks.hair);
            }
        }
        Hair::Bob => pen.lined_disc(x + shift, y - 3.5, 15.5, 13.0, looks.hair),
        Hair::Curls => {
            for i in 0..7 {
                let turn = Vec2::from_angle(i as f32 / 6.0 * PI);
                pen.lined_disc(
                    x + shift + turn.x * 12.5,
                    y + 3.0 + turn.y * 11.5,
                    5.6,
                    5.6,
                    looks.hair,
                );
            }
        }
        Hair::Tousled | Hair::Neat => {}
    }
}

pub(super) fn face_and_hair(
    pen: &mut Pen,
    looks: &Looks,
    pose: &Pose,
    head: (f32, f32),
    side: bool,
    behind: bool,
) {
    let (x, y) = head;
    let r = HEAD_SIZE;
    if behind {
        back_hair(pen, looks, head, false);
        pen.lined_disc(x, y, r, r - 0.8, looks.hair);
        let shine = mix(looks.hair, WHITE, 0.16);
        pen.disc(x - 3.5, y + 5.0, 5.5, 3.2, shine);
        // The nape shows under short hair.
        if !matches!(looks.style, Hair::Bob) {
            pen.disc(x, y - 10.8, 5.5, 2.0, looks.skin);
        }
    } else {
        pen.lined_disc(x, y, r, r - 0.8, looks.skin);
        if side {
            // The back of the head, and an ear on it.
            pen.disc(x - 6.2, y + 1.2, 8.0, 11.2, looks.hair);
            pen.disc(x - 2.5, y - 1.5, 3.0, 3.6, looks.skin);
        }
        fringe(pen, looks, head, side);
        features(
            pen,
            looks,
            pose,
            (x + if side { 5.0 } else { 0.0 }, y),
            side,
        );
    }
    if pose.winter {
        hat(pen, looks, head);
    }
}

/// Hair over the brow.
fn fringe(pen: &mut Pen, looks: &Looks, head: (f32, f32), side: bool) {
    let (x, y) = head;
    let r = HEAD_SIZE;
    let hair = looks.hair;
    let floor = match looks.style {
        Hair::Bob => y + 2.6,
        Hair::Puffs => y + 7.0,
        _ => y + 5.0,
    };
    pen.cap(x, y, r + 0.3, r - 0.4, floor, hair);
    match looks.style {
        Hair::Tousled => {
            for (dx, dy, lean) in [(-8.0, 11.0, -4.0), (-1.5, 14.0, -2.0), (5.5, 12.5, 4.0)] {
                let (dx, dy) = (x + dx, y + dy);
                pen.convex(
                    &[
                        (dx - 4.5, dy - 3.0),
                        (dx + lean, dy + 5.5),
                        (dx + 4.5, dy - 3.0),
                    ],
                    hair,
                );
            }
            pen.convex(
                &[
                    (x - 9.0, floor + 0.5),
                    (x - 4.0, floor - 3.0),
                    (x + 1.0, floor + 0.5),
                ],
                hair,
            );
        }
        Hair::Neat => {
            // A side parting.
            pen.convex(
                &[
                    (x - 3.0, floor + 0.5),
                    (x + 9.0, floor - 3.2),
                    (x + 12.5, floor + 0.5),
                ],
                hair,
            );
        }
        Hair::Curls => {
            for dx in [-8.0, -2.5, 3.0, 8.5] {
                pen.disc(x + dx, floor + 0.8, 3.6, 3.0, hair);
            }
        }
        Hair::Puffs => {
            pen.stroke(
                &[
                    (x - 11.5, floor + 0.6),
                    (x, floor + 1.8),
                    (x + 11.5, floor + 0.6),
                ],
                2.4,
                looks.top,
            );
        }
        Hair::Bob => {
            if !side {
                for sign in [-1.0, 1.0] {
                    pen.disc(x + sign * 12.4, y - 2.0, 2.6, 8.0, hair);
                }
            }
        }
    }
    pen.disc(x - 4.5, y + 9.0, 3.8, 1.8, mix(hair, WHITE, 0.25));
}

fn hat(pen: &mut Pen, looks: &Looks, head: (f32, f32)) {
    let (x, y) = head;
    let r = HEAD_SIZE;
    pen.lined_disc(x, y + 17.5, 3.6, 3.6, WHITE);
    pen.cap(x, y + 1.5, r + 2.4, r + 2.0, y + 4.6, LINE);
    pen.cap(x, y + 1.5, r + 0.8, r + 0.4, y + 5.8, looks.top);
    pen.stroke(&[(x - 13.0, y + 6.6), (x + 13.0, y + 6.6)], 4.0, looks.trim);
}

fn features(pen: &mut Pen, looks: &Looks, pose: &Pose, at: (f32, f32), side: bool) {
    let (x, y) = at;
    let blush = mix(looks.skin, hex(0xf0555a), 0.4);
    let hot = pose.mood == Mood::Puffed;
    let gap = if side { 4.0 } else { 5.2 };
    for sign in [-1.0_f32, 1.0] {
        let size = if hot { 3.2 } else { 2.4 };
        pen.disc(x + sign * (gap + 3.6), y - 4.6, size, size * 0.65, blush);
    }

    if pose.mood != Mood::Counting {
        let blinks = (pose.time * 0.31 + x * 0.07).fract() < 0.03;
        for sign in [-1.0_f32, 1.0] {
            eye(pen, pose.mood, x + sign * gap, y - 0.4, sign, blinks);
        }
    }
    if looks.glasses {
        for sign in [-1.0_f32, 1.0] {
            let at = pen.spot(x + sign * (gap + 0.2), y - 0.4);
            pen.ink
                .ring(at, 4.4 * pen.scale, 1.3 * pen.scale, hex(0x31507a));
        }
        pen.stroke(&[(x - 1.0, y), (x + 1.0, y)], 1.3, hex(0x31507a));
    }
    mouth(pen, pose, x, y - 6.6);
}

fn eye(pen: &mut Pen, mood: Mood, x: f32, y: f32, sign: f32, blinks: bool) {
    match mood {
        Mood::Puffed => pen.stroke(
            &[
                (x + sign * 2.4, y + 2.0),
                (x - sign * 1.6, y),
                (x + sign * 2.4, y - 2.0),
            ],
            1.5,
            LINE,
        ),
        Mood::Cheering => pen.stroke(
            &[(x - 2.6, y - 1.0), (x, y + 1.6), (x + 2.6, y - 1.0)],
            1.7,
            LINE,
        ),
        _ if blinks => pen.stroke(&[(x - 2.4, y), (x + 2.4, y)], 1.6, LINE),
        Mood::Scared => {
            pen.disc(x, y + 0.6, 3.7, 4.3, LINE);
            pen.disc(x, y + 0.6, 2.8, 3.4, WHITE);
            pen.disc(x, y + 0.4, 1.4, 1.7, LINE);
        }
        Mood::Dreamy => {
            // Gazing upwards.
            pen.disc(x, y + 1.2, 3.0, 3.4, LINE);
            pen.disc(x + 0.5, y + 2.7, 1.7, 1.6, WHITE);
        }
        _ => {
            pen.disc(x, y, 2.3, 3.2, LINE);
            pen.disc(x + 0.7, y + 1.2, 0.95, 1.1, WHITE);
        }
    }
    match mood {
        Mood::Eager => pen.stroke(
            &[(x + sign * 3.2, y + 5.6), (x - sign * 2.2, y + 3.8)],
            1.7,
            LINE,
        ),
        Mood::Sad => pen.stroke(
            &[(x + sign * 3.0, y + 3.8), (x - sign * 2.0, y + 5.4)],
            1.4,
            LINE,
        ),
        _ => {}
    }
}

fn mouth(pen: &mut Pen, pose: &Pose, x: f32, y: f32) {
    let tongue = hex(0xf0707a);
    let dark = hex(0x7a2438);
    match pose.mood {
        Mood::Happy | Mood::Counting => {
            pen.stroke(
                &[
                    (x - 3.2, y + 0.9),
                    (x - 1.4, y - 0.7),
                    (x + 1.4, y - 0.7),
                    (x + 3.2, y + 0.9),
                ],
                1.5,
                LINE,
            );
        }
        Mood::Eager | Mood::Cheering => {
            pen.convex(
                &[
                    (x - 4.0, y + 1.6),
                    (x + 4.0, y + 1.6),
                    (x + 2.6, y - 2.0),
                    (x - 2.6, y - 2.0),
                ],
                dark,
            );
            pen.convex(
                &[
                    (x - 3.7, y + 1.6),
                    (x + 3.7, y + 1.6),
                    (x + 3.3, y + 0.3),
                    (x - 3.3, y + 0.3),
                ],
                WHITE,
            );
        }
        Mood::Scared => pen.disc(x, y - 0.4, 2.0, 2.4, dark),
        Mood::Puffed => {
            let size = 2.2 + 0.7 * (pose.time * 11.0).sin();
            pen.disc(x, y - 0.4, 2.8, size, dark);
            pen.disc(x, y - 1.4, 1.7, size * 0.45, tongue);
        }
        Mood::Dreamy => pen.stroke(
            &[(x - 2.0, y + 0.4), (x, y - 0.7), (x + 2.0, y + 0.4)],
            1.5,
            LINE,
        ),
        Mood::Sad => pen.stroke(
            &[(x - 2.8, y - 1.2), (x, y + 0.6), (x + 2.8, y - 1.2)],
            1.5,
            LINE,
        ),
    }
}
