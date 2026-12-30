//! The Queen in a balloon over her kingdom, which is not a large one.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{block, cloud, flag, hill, rings};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::palette::{
    AMBER, CORAL, DARK_WOOD, EMERALD, EYE, GILT, GOLD, GRASS, LINEN, MINT, NIGHT, Nest, PAPER,
    ROSE, RUBY, SAPPHIRE, SOOT, STEEL, TEAL, VIOLET, WHITE, WINE, WOOD,
};
use crate::tile_palace_view::queen::{Holds, bust, crown};

pub fn back(pen: &mut Pen) {
    let sky = [
        hex(0xfffdea),
        hex(0xfff0a8),
        hex(0xffd2a0),
        hex(0xf8a4b0),
        hex(0xc88ad8),
        hex(0x8a7ce4),
        hex(0x4c78e0),
        hex(0x2a58c4),
        hex(0x20409c),
    ];
    rings(pen, vec2(118.0, 330.0), 52.0, 58.0, &sky);
    for (x, y, high) in [
        (420.0, 190.0, 130.0),
        (520.0, 184.0, 170.0),
        (590.0, 180.0, 120.0),
    ] {
        pen.cut(
            &[(x - 90.0, y), (x, y + high), (x + 90.0, y)],
            hex(0x6a58c0),
        );
        pen.plain(
            &[
                (x, y + high),
                (x - 24.0, y + high - 34.0),
                (x - 4.0, y + high - 26.0),
                (x + 12.0, y + high - 40.0),
                (x + 22.0, y + high - 32.0),
            ],
            WHITE,
        );
    }
    cloud(pen, vec2(66.0, 552.0), 1.1, LINEN);
    cloud(pen, vec2(548.0, 548.0), 1.0, LINEN);
    cloud(pen, vec2(556.0, 408.0), 0.8, hex(0xffd8d0));
    cloud(pen, vec2(34.0, 262.0), 0.9, hex(0xfff0dc));
    // The sea, with a ship on it.
    block(pen, 330.0, 100.0, 280.0, 88.0, SAPPHIRE);
    for (x, y, long) in [
        (400.0, 172.0, 30.0),
        (560.0, 160.0, 44.0),
        (440.0, 146.0, 40.0),
    ] {
        pen.line(&[(x, y), (x + long, y)], 3.4, hex(0x84c4ff));
    }
    ship(pen, vec2(516.0, 160.0));
    fields(pen);
    palace(pen, vec2(226.0, 60.0));
}

fn ship(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::splat(1.15), |pen| {
        pen.line(&[(0.0, 6.0), (0.0, 58.0)], 3.4, DARK_WOOD);
        pen.cut(&[(-3.0, 14.0), (-3.0, 54.0), (-30.0, 16.0)], CORAL);
        pen.cut(&[(3.0, 14.0), (3.0, 50.0), (34.0, 16.0)], LINEN);
        pen.cut(
            &[(-32.0, 10.0), (36.0, 10.0), (24.0, -8.0), (-22.0, -8.0)],
            WOOD,
        );
    });
}

