//! What the very small people of the garden live in. Each house stands on the origin.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, DARK_WOOD, EMERALD, GILT, GOLD, Hue, LEAF, LINEN, MOSS, Nest, PAPER, PUMPKIN,
    RUBY, SAPPHIRE, SKY, SOOT, STEEL, TEAL, VIOLET, WHITE, WINE, WOOD,
};
use super::plants::{dome, leaf};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, limb};

/// A round window with a frame. By night there may be somebody at it.
fn window(pen: &mut Pen, hue: &mut Hue, at: Vec2, size: f32, frame: Color) {
    pen.ball(at, Vec2::splat(size + 5.0), hue.of(frame));
    let glass = if hue.is_lit() { GOLD } else { hue.of(SOOT) };
    pen.dot(at, Vec2::splat(size), glass);
    if hue.is_lit() {
        let pane = [(-0.7, 0.1), (-0.1, 0.75), (0.25, 0.7), (-0.6, -0.35)];
        pen.flat(&pane.map(|(x, y)| at + vec2(x, y) * size), WHITE);
        pen.line(&[(at.x, at.y - size), (at.x, at.y + size)], 3.0, frame);
        pen.line(&[(at.x - size, at.y), (at.x + size, at.y)], 3.0, frame);
    }
    hue.windows.push(pen.place.apply(at));
}

/// A door with a round top: shut by night, and wide open when the lamps are lit.
fn door(pen: &mut Pen, hue: &mut Hue, at: Vec2, size: Vec2, colour: Color) {
    let arch = |grow: f32| {
        let half = size.x / 2.0 + grow;
        let mut points = dome(at + vec2(0.0, size.y - size.x / 2.0), vec2(half, half));
        points.push(at - vec2(half, 0.0));
        points.push(at + vec2(half, 0.0));
        points
    };
    pen.form(&arch(6.0), hue.of(mix(colour, WHITE, 0.45)));
    if hue.is_lit() {
        pen.flat(&arch(0.0), GOLD);
        let (w, h) = (size.x, size.y);
        // The light falls on the step, and the door itself swings out to the right.
        pen.flat(
            &[
                at - vec2(w * 0.5, 0.0),
                at + vec2(w * 0.5, 0.0),
                at + vec2(w * 0.9, -14.0),
                at - vec2(w * 0.9, 14.0),
            ],
            mix(GOLD, WHITE, 0.4),
        );
        let hinge = at + vec2(w * 0.5, 0.0);
        pen.form(
            &[
                hinge,
                hinge + vec2(w * 0.46, -7.0),
                hinge + vec2(w * 0.46, h * 0.72),
                hinge + vec2(0.0, h * 0.62),
            ],
            colour,
        );
    } else {
        pen.form(&arch(0.0), hue.of(colour));
        for x in [-0.17, 0.17] {
            pen.line(
                &[
                    (at.x + size.x * x, at.y),
                    (at.x + size.x * x, at.y + size.y * 0.9),
                ],
                1.8,
                hue.of(mix(colour, SOOT, 0.6)),
            );
        }
        pen.dot(
            at + vec2(size.x * 0.3, size.y * 0.42),
            vec2(3.4, 3.4),
            hue.of(GOLD),
        );
    }
    hue.doors.push(pen.place.apply(at));
}

/// A chimney pot.
fn chimney(pen: &mut Pen, hue: &Hue, at: Vec2, size: f32) {
    let brick = hue.of(CORAL);
    pen.within(at, 0.0, Vec2::splat(size), |pen| {
        pen.cut(
            &[(-10.0, -12.0), (10.0, -12.0), (8.0, 26.0), (-8.0, 26.0)],
            brick,
        );
        pen.cut(
            &[(-12.0, 24.0), (12.0, 24.0), (12.0, 32.0), (-12.0, 32.0)],
            brick,
        );
    });
}

