//! Lamps, the fireflies that live in them, and the wires between.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, EYE, GILT, GLASS, GLOW, GOLD, LILAC, LINEN, MINT, MOUTH, NIGHT, Nest, PAPER,
    ROSE, SKY, SOOT, STEEL, WARM, WHITE, pen,
};
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::{Pen, curve};

/// How big the glass is drawn. Lamps are never nearer to each other than twice this.
pub const GLOBE: f32 = 21.0;

/// What a firefly makes of things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Humour {
    /// None of its wires is lit.
    Asleep,
    /// Some are, and it has been woken.
    Cross,
    /// All of them are.
    Delighted,
    /// Somebody is carrying it about.
    Dizzy,
}

#[derive(Debug, Clone, Copy)]
pub struct Lamp {
    pub humour: Humour,
    /// 0 is out, and 1 is alight.
    pub glow: f32,
    pub nailed: bool,
    /// Picks the colour of its cap, and keeps it out of step with the rest.
    pub kind: usize,
    pub time: f32,
    /// Leans as it swings or shakes its head, in radians.
    pub lean: f32,
}

const CAPS: [Color; 5] = [CORAL, MINT, SKY, ROSE, AMBER];

/// A disc with more corners than usual, because a lamp is the one thing here that must look
/// round.
fn disc(pen: &mut Pen, size: f32, colour: Color) {
    let corners = ((size * pen.place.scale.y).sqrt() * 4.4).clamp(20.0, 52.0) as usize;
    let rim: Vec<Vec2> = (0..corners)
        .map(|k| Vec2::from_angle(TAU * k as f32 / corners as f32) * size)
        .collect();
    pen.flat(&rim, colour);
}

/// A lamp with its middle at the pen's origin.
pub fn lamp(pen: &mut Pen, lamp: &Lamp) {
    let Lamp {
        humour,
        glow,
        nailed,
        ..
    } = *lamp;
    if glow > 0.02 {
        let beat = 1.0 + 0.04 * (lamp.time * 3.0 + lamp.kind as f32).sin();
        disc(
            pen,
            37.0 * beat * (0.6 + 0.4 * glow),
            fade(AMBER, 0.34 * glow),
        );
        disc(
            pen,
            29.0 * beat * (0.7 + 0.3 * glow),
            fade(GOLD, 0.45 * glow),
        );
    }
    if nailed {
        plate(pen);
    }
    pen.within(Vec2::ZERO, lamp.lean, Vec2::ONE, |pen| {
        let cap = if nailed {
            STEEL
        } else {
            CAPS[lamp.kind % CAPS.len()]
        };
        pen.form(
            &[
                vec2(-9.0, 17.0),
                vec2(9.0, 17.0),
                vec2(7.0, 28.0),
                vec2(-7.0, 28.0),
            ],
            mix(mix(cap, NIGHT, 0.35), cap, glow.max(0.35)),
        );
        // A dark rim and a pale one, so that the glass is seen on any ground.
        disc(pen, GLOBE + 2.6, SOOT);
        disc(pen, GLOBE + 0.6, mix(hex(0x9aa4ec), WHITE, glow));
        disc(pen, GLOBE - 1.6, mix(GLASS, GLOW, glow));
        firefly(pen, lamp);
        let shine = curve(vec2(-16.5, 5.0), vec2(-14.5, 14.0), vec2(-5.0, 17.5), 4);
        pen.ribbon(
            &shine,
            |t| 1.0 + 2.6 * (t * PI).sin(),
            fade(WHITE, 0.55 + 0.4 * glow),
        );
        if nailed {
            nail(pen);
        }
    });
    if humour == Humour::Asleep && !nailed {
        snore(pen, lamp);
    }
}