fn fields(pen: &mut Pen) {
    hill(pen, -200.0, 420.0, 176.0, GRASS);
    let patch = |pen: &mut Pen, points: &[(f32, f32)], colour: Color, rows: Color| {
        pen.plain(points, colour);
        // Furrows, from one end to the other.
        for k in 1..5 {
            let t = k as f32 / 5.0;
            let along =
                |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            pen.line(
                &[along(points[0], points[1]), along(points[3], points[2])],
                4.0,
                rows,
            );
        }
    };
    patch(
        pen,
        &[(-10.0, 84.0), (96.0, 106.0), (82.0, 166.0), (-10.0, 150.0)],
        GOLD,
        AMBER,
    );
    patch(
        pen,
        &[(-10.0, -10.0), (150.0, -10.0), (128.0, 90.0), (-10.0, 80.0)],
        hex(0x57b84c),
        hex(0x2c8450),
    );
    pen.plain(
        &[
            (150.0, -10.0),
            (610.0, -10.0),
            (610.0, 104.0),
            (380.0, 122.0),
            (130.0, 90.0),
        ],
        GRASS,
    );
    patch(
        pen,
        &[
            (452.0, -10.0),
            (610.0, -10.0),
            (610.0, 88.0),
            (470.0, 104.0),
        ],
        ROSE,
        WINE,
    );
    let river = curve(vec2(350.0, -16.0), vec2(470.0, 60.0), vec2(376.0, 128.0), 7);
    pen.ribbon(&river, |t| 58.0 - 30.0 * t, SAPPHIRE);
    pen.ribbon(&river, |t| 12.0 - 8.0 * t, hex(0x84c4ff));
    windmill(pen, vec2(62.0, 60.0));
    for (x, y) in [(300.0, 22.0), (324.0, 60.0), (276.0, 48.0)] {
        sheep(pen, vec2(x, y));
    }
    for (x, y, size) in [(590.0, 96.0, 1.0), (470.0, 106.0, 0.7), (166.0, 116.0, 0.7)] {
        pen.line(&[(x, y - 8.0), (x, y + 8.0)], 5.0, DARK_WOOD);
        pen.ball(vec2(x, y + 20.0 * size), Vec2::splat(18.0 * size), EMERALD);
    }
    // A road to the sea, and its lamp.
    pen.within(vec2(546.0, 100.0), 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-13.0, 0.0), (-8.0, 60.0), (8.0, 60.0), (13.0, 0.0)],
            WHITE,
        );
        for y in [12.0, 36.0] {
            pen.plain(
                &[(-12.0, y), (-11.0, y + 11.0), (11.0, y + 11.0), (12.0, y)],
                RUBY,
            );
        }
        pen.cut(&[(-10.0, 74.0), (0.0, 86.0), (10.0, 74.0)], RUBY);
        block(pen, -7.0, 60.0, 14.0, 14.0, GOLD);
    });
}

fn windmill(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-24.0, -26.0), (-14.0, 52.0), (14.0, 52.0), (24.0, -26.0)],
            PAPER,
        );
        pen.cut(&[(-18.0, 50.0), (0.0, 74.0), (18.0, 50.0)], RUBY);
        block(pen, -6.0, -26.0, 12.0, 20.0, DARK_WOOD);
        block(pen, -5.0, 16.0, 10.0, 12.0, SAPPHIRE);
    });
}

fn sails(pen: &mut Pen, at: Vec2, turn: f32) {
    for k in 0..4 {
        pen.within(at, 0.4 + turn + PI / 2.0 * k as f32, Vec2::ONE, |pen| {
            pen.line(&[(0.0, 0.0), (0.0, 54.0)], 3.4, DARK_WOOD);
            pen.cut(
                &[(1.0, 14.0), (1.0, 54.0), (15.0, 52.0), (15.0, 16.0)],
                LINEN,
            );
        });
    }
    pen.dot(at, vec2(5.0, 5.0), GILT);
}

fn sheep(pen: &mut Pen, at: Vec2) {
    for x in [-6.0, 6.0] {
        pen.line(&[(at.x + x, at.y), (at.x + x, at.y - 9.0)], 3.0, EYE);
    }
    pen.ball(at + vec2(0.0, 4.0), vec2(14.0, 9.5), WHITE);
    pen.ball(at + vec2(13.0, 8.0), vec2(6.0, 5.4), hex(0x4a3a6a));
}

fn palace(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for (x, high) in [(-58.0, 62.0), (40.0, 62.0)] {
            pen.cut(
                &[(x, 0.0), (x, high), (x + 18.0, high), (x + 18.0, 0.0)],
                CORAL,
            );
            pen.cut(
                &[(x - 4.0, high), (x + 9.0, high + 30.0), (x + 22.0, high)],
                TEAL,
            );
        }
        pen.cut(
            &[(-44.0, 0.0), (-44.0, 44.0), (44.0, 44.0), (44.0, 0.0)],
            PAPER,
        );
        pen.cut(
            &[(-22.0, 44.0), (-22.0, 66.0), (22.0, 66.0), (22.0, 44.0)],
            PAPER,
        );
        pen.form(
            &(0..=8)
                .map(|k| vec2(0.0, 66.0) + Vec2::from_angle(PI * k as f32 / 8.0) * vec2(23.0, 26.0))
                .collect::<Vec<_>>(),
            TEAL,
        );
        pen.dot(vec2(0.0, 95.0), vec2(4.0, 5.0), GOLD);
        for x in [-34.0, -16.0, 9.0, 27.0] {
            block(pen, x, 22.0, 8.0, 13.0, SAPPHIRE);
        }
        block(pen, -7.0, 0.0, 14.0, 17.0, WINE);
    });
}