pub fn teapot(pen: &mut Pen, hue: &mut Hue) {
    let china = hue.of(SAPPHIRE);
    // The handle and the spout go on behind.
    let handle = [
        vec2(-120.0, 190.0),
        vec2(-270.0, 230.0),
        vec2(-235.0, 110.0),
        vec2(-128.0, 62.0),
    ];
    let mut loop_ = curve(handle[0], handle[1], handle[2], 8);
    loop_.extend(
        curve(handle[2], vec2(-205.0, 60.0), handle[3], 6)
            .into_iter()
            .skip(1),
    );
    pen.rope(&loop_, |_| 27.0, china);
    let spout = curve(vec2(120.0, 84.0), vec2(214.0, 92.0), vec2(252.0, 236.0), 10);
    pen.rope(&spout, |t| 76.0 - 44.0 * t, china);
    pen.ball(vec2(254.0, 238.0), vec2(21.0, 8.0), hue.of(GILT));

    let body = pen.oval(vec2(0.0, 124.0), vec2(168.0, 126.0));
    let body: Vec<Vec2> = body.iter().map(|at| vec2(at.x, at.y.max(4.0))).collect();
    pen.bold(&body, china);
    // A band of diamonds, and a gold foot.
    for k in -3..=3 {
        let x = 45.0 * k as f32;
        let y = 198.0 - 0.0026 * x * x;
        let w = 15.0 * (1.0 - 0.04 * (k * k) as f32);
        pen.cut(
            &[(x - w, y), (x, y + 17.0), (x + w, y), (x, y - 17.0)],
            hue.of(LINEN),
        );
    }
    pen.cut(
        &[(-96.0, 12.0), (96.0, 12.0), (108.0, -2.0), (-108.0, -2.0)],
        hue.of(GILT),
    );
    chimney(pen, hue, vec2(66.0, 292.0), 1.1);
    let lid = dome(vec2(0.0, 234.0), vec2(112.0, 58.0));
    pen.bold(&lid, hue.of(mix(SAPPHIRE, SKY, 0.35)));
    pen.cut(
        &[
            (-118.0, 238.0),
            (118.0, 238.0),
            (108.0, 226.0),
            (-108.0, 226.0),
        ],
        hue.of(GILT),
    );
    pen.bold(&pen.oval(vec2(0.0, 304.0), vec2(22.0, 20.0)), hue.of(GILT));

    door(pen, hue, vec2(-8.0, 12.0), vec2(66.0, 104.0), RUBY);
    window(pen, hue, vec2(-94.0, 118.0), 23.0, GILT);
    window(pen, hue, vec2(84.0, 118.0), 23.0, GILT);
}

/// A cup turned over, with a door where its rim is chipped.
pub fn teacup(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    let ear = curve(vec2(56.0, 104.0), vec2(128.0, 92.0), vec2(68.0, 34.0), 8);
    pen.rope(&ear, |_| 16.0, hue.of(colour));
    pen.bold(
        &[
            vec2(-80.0, 0.0),
            vec2(80.0, 0.0),
            vec2(76.0, 50.0),
            vec2(60.0, 100.0),
            vec2(38.0, 124.0),
            vec2(-38.0, 124.0),
            vec2(-60.0, 100.0),
            vec2(-76.0, 50.0),
        ],
        hue.of(colour),
    );
    pen.cut(
        &[(-40.0, 122.0), (40.0, 122.0), (36.0, 136.0), (-36.0, 136.0)],
        hue.of(GILT),
    );
    pen.cut(
        &[(-82.0, 12.0), (82.0, 12.0), (84.0, -2.0), (-84.0, -2.0)],
        hue.of(GILT),
    );
    door(pen, hue, vec2(-16.0, 0.0), vec2(46.0, 72.0), TEAL);
    window(pen, hue, vec2(36.0, 78.0), 14.0, GILT);
}