fn firefly(pen: &mut Pen, lamp: &Lamp) {
    let Lamp {
        humour,
        glow,
        nailed,
        time,
        kind,
        ..
    } = *lamp;
    let awake = humour == Humour::Delighted;
    let hop = if awake {
        1.4 * (time * 9.0 + kind as f32).sin()
    } else {
        0.0
    };
    // One that has been woken is red in the face.
    let out = if humour == Humour::Cross {
        hex(0xd8688c)
    } else {
        hex(0x8c88dc)
    };
    let skin = mix(out, hex(0xfff0b4), glow);
    let dark = mix(EYE, hex(0x8a3418), 0.5 * glow);
    if !nailed {
        for side in [-1.0, 1.0] {
            let wave = if awake {
                3.0 * (time * 21.0).sin()
            } else {
                0.0
            };
            let tip = vec2(9.0 * side, 15.0 + 0.4 * wave);
            pen.ribbon(&[vec2(3.5 * side, 8.0), tip], |_| 1.8, dark);
            pen.dot(tip, Vec2::splat(2.0), mix(LILAC, CORAL, glow));
        }
    }
    let wide = if nailed { 17.2 } else { 15.0 };
    let face = pen.oval(vec2(0.0, -3.0 + hop), vec2(wide, 13.6));
    pen.flat(&face, skin);
    // In its own light, even the far side of it is warm.
    let shade = mix(pen.lamp.tones(skin).shade, hex(0xf6bc62), glow);
    let (face, way) = (pen.all(&face), pen.lamp.way);
    pen.ink.facet(&face, -way, 0.34, f32::MAX, shade);

    let pose = Pose {
        mood: match humour {
            Humour::Delighted => Mood::Glad,
            _ => Mood::Cross,
        },
        look: vec2(0.0, -0.1),
        time: time + 0.9 * kind as f32,
        hands: [Vec2::ZERO; 2],
    };
    for side in [-1.0, 1.0] {
        let at = vec2(6.6 * side, 0.6 + hop);
        match humour {
            Humour::Asleep => {
                let lash = curve(
                    at + vec2(-4.2, 0.0),
                    at - vec2(0.0, 5.0),
                    at + vec2(4.2, 0.0),
                    4,
                );
                pen.ribbon(&lash, |_| 2.0, EYE);
            }
            Humour::Dizzy => swirl(pen, at, 5.6, time * 7.0 * side),
            Humour::Cross | Humour::Delighted => eye(pen, at, vec2(5.0, 5.4), &pose, skin),
        }
        if awake {
            pen.dot(vec2(10.6 * side, -5.0 + hop), vec2(3.0, 2.2), CORAL);
        }
        if humour == Humour::Cross && !nailed {
            let brow = [at + vec2(5.0 * side, 7.4), at + vec2(-3.6 * side, 3.6)];
            pen.ribbon(&brow, |_| 2.6, EYE);
        }
    }
    let lips = vec2(0.0, -7.4 + hop);
    match humour {
        Humour::Asleep => pen.dot(
            lips,
            vec2(2.0, 1.6 + 0.6 * (time * 2.0 + kind as f32).sin()),
            MOUTH,
        ),
        Humour::Cross => mouth(pen, lips, 4.6, &pose, MOUTH),
        Humour::Delighted => mouth(pen, lips + vec2(0.0, 1.6), 6.0, &pose, MOUTH),
        Humour::Dizzy => {
            let wave: Vec<Vec2> = (0..7)
                .map(|k| {
                    lips + vec2(
                        2.2 * (k as f32 - 3.0),
                        1.6 * (k as f32 * 1.7 + time * 12.0).sin(),
                    )
                })
                .collect();
            pen.ribbon(&wave, |_| 2.0, MOUTH);
        }
    }
    if nailed {
        // Eyebrows and a moustache that were the fashion in his youth.
        for side in [-1.0, 1.0] {
            let low = if awake { 7.4 } else { 4.6 };
            pen.flat(
                &[
                    vec2(2.0 * side, low + hop),
                    vec2(8.0 * side, low + 4.6 + hop),
                    vec2(14.5 * side, low + 1.0 + hop),
                    vec2(8.0 * side, low + 0.6 + hop),
                ],
                LINEN,
            );
            pen.flat(
                &[
                    vec2(0.0, -4.4 + hop),
                    vec2(8.0 * side, -5.0 + hop),
                    vec2(14.0 * side, -11.0 + hop),
                    vec2(6.0 * side, -9.6 + hop),
                    vec2(0.0, -7.6 + hop),
                ],
                LINEN,
            );
        }
    }
}