pub fn front(pen: &mut Pen, time: f32) {
    sails(pen, vec2(62.0, 108.0), time * 2.4);
    let go = (time * 1.5).min(1.0);
    flag(pen, vec2(226.0, 158.0), 0.6, RUBY, time);
    geese(pen, vec2(82.0 + 14.0 * time, 452.0 + 6.0 * time), time);
    kite(
        pen,
        vec2(520.0, 316.0) + go * vec2(0.0, 16.0) * (time * 3.0).sin(),
        time,
    );

    let bob = vec2(5.0 * (time * 1.4).sin(), 9.0 * (time * 2.1).sin());
    let tilt = 0.05 * (time * 1.4).sin();
    pen.within(vec2(318.0, 418.0) + bob, tilt, Vec2::ONE, |pen| {
        for x in [-52.0, -26.0, 26.0, 52.0] {
            pen.line(&[(x * 1.7, -96.0), (x * 0.92, -224.0)], 2.6, DARK_WOOD);
        }
        envelope(pen);
        let pose = Pose {
            mood: if time > 0.25 { Mood::Glad } else { Mood::Keen },
            look: vec2(0.8, -0.5),
            time,
            hands: [
                vec2(58.0, 136.0),
                vec2(-58.0, 138.0 + 16.0 * (time * 9.0).sin()),
            ],
        };
        pen.within(vec2(0.0, -346.0), 0.0, Vec2::splat(0.8), |pen| {
            bust(pen, &pose, EMERALD, Holds::Nothing);
            pen.within(pose.hands[0], -0.25, Vec2::ONE, telescope);
        });
        basket(pen);
    });
}

/// Stripes that narrow to the top and the bottom, each in the light that it faces.
fn envelope(pen: &mut Pen) {
    let colours = [WINE, GOLD, RUBY, LINEN, SAPPHIRE, GOLD, RUBY, LINEN];
    /// Close together where the silk curves most.
    const CUTS: [f32; 13] = [
        0.0, 0.01, 0.035, 0.08, 0.15, 0.24, 0.35, 0.48, 0.62, 0.72, 0.82, 0.91, 1.0,
    ];
    let gores = colours.len();
    let side = |k: usize, t: f32| {
        // From the crown of the balloon down to its neck.
        let wide = if t < 0.62 {
            (1.0 - (1.0 - t / 0.62_f32).powi(2)).sqrt()
        } else {
            1.0 - 0.72 * ((t - 0.62) / 0.38).powf(1.35)
        };
        let across = -(PI * k as f32 / gores as f32).cos();
        vec2(142.0 * wide * across, 160.0 - 268.0 * t)
    };
    for (k, &colour) in colours.iter().enumerate() {
        let tones = pen.lamp.tones(colour);
        let paint = [
            tones.light,
            tones.light,
            tones.base,
            tones.base,
            tones.base,
            tones.shade,
            tones.shade,
            tones.deep,
        ][k];
        for pair in CUTS.windows(2) {
            // Each strip goes a little under the next, so that no seam shows.
            let (a, b) = (pair[0], pair[1] + 0.006);
            pen.flat(
                &[side(k, a), side(k + 1, a), side(k + 1, b), side(k, b)],
                paint,
            );
        }
    }
    let rim: Vec<Vec2> = CUTS.map(|t| side(0, t)).to_vec();
    pen.ribbon(&rim, |_| 4.0, WHITE);
    // A belt with her own face on it, of course.
    for k in 0..gores {
        let (a, b) = (side(k, 0.68), side(k + 1, 0.68));
        let swag = curve(a, (a + b) / 2.0 - vec2(0.0, 34.0), b, 6);
        pen.form(&swag, if k % 2 == 0 { VIOLET } else { TEAL });
        pen.dot(a, vec2(5.0, 5.0), GILT);
    }
    pen.dot(vec2(0.0, 52.0), vec2(56.0, 56.0), mix(NIGHT, SOOT, 0.2));
    pen.solid(&pen.oval(vec2(0.0, 54.0), vec2(52.0, 52.0)), GILT);
    pen.dot(vec2(0.0, 54.0), vec2(42.0, 42.0), VIOLET);
    pen.within(vec2(0.0, 40.0), 0.0, Vec2::splat(1.35), crown);
    let neck = [
        (-42.0, -106.0),
        (42.0, -106.0),
        (30.0, -122.0),
        (-30.0, -122.0),
    ];
    pen.cut(&neck, AMBER);
}