pub fn boot(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    let hide = hue.of(colour);
    chimney(pen, hue, vec2(-74.0, 330.0), 1.3);
    // A thatched roof in the top of it.
    let straw = hue.of(GILT);
    pen.solid(
        &[vec2(-122.0, 296.0), vec2(66.0, 306.0), vec2(-24.0, 400.0)],
        straw,
    );
    for k in 0..6 {
        let x = -104.0 + 30.0 * k as f32;
        pen.cut(&[(x, 300.0), (x + 26.0, 301.0), (x + 12.0, 280.0)], straw);
    }
    // The foot, then the leg of it.
    let toe = [
        vec2(-20.0, 20.0),
        vec2(218.0, 20.0),
        vec2(238.0, 52.0),
        vec2(226.0, 96.0),
        vec2(186.0, 124.0),
        vec2(120.0, 134.0),
        vec2(40.0, 176.0),
        vec2(-20.0, 150.0),
    ];
    pen.bold(&toe, hide);
    pen.bold(
        &[
            vec2(-106.0, 20.0),
            vec2(36.0, 20.0),
            vec2(58.0, 150.0),
            vec2(52.0, 290.0),
            vec2(-112.0, 282.0),
            vec2(-98.0, 150.0),
        ],
        hide,
    );
    let cap = curve(vec2(150.0, 24.0), vec2(132.0, 90.0), vec2(168.0, 128.0), 6);
    pen.ribbon(&cap, |_| 4.0, hue.of(mix(colour, GOLD, 0.5)));
    pen.cut(
        &[
            (-118.0, 292.0),
            (58.0, 300.0),
            (57.0, 274.0),
            (-116.0, 266.0),
        ],
        hue.of(PAPER),
    );
    for k in 0..4 {
        let (x, y) = (60.0 - 6.0 * (k % 2) as f32, 158.0 + 30.0 * k as f32);
        pen.rope(
            &[vec2(x - 46.0, y - 4.0), vec2(x + 2.0, y + 10.0)],
            |_| 8.0,
            hue.of(PAPER),
        );
        pen.ball(vec2(x - 48.0, y - 5.0), vec2(6.0, 6.0), hue.of(GILT));
    }
    // A patch, sewn on by somebody who was in a hurry.
    pen.cut(
        &[(78.0, 54.0), (122.0, 62.0), (116.0, 102.0), (72.0, 92.0)],
        hue.of(TEAL),
    );
    for (x, y) in [(84.0, 52.0), (106.0, 57.0), (88.0, 98.0), (106.0, 102.0)] {
        pen.line(&[(x, y - 6.0), (x + 2.0, y + 7.0)], 2.4, hue.of(PAPER));
    }
    pen.cut(
        &[(-112.0, 22.0), (240.0, 22.0), (240.0, 2.0), (-112.0, 2.0)],
        hue.of(DARK_WOOD),
    );
    pen.cut(
        &[(-112.0, 20.0), (-28.0, 20.0), (-36.0, -4.0), (-108.0, -4.0)],
        hue.of(DARK_WOOD),
    );
    door(pen, hue, vec2(-38.0, 14.0), vec2(62.0, 98.0), EMERALD);
    window(pen, hue, vec2(-62.0, 180.0), 22.0, GILT);
    window(pen, hue, vec2(-28.0, 240.0), 16.0, GILT);
    window(pen, hue, vec2(190.0, 74.0), 16.0, GILT);
}

/// Somebody lost a wellington, and somebody else found it.
pub fn wellington(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    let rubber = hue.of(colour);
    pen.bold(
        &[
            vec2(-10.0, 10.0),
            vec2(108.0, 10.0),
            vec2(118.0, 34.0),
            vec2(100.0, 62.0),
            vec2(40.0, 84.0),
            vec2(-10.0, 84.0),
        ],
        rubber,
    );
    pen.bold(
        &[
            vec2(-56.0, 10.0),
            vec2(22.0, 10.0),
            vec2(32.0, 84.0),
            vec2(34.0, 176.0),
            vec2(-60.0, 176.0),
        ],
        rubber,
    );
    pen.cut(
        &[(-64.0, 182.0), (38.0, 182.0), (37.0, 162.0), (-63.0, 162.0)],
        hue.of(PAPER),
    );
    pen.cut(
        &[(-58.0, 14.0), (118.0, 14.0), (114.0, -2.0), (-58.0, -2.0)],
        hue.of(PAPER),
    );
    door(pen, hue, vec2(-16.0, 4.0), vec2(42.0, 68.0), GILT);
    window(pen, hue, vec2(-12.0, 122.0), 16.0, PAPER);
}