/// An eye that goes round and round.
fn swirl(pen: &mut Pen, at: Vec2, size: f32, turn: f32) {
    pen.dot(at, Vec2::splat(size), WHITE);
    let coil: Vec<Vec2> = (0..=9)
        .map(|k| {
            let t = k as f32 / 9.0;
            at + Vec2::from_angle(turn + t * 8.0) * size * 0.84 * t
        })
        .collect();
    pen.ribbon(&coil, |_| 1.7, EYE);
}

/// What holds an old one where it is.
fn plate(pen: &mut Pen) {
    let corners = |size: f32| -> Vec<Vec2> {
        (0..8)
            .map(|k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.0) * size)
            .collect()
    };
    pen.flat(&corners(34.0), SOOT);
    pen.form(&corners(31.0), STEEL);
    for k in 0..4 {
        let at = Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0) * 26.6;
        pen.dot(at, Vec2::splat(2.8), SOOT);
    }
}

fn nail(pen: &mut Pen) {
    pen.form(
        &[
            vec2(-3.4, 23.0),
            vec2(3.4, 23.0),
            vec2(3.4, 36.0),
            vec2(-3.4, 36.0),
        ],
        STEEL,
    );
    pen.dot(vec2(0.0, 37.0), vec2(11.0, 5.4), SOOT);
    pen.form(&pen.oval(vec2(0.0, 37.6), vec2(9.4, 4.2)), STEEL);
}

/// One Z after another.
fn snore(pen: &mut Pen, lamp: &Lamp) {
    let t = (lamp.time * 0.33 + 0.31 * lamp.kind as f32).fract();
    if !lamp.kind.is_multiple_of(3) || t > 0.7 {
        return;
    }
    let share = t / 0.7;
    let (at, size) = (
        vec2(17.0 + 9.0 * share, 20.0 + 20.0 * share),
        3.0 + 4.0 * share,
    );
    let zed =
        [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(x, y)| at + vec2(x, y) * size);
    pen.ribbon(&zed, |_| 2.2, fade(PAPER, (1.0 - share).min(0.8)));
}

/// How a wire looks at a moment.
#[derive(Debug, Clone, Copy)]
pub struct Cable {
    pub from: Vec2,
    pub to: Vec2,
    pub glow: f32,
    /// Seconds since it was last lit.
    pub since: f32,
}

/// A wire that is out is a thin cord. One that is alight is three times as thick, has a white
/// core, and carries sparks.
pub fn cable(ink: &mut Ink, cable: &Cable, time: f32, kind: usize) {
    let Cable {
        from,
        to,
        glow,
        since,
    } = *cable;
    if glow < 0.98 {
        ink.line(from, to, 6.0, fade(SOOT, 0.75 * (1.0 - glow)));
        ink.line(from, to, 2.8, fade(hex(0x8890d8), 1.0 - glow));
    }
    if glow <= 0.02 {
        return;
    }
    ink.line(from, to, 17.0 * glow, fade(AMBER, 0.26 * glow));
    // A dark edge keeps it plain to see when the whole garden is as bright.
    ink.line(from, to, 11.0 * glow, fade(SOOT, 0.8 * glow));
    ink.line(from, to, 8.0 * glow, mix(AMBER, GILT, 0.4));
    ink.line(from, to, 3.4 * glow, hex(0xfff6c8));
    let long = from.distance(to).max(1.0);
    let along = (to - from) / long;
    let spark = |ink: &mut Ink, share: f32, size: f32| {
        let at = from.lerp(to, share);
        let side = along.perp() * size * 0.62;
        ink.convex(
            &[at - along * size, at + side, at + along * size, at - side],
            WHITE,
        );
    };
    // The first rush of it, and then a spark that strolls.
    if since < 0.4 {
        spark(ink, since / 0.4, 17.0);
    }
    spark(ink, (time * 90.0 / long + 0.37 * kind as f32).fract(), 8.5);
}

/// Where two dark wires cross: the thing to be put right.
pub fn knot(ink: &mut Ink, at: Vec2, size: f32) {
    for (grow, colour) in [(2.2, SOOT), (0.0, CORAL)] {
        let (long, short) = (size + grow * 1.4, size * 0.34 + grow * 0.4);
        for turn in [PI / 4.0, 3.0 * PI / 4.0] {
            let way = Vec2::from_angle(turn);
            let side = way.perp() * short;
            ink.convex(
                &[at - way * long, at + side, at + way * long, at - side],
                colour,
            );
        }
    }
}