fn basket(pen: &mut Pen) {
    pen.solid(
        &[
            vec2(-52.0, -230.0),
            vec2(52.0, -230.0),
            vec2(42.0, -296.0),
            vec2(-42.0, -296.0),
        ],
        hex(0xd2924a),
    );
    for y in [-246.0, -262.0, -278.0] {
        pen.line(&[(-46.0, y), (46.0, y)], 2.6, DARK_WOOD);
    }
    for k in 0..7 {
        let x = -36.0 + 12.0 * k as f32;
        pen.line(&[(x * 1.1, -234.0), (x * 0.94, -294.0)], 2.2, DARK_WOOD);
    }
    pen.rope(&[vec2(-55.0, -230.0), vec2(55.0, -230.0)], |_| 11.0, WOOD);
    for x in [-60.0, 58.0] {
        pen.line(&[(x * 0.9, -232.0), (x, -252.0)], 2.4, DARK_WOOD);
        pen.ball(vec2(x, -264.0), vec2(11.0, 14.0), PAPER);
    }
}

fn telescope(pen: &mut Pen) {
    pen.rope(&[vec2(-24.0, 14.0), vec2(14.0, 14.0)], |_| 13.0, GILT);
    pen.rope(&[vec2(12.0, 14.0), vec2(52.0, 14.0)], |_| 18.0, WINE);
    pen.rope(&[vec2(48.0, 14.0), vec2(56.0, 14.0)], |_| 23.0, GILT);
}

fn geese(pen: &mut Pen, at: Vec2, time: f32) {
    for (k, (x, y)) in [(0.0, 0.0), (-46.0, 22.0), (-40.0, -28.0)]
        .into_iter()
        .enumerate()
    {
        let beat = (time * 9.0 + k as f32).sin() - (k as f32).sin();
        pen.within(at + vec2(x, y), 0.1, Vec2::ONE, |pen| {
            let wing = |pen: &mut Pen, colour| {
                pen.cut(
                    &[(-12.0, 2.0), (-20.0, 28.0 + 16.0 * beat), (8.0, 4.0)],
                    colour,
                );
            };
            wing(pen, STEEL);
            pen.form(&limb(vec2(-12.0, 0.0), vec2(8.0, 2.0), 7.0, 6.0), WHITE);
            pen.form(&limb(vec2(8.0, 2.0), vec2(26.0, 7.0), 4.0, 3.0), WHITE);
            pen.ball(vec2(28.0, 9.0), vec2(5.4, 4.6), WHITE);
            pen.cut(&[(32.0, 10.0), (43.0, 8.0), (32.0, 6.0)], AMBER);
            pen.within(vec2(0.0, 0.0), 0.0, vec2(1.0, 0.8), |pen| wing(pen, WHITE));
        });
    }
}

fn kite(pen: &mut Pen, at: Vec2, time: f32) {
    let string = curve(
        at - vec2(0.0, 34.0),
        at + vec2(-30.0, -110.0),
        vec2(500.0, 104.0),
        7,
    );
    pen.ribbon(&string, |_| 1.6, WHITE);
    pen.within(at, 0.25 + 0.12 * (time * 3.0).sin(), Vec2::ONE, |pen| {
        pen.plain(&[(0.0, 40.0), (-26.0, 6.0), (0.0, 6.0)], CORAL);
        pen.plain(&[(0.0, 40.0), (26.0, 6.0), (0.0, 6.0)], RUBY);
        pen.plain(&[(-26.0, 6.0), (0.0, 6.0), (0.0, -38.0)], MINT);
        pen.plain(&[(26.0, 6.0), (0.0, 6.0), (0.0, -38.0)], TEAL);
        let tail: Vec<Vec2> = (0..8)
            .map(|k| {
                let k = k as f32;
                vec2(6.0 * (k * 1.2 + time * 6.0).sin(), -38.0 - 9.0 * k)
            })
            .collect();
        pen.ribbon(&tail, |_| 2.4, GOLD);
        for (k, at) in tail.iter().enumerate().skip(2).step_by(2) {
            let colour = [GOLD, CORAL, WHITE, SAPPHIRE][k / 2];
            pen.dot(*at, vec2(7.0, 4.0), colour);
        }
    });
    pen.dot(vec2(500.0, 104.0), vec2(4.0, 4.0), EYE);
}