pub fn pumpkin(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    // From the outside in, so that the middle rib is in front.
    for (x, wide, high) in [(104.0, 66.0, 90.0), (58.0, 70.0, 104.0), (0.0, 74.0, 112.0)] {
        let ways: &[f32] = if x == 0.0 { &[1.0] } else { &[-1.0, 1.0] };
        for way in ways {
            pen.bold(
                &pen.oval(vec2(x * way, 104.0), vec2(wide, high)),
                hue.of(colour),
            );
        }
    }
    let stem = curve(vec2(0.0, 202.0), vec2(-4.0, 246.0), vec2(40.0, 264.0), 7);
    pen.rope(&stem, |t| 34.0 - 14.0 * t, hue.of(MOSS));
    for (x, y) in [(-60.0, 214.0), (54.0, 216.0), (-22.0, 198.0)] {
        leaf(
            pen,
            hue,
            vec2(0.0, 208.0),
            vec2(x * 1.5, y - 10.0),
            20.0,
            LEAF,
        );
    }
    door(pen, hue, vec2(0.0, 0.0), vec2(58.0, 90.0), VIOLET);
    window(pen, hue, vec2(-74.0, 118.0), 20.0, MOSS);
    window(pen, hue, vec2(74.0, 118.0), 20.0, MOSS);
}

/// A toadstool. `tall` is how high its cap sits, and `wide` how far it spreads.
pub fn toadstool(pen: &mut Pen, hue: &mut Hue, tall: f32, wide: f32, cap: Color, paint: Color) {
    let foot = wide * 0.44;
    pen.bold(
        &[
            vec2(-foot, 0.0),
            vec2(foot, 0.0),
            vec2(foot * 0.94, tall * 0.16),
            vec2(foot * 0.66, tall * 0.6),
            vec2(foot * 0.72, tall + 8.0),
            vec2(-foot * 0.72, tall + 8.0),
            vec2(-foot * 0.66, tall * 0.6),
            vec2(-foot * 0.94, tall * 0.16),
        ],
        hue.of(LINEN),
    );
    // The underside, in the shadow of the cap.
    let gills = hue.of(mix(LINEN, WINE, 0.45));
    pen.dot(vec2(0.0, tall), vec2(wide * 0.94, wide * 0.17), gills);
    for k in -4..=4 {
        let x = wide * 0.2 * k as f32;
        pen.line(
            &[(x * 0.5, tall + wide * 0.08), (x, tall - wide * 0.13)],
            2.0,
            hue.of(mix(LINEN, WINE, 0.7)),
        );
    }
    let mut top = dome(vec2(0.0, tall), vec2(wide, wide * 0.72));
    top.push(vec2(-wide * 0.8, tall - wide * 0.05));
    top.push(vec2(wide * 0.8, tall - wide * 0.05));
    pen.bold(&top, hue.of(cap));
    for (x, y, size) in [
        (-0.5, 0.26, 0.12),
        (-0.05, 0.47, 0.15),
        (0.44, 0.34, 0.11),
        (0.7, 0.11, 0.07),
        (-0.8, 0.07, 0.06),
    ] {
        let at = vec2(x * wide, tall + y * wide);
        pen.ball(at, vec2(size, size * 0.8) * wide, hue.of(LINEN));
    }
    let high = (tall * 0.52).min(92.0);
    door(pen, hue, vec2(0.0, 0.0), vec2(high * 0.62, high), paint);
    window(
        pen,
        hue,
        vec2(0.0, tall * 0.72),
        (wide * 0.1).clamp(11.0, 20.0),
        paint,
    );
}

/// A cottage small enough for a shelf in a birdcage.
fn cottage(pen: &mut Pen, hue: &mut Hue, wall: Color, roof: Color) {
    pen.bold(
        &[
            vec2(-44.0, 0.0),
            vec2(44.0, 0.0),
            vec2(44.0, 66.0),
            vec2(-44.0, 66.0),
        ],
        hue.of(wall),
    );
    chimney(pen, hue, vec2(26.0, 90.0), 0.8);
    pen.bold(
        &[vec2(-60.0, 60.0), vec2(60.0, 60.0), vec2(0.0, 118.0)],
        hue.of(roof),
    );
    door(pen, hue, vec2(-16.0, 0.0), vec2(28.0, 46.0), roof);
    window(pen, hue, vec2(22.0, 32.0), 11.0, roof);
}