/// The same, on a wire that touches a lamp which is not its own.
pub fn snag(ink: &mut Ink, lamp: Vec2, from: Vec2, to: Vec2) {
    let along = (to - from).normalize_or_zero();
    let near = from + along * (lamp - from).dot(along);
    for way in [-1.0, 1.0] {
        knot(ink, near + along * 31.0 * way, 8.0);
    }
}

/// White corners round the lamp that the keys have chosen or the mouse is over.
pub fn chosen(ink: &mut Ink, at: Vec2, time: f32) {
    let reach = 36.0 + 3.0 * (time * 5.0).sin();
    for turn in 0..4 {
        let way = Vec2::from_angle(PI / 4.0 + PI / 2.0 * turn as f32);
        let corner = at + way * reach * 1.15;
        let (x, y) = (
            vec2(-way.x.signum() * 13.0, 0.0),
            vec2(0.0, -way.y.signum() * 13.0),
        );
        for (wide, colour) in [(9.0, SOOT), (5.0, WHITE)] {
            ink.stroke(&[corner + x, corner, corner + y], wide, colour, false);
        }
    }
}

/// The lamp to move, a trail of arrows, and the place for it.
pub fn hint(ink: &mut Ink, from: Vec2, to: Vec2, time: f32) {
    let beat = 3.0 * (time * 5.0).sin();
    for (wide, colour) in [(9.0, SOOT), (5.0, MINT)] {
        ink.ring(from, 35.0 + beat, wide, colour);
        ink.ring(to, 31.0 - beat, wide, colour);
    }
    ink.circle(to, 20.0, fade(MINT, 0.34));
    let way = (to - from).normalize_or_zero();
    let long = from.distance(to) - 84.0;
    let side = way.perp() * 11.0;
    let count = (long / 44.0).max(1.0) as usize;
    for k in 0..count {
        let t = (k as f32 + (time * 1.5).fract()) / count as f32;
        if long < 20.0 {
            break;
        }
        let at = from + way * (42.0 + long * t);
        let arrow = |grow: f32| {
            [
                at + way * (13.0 + grow),
                at + side * (1.0 + grow * 0.1) - way * (7.0 + grow),
                at - way * 1.0,
                at - side * (1.0 + grow * 0.1) - way * (7.0 + grow),
            ]
        };
        for (grow, colour) in [(3.0, SOOT), (0.0, MINT)] {
            let [tip, one, middle, two] = arrow(grow);
            ink.convex(&[tip, one, middle], colour);
            ink.convex(&[tip, middle, two], colour);
        }
    }
}

/// A gloved hand that shows what to do, with one finger out.
pub fn glove(ink: &mut Ink, at: Vec2, shut: bool) {
    let mut pen = pen(ink, WARM, at, if shut { 0.92 } else { 1.0 });
    pen.within(vec2(8.0, -12.0), 0.42, Vec2::ONE, |pen| {
        for (grow, colour) in [(3.0, SOOT), (0.0, WHITE)] {
            let part = |pen: &mut Pen, x: f32, y: f32, w: f32, h: f32| {
                let (w, h) = (w + grow, h + grow);
                pen.flat(
                    &[
                        vec2(x - w, y - h * 0.7),
                        vec2(x - w * 0.6, y - h),
                        vec2(x + w * 0.6, y - h),
                        vec2(x + w, y - h * 0.7),
                        vec2(x + w, y + h * 0.7),
                        vec2(x + w * 0.6, y + h),
                        vec2(x - w * 0.6, y + h),
                        vec2(x - w, y + h * 0.7),
                    ],
                    colour,
                );
            };
            part(pen, 0.0, if shut { 0.0 } else { 6.0 }, 5.0, 17.0);
            for (x, y) in [(9.0, -8.0), (17.5, -10.0), (25.0, -13.0)] {
                part(pen, x, y, 4.6, 11.0);
            }
            part(pen, 11.0, -25.0, 16.0, 13.0);
            part(pen, 11.0, -41.0, 13.0, 5.0);
            part(pen, -9.0, -20.0, 5.0, 9.0);
        }
        pen.line(&[(-1.0, -41.0), (23.0, -41.0)], 5.0, CORAL);
    });
}