pub fn birdcage(pen: &mut Pen, hue: &mut Hue) {
    let brass = hue.of(GILT);
    let (wide, wall) = (180.0, 214.0);
    for x in [-0.95, -0.52, 0.0, 0.52, 0.95] {
        let mut bar = vec![vec2(x * wide, 26.0), vec2(x * wide, wall)];
        bar.extend(
            curve(
                vec2(x * wide, wall),
                vec2(x * wide, wall + 130.0),
                vec2(0.0, wall + 168.0),
                7,
            )
            .into_iter()
            .skip(1),
        );
        pen.ribbon(&bar, |_| 7.0, mix(brass, hue.of(SOOT), 0.45));
    }
    // A shelf half way up, with a cottage at each end and a ladder.
    pen.cut(
        &[
            (-176.0, 176.0),
            (176.0, 176.0),
            (176.0, 162.0),
            (-176.0, 162.0),
        ],
        hue.of(WOOD),
    );
    pen.within(vec2(-88.0, 176.0), 0.0, Vec2::ONE, |pen| {
        cottage(pen, hue, PAPER, TEAL)
    });
    pen.within(vec2(84.0, 176.0), 0.0, vec2(0.9, 0.9), |pen| {
        cottage(pen, hue, SKY, VIOLET)
    });
    pen.within(vec2(-94.0, 34.0), 0.0, Vec2::splat(1.05), |pen| {
        cottage(pen, hue, CORAL, WINE)
    });
    pen.within(vec2(104.0, 34.0), 0.0, Vec2::splat(1.05), |pen| {
        cottage(pen, hue, GOLD, RUBY)
    });
    for x in [-9.0, 17.0] {
        pen.line(&[(x, 34.0), (x + 8.0, 190.0)], 5.0, hue.of(WOOD));
    }
    for k in 0..7 {
        let y = 48.0 + 20.0 * k as f32;
        pen.line(
            &[(-8.0 + y * 0.05, y), (18.0 + y * 0.05, y)],
            4.0,
            hue.of(WOOD),
        );
    }
    // The bars in front are fewer, and the door of the cage has been left open for years.
    for x in [-1.0, 1.0] {
        let mut bar = vec![vec2(x * wide, 26.0), vec2(x * wide, wall)];
        bar.extend(
            curve(
                vec2(x * wide, wall),
                vec2(x * wide, wall + 130.0),
                vec2(0.0, wall + 168.0),
                9,
            )
            .into_iter()
            .skip(1),
        );
        pen.rope(&bar, |_| 9.0, brass);
    }
    pen.rope(&[vec2(-186.0, wall), vec2(186.0, wall)], |_| 10.0, brass);
    pen.bold(
        &[
            vec2(-194.0, 34.0),
            vec2(194.0, 34.0),
            vec2(180.0, 0.0),
            vec2(-180.0, 0.0),
        ],
        brass,
    );
    pen.bold(&pen.oval(vec2(0.0, wall + 172.0), vec2(20.0, 18.0)), brass);
    let ring: Vec<Vec2> = pen.oval(vec2(0.0, wall + 210.0), vec2(20.0, 22.0));
    let ring: Vec<Vec2> = ring.iter().chain([&ring[0]]).copied().collect();
    pen.rope(&ring, |_| 7.0, brass);
}

pub fn watering_can(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    let tin = hue.of(colour);
    let handle = curve(
        vec2(-96.0, 210.0),
        vec2(-40.0, 392.0),
        vec2(92.0, 236.0),
        10,
    );
    pen.rope(&handle, |_| 20.0, tin);
    let back = curve(
        vec2(-116.0, 180.0),
        vec2(-214.0, 150.0),
        vec2(-116.0, 60.0),
        9,
    );
    pen.rope(&back, |_| 20.0, tin);
    let spout = [vec2(104.0, 50.0), vec2(244.0, 244.0)];
    pen.rope(&spout, |t| 50.0 - 24.0 * t, tin);
    pen.rope(&[vec2(112.0, 190.0), vec2(190.0, 176.0)], |_| 9.0, tin);
    // The rose, which is a window for whoever keeps watch.
    pen.within(vec2(256.0, 262.0), -0.85, Vec2::ONE, |pen| {
        pen.bold(
            &[
                vec2(-15.0, -22.0),
                vec2(15.0, -22.0),
                vec2(46.0, 18.0),
                vec2(-46.0, 18.0),
            ],
            hue.of(GILT),
        );
        pen.ball(vec2(0.0, 20.0), vec2(47.0, 15.0), hue.of(GILT));
        for (x, y) in [
            (-26.0, 20.0),
            (-9.0, 25.0),
            (9.0, 25.0),
            (26.0, 20.0),
            (0.0, 15.0),
            (-17.0, 14.0),
            (17.0, 14.0),
        ] {
            pen.dot(vec2(x, y), vec2(4.0, 3.0), hue.of(SOOT));
        }
    });
    pen.bold(
        &[
            vec2(-128.0, 8.0),
            vec2(0.0, -6.0),
            vec2(128.0, 8.0),
            vec2(114.0, 216.0),
            vec2(0.0, 228.0),
            vec2(-114.0, 216.0),
        ],
        tin,
    );
    for y in [30.0, 196.0] {
        let wide = 127.0 - y * 0.065;
        let hoop = curve(vec2(-wide, y), vec2(0.0, y - 20.0), vec2(wide, y), 8);
        pen.rope(&hoop, |_| 11.0, hue.of(GILT));
    }
    let lid = curve(vec2(-10.0, 224.0), vec2(50.0, 290.0), vec2(112.0, 218.0), 8);
    pen.bold(&lid, tin);
    door(pen, hue, vec2(-20.0, 2.0), vec2(64.0, 104.0), CORAL);
    window(pen, hue, vec2(-76.0, 138.0), 20.0, GILT);
    window(pen, hue, vec2(52.0, 126.0), 26.0, GILT);
}

/// A pot turned over, with its hole for a chimney.
pub fn flowerpot(pen: &mut Pen, hue: &mut Hue, colour: Color, paint: Color) {
    let clay = hue.of(colour);
    chimney(pen, hue, vec2(4.0, 140.0), 0.9);
    pen.bold(
        &[
            vec2(-72.0, 34.0),
            vec2(72.0, 34.0),
            vec2(50.0, 146.0),
            vec2(-50.0, 146.0),
        ],
        clay,
    );
    pen.bold(
        &[
            vec2(-84.0, 0.0),
            vec2(84.0, 0.0),
            vec2(82.0, 42.0),
            vec2(-82.0, 42.0),
        ],
        clay,
    );
    door(pen, hue, vec2(-18.0, 0.0), vec2(48.0, 78.0), paint);
    window(pen, hue, vec2(30.0, 92.0), 15.0, paint);
}

/// A boat that went down years ago, leaning on its side in the mud.
pub fn rowing_boat(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    pen.within(vec2(0.0, 24.0), 0.13, Vec2::ONE, |pen| {
        let rim = |x: f32| 150.0 + 0.00042 * x * x;
        let keel = |x: f32| 0.00062 * x * x - 26.0;
        // The far side, with the benches in front of it.
        let mut inside: Vec<Vec2> = (-6..=6)
            .map(|k| vec2(48.0 * k as f32, rim(48.0 * k as f32) + 18.0))
            .collect();
        inside.push(vec2(250.0, 120.0));
        inside.push(vec2(-250.0, 120.0));
        pen.flat(&inside, hue.of(mix(DARK_WOOD, SOOT, 0.35)));
        // Three planks, each overlapping the one below.
        for (plank, paint) in [(0, colour), (1, PAPER), (2, colour)] {
            let edge = |x: f32, share: f32| {
                let x = x * (0.74 + 0.26 * share);
                vec2(x, keel(x) + (rim(x) - keel(x)) * share)
            };
            let (low, high) = (plank as f32 / 3.0, (plank + 1) as f32 / 3.0);
            let tones = pen.lamp.tones(hue.of(paint));
            for k in -6..6 {
                let (a, b) = (52.0 * k as f32, 52.0 * (k + 1) as f32);
                let shade = match k {
                    ..-3 => tones.light,
                    -3..1 => tones.base,
                    1..4 => mix(tones.base, tones.shade, 0.55),
                    _ => tones.shade,
                };
                pen.flat(
                    &[edge(a, low), edge(b, low), edge(b, high), edge(a, high)],
                    shade,
                );
            }
            let seam: Vec<Vec2> = (-6..=6).map(|k| edge(52.0 * k as f32, low)).collect();
            pen.ribbon(&seam, |_| 4.0, tones.deep);
        }
        let gunwale: Vec<Vec2> = (-6..=6)
            .map(|k| vec2(52.0 * k as f32, rim(52.0 * k as f32)))
            .collect();
        pen.rope(&gunwale, |_| 17.0, hue.of(WOOD));
        window(pen, hue, vec2(-140.0, 84.0), 22.0, GILT);
        window(pen, hue, vec2(110.0, 80.0), 22.0, GILT);
        window(pen, hue, vec2(196.0, 104.0), 15.0, GILT);
        door(pen, hue, vec2(-20.0, -16.0), vec2(64.0, 104.0), GOLD);
    });
    // An oar, with somebody's washing on it.
    pen.rope(
        &[vec2(-226.0, 0.0), vec2(-150.0, 380.0)],
        |_| 11.0,
        hue.of(WOOD),
    );
    pen.within(vec2(-146.0, 398.0), -0.2, Vec2::ONE, |pen| {
        pen.bold(
            &[
                vec2(-9.0, -40.0),
                vec2(9.0, -40.0),
                vec2(20.0, 6.0),
                vec2(16.0, 62.0),
                vec2(-16.0, 62.0),
                vec2(-20.0, 6.0),
            ],
            hue.of(PAPER),
        );
        pen.cut(
            &[(-19.0, 30.0), (19.0, 30.0), (17.0, 48.0), (-17.0, 48.0)],
            hue.of(RUBY),
        );
    });
}

/// A conch, for a neighbour with expensive tastes.
pub fn shell(pen: &mut Pen, hue: &mut Hue, colour: Color) {
    let pearl = hue.of(colour);
    for (y, wide, high) in [
        (150.0, 14.0, 26.0),
        (122.0, 32.0, 24.0),
        (88.0, 54.0, 32.0),
        (40.0, 82.0, 44.0),
    ] {
        pen.within(vec2(y * 0.24 - 10.0, y), 0.2, Vec2::ONE, |pen| {
            let whorl: Vec<Vec2> = pen
                .oval(Vec2::ZERO, vec2(wide, high))
                .iter()
                .map(|at| vec2(at.x, at.y.max(-y)))
                .collect();
            pen.bold(&whorl, pearl);
        });
    }
    door(pen, hue, vec2(-20.0, 0.0), vec2(44.0, 66.0), WINE);
    window(pen, hue, vec2(34.0, 52.0), 13.0, LINEN);
}

/// The oldest tree in the garden. Nobody knows how many families live in it.
pub fn oak(pen: &mut Pen, hue: &mut Hue) {
    let bark = hue.of(WOOD);
    let tones = pen.lamp.tones(bark);
    // Arms, each a tapering length of wood.
    for [from, by, to] in [
        [vec2(-60.0, 380.0), vec2(-210.0, 430.0), vec2(-400.0, 610.0)],
        [vec2(60.0, 360.0), vec2(230.0, 400.0), vec2(440.0, 590.0)],
        [vec2(0.0, 420.0), vec2(20.0, 540.0), vec2(90.0, 660.0)],
    ] {
        pen.rope(&curve(from, by, to, 9), |t| 92.0 - 52.0 * t, bark);
    }
    for (x, reach) in [(-1.0, 236.0), (1.0, 244.0), (-0.45, 176.0), (0.5, 170.0)] {
        let root = curve(
            vec2(x * 90.0, 90.0),
            vec2(x * 130.0, 20.0),
            vec2(x * reach, -8.0),
            7,
        );
        pen.rope(&root, |t| 74.0 - 60.0 * t, bark);
    }
    // The trunk, in flat planes from the lit side to the dark.
    let edges: [[f32; 2]; 6] = [
        [-142.0, -106.0],
        [-84.0, -70.0],
        [-14.0, -18.0],
        [48.0, 30.0],
        [104.0, 76.0],
        [146.0, 108.0],
    ];
    let paints = [
        tones.light,
        mix(tones.light, tones.base, 0.6),
        tones.base,
        mix(tones.base, tones.shade, 0.6),
        tones.shade,
    ];
    for (pair, paint) in edges.windows(2).zip(paints) {
        let (a, b) = (pair[0], pair[1]);
        pen.flat(
            &[
                vec2(a[0], -4.0),
                vec2(b[0], -4.0),
                vec2(b[1], 200.0),
                vec2(b[1] * 1.12, 440.0),
                vec2(a[1] * 1.12, 440.0),
                vec2(a[1], 200.0),
            ],
            paint,
        );
    }
    door(pen, hue, vec2(-6.0, 0.0), vec2(84.0, 132.0), EMERALD);
    window(pen, hue, vec2(-56.0, 214.0), 21.0, GILT);
    window(pen, hue, vec2(38.0, 262.0), 25.0, GILT);
    window(pen, hue, vec2(-44.0, 330.0), 17.0, GILT);
    window(pen, hue, vec2(74.0, 166.0), 15.0, GILT);
    // A balcony under the best window.
    pen.cut(
        &[(-2.0, 226.0), (80.0, 226.0), (72.0, 212.0), (6.0, 212.0)],
        hue.of(DARK_WOOD),
    );
}

/// A great clump of oak leaves, in three planes.
pub fn clump(pen: &mut Pen, hue: &Hue, at: Vec2, radii: Vec2, colour: Color) {
    pen.bold(&pen.oval(at, radii), hue.of(colour));
}

/// An acorn cup on a pole, for a lamp post.
pub fn acorn(pen: &mut Pen, hue: &Hue) {
    pen.rope(&[vec2(0.0, 0.0), vec2(0.0, 116.0)], |_| 9.0, hue.of(WOOD));
    let glass = if hue.is_lit() { GOLD } else { hue.of(AMBER) };
    if hue.is_lit() {
        pen.dot(vec2(0.0, 128.0), vec2(40.0, 40.0), fade(GOLD, 0.25));
    }
    pen.ball(vec2(0.0, 126.0), vec2(18.0, 23.0), glass);
    pen.bold(&dome(vec2(0.0, 134.0), vec2(25.0, 19.0)), hue.of(DARK_WOOD));
    pen.rope(&[vec2(0.0, 150.0), vec2(4.0, 166.0)], |_| 6.0, hue.of(WOOD));
}

/// The curl that a vine feels its way with.
pub fn tendril(pen: &mut Pen, hue: &Hue, at: Vec2, size: f32, way: f32) {
    let curl: Vec<Vec2> = (0..=22)
        .map(|k| {
            let t = k as f32 / 22.0;
            let turn = t * 11.0;
            at + vec2(way * (turn.cos() - 1.0), turn.sin()) * size * (1.0 - t)
                + vec2(way * 60.0, 70.0) * t
        })
        .collect();
    pen.rope(&curl, |t| 9.0 - 6.0 * t, hue.of(MOSS));
}

/// The colours of a row of pumpkins.
pub const GOURDS: [Color; 3] = [PUMPKIN, hex(0xf8a82c), hex(0xdc4a30)];

/// A clothes peg, stood up as a fence post.
pub fn peg(pen: &mut Pen, hue: &Hue) {
    for x in [-11.0, 11.0] {
        pen.form(
            &limb(vec2(x, 0.0), vec2(x * 0.5, 82.0), 9.0, 10.0),
            hue.of(STEEL),
        );
    }
    pen.ball(vec2(0.0, 92.0), vec2(15.0, 15.0), hue.of(STEEL));
}
