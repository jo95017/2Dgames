//! The title, the endings and the icon.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::artist::{Prop, artist, bust};
use super::effects::{flower, gate};
use super::folk::{NOTING, at_ease, critic, ladybird, lettuce, stump};
use super::garden::{Work, framed};
use super::palette::{
    AMBER, CLAY, CLAY_TOO, CORAL, CREAM, GOLD, HEDGE, KERB, LIME, Nest, PAPER, PINE, PLUM, ROSE,
    RUBY, SILVER, SKY, SLATE, SOOT, TEAL, VIOLET, WHITE, pen,
};
use super::patio::Line;
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, raised};
use crate::shared::random::{hash, smoothstep};
use crate::shared::stage::WIDTH;
use crate::snail_trail::{PICTURES, World};

/// Where everybody stands, above the menu's keys and the strip for signing.
const FOOT: f32 = 606.0;

/// The title goes round: he paints, they cheer, and then he is hungry.
const ROUND: f32 = 11.0;
const PAINTED: f32 = 4.6;
const HUNGRY: f32 = 7.0;

/// What he paints there: a watch spring, which looks a good deal like him.
const SPRING: [(f32, f32); 8] = [
    (0.0, 6.0),
    (0.0, 0.0),
    (8.0, 0.0),
    (8.0, 6.0),
    (2.0, 6.0),
    (2.0, 2.0),
    (6.0, 2.0),
    (6.0, 4.0),
];

/// A wide sky with the sun in rings, and the patio below it.
fn scene(ink: &mut Ink, sun: Vec2, sky: Color, rings: &[(f32, Color)]) {
    ink.rect(0.0, 0.0, WIDTH, 720.0, sky);
    for &(radius, colour) in rings {
        ink.circle(sun, radius, colour);
    }
    // A hedge, clipped by somebody with a ruler.
    for k in 0..8 {
        let x = 172.0 * k as f32 - 40.0;
        let top = 486.0 - 22.0 * (k % 2) as f32;
        ink.rect(x, top, 172.0, 110.0, HEDGE);
        ink.rect(x, top, 172.0, 5.0, mix(HEDGE, LIME, 0.5));
        ink.convex(
            &[
                vec2(x + 90.0, top + 5.0),
                vec2(x + 172.0, top + 5.0),
                vec2(x + 172.0, top + 90.0),
                vec2(x + 128.0, top + 90.0),
            ],
            mix(HEDGE, PINE, 0.55),
        );
    }
    ink.rect(0.0, 556.0, WIDTH, 164.0, CLAY);
    ink.rect(0.0, 556.0, WIDTH, 6.0, mix(CLAY, CREAM, 0.5));
    ink.rect(0.0, 562.0, WIDTH, 9.0, fade(PLUM, 0.25));
    for k in 0..12 {
        let x = 112.0 * k as f32 - 30.0;
        let slab = |x: f32| {
            [
                vec2(x, 571.0),
                vec2(x + 56.0, 571.0),
                vec2(x + 40.0, 616.0),
                vec2(x - 24.0, 616.0),
            ]
        };
        ink.convex(&slab(x), CLAY_TOO);
    }
}

/// A shadow as hard as the sun is bright.
fn shadow(ink: &mut Ink, at: Vec2, wide: f32) {
    ink.ellipse(at + vec2(wide * 0.3, 2.0), vec2(wide, 9.0), fade(PLUM, 0.5));
}

/// As much of a line of corners as has been drawn, in steps.
fn part(corners: &[(f32, f32)], share: f32) -> Vec<Line> {
    let points: Vec<Vec2> = corners.iter().map(|&(x, y)| vec2(x, y)).collect();
    let whole: f32 = points
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum();
    let mut left = whole * share;
    let mut lines = Vec::new();
    for pair in points.windows(2) {
        let long = pair[0].distance(pair[1]);
        if left <= 0.0 {
            break;
        }
        lines.push((pair[0], pair[0].lerp(pair[1], (left / long).min(1.0))));
        left -= long;
    }
    lines
}

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    let now = time % ROUND;
    let cheer = (PAINTED..HUNGRY).contains(&now);
    let hungry = now > HUNGRY;
    scene(
        ink,
        vec2(1_010.0, 210.0),
        TEAL,
        &[
            (620.0, mix(TEAL, SKY, 0.3)),
            (490.0, mix(TEAL, SKY, 0.65)),
            (370.0, mix(SKY, CREAM, 0.35)),
            (262.0, mix(GOLD, CREAM, 0.45)),
            (176.0, mix(GOLD, CREAM, 0.1)),
        ],
    );

    // His canvas. The corners of the whole picture hold it in its place while it is drawn.
    let (middle, size) = (vec2(742.0, 262.0), vec2(360.0, 268.0));
    for side in [-1.0, 1.0] {
        ink.line(
            middle + vec2(90.0 * side, 120.0),
            vec2(middle.x + 150.0 * side, FOOT - 22.0),
            13.0,
            mix(AMBER, SOOT, 0.4),
        );
    }
    framed(ink, &[], middle, size);
    let share = smoothstep(0.2, PAINTED, now);
    let scale = 31.0;
    let at = |point: Vec2| middle + (point - vec2(4.0, 3.0)) * scale;
    for (wide, colour) in [(19.0, SLATE), (12.5, SILVER)] {
        for (a, b) in part(&SPRING, share) {
            let way = (b - a).normalize_or_zero() * wide / 2.0;
            ink.line(at(a) - way, at(b) + way, wide, colour);
        }
    }

    shadow(ink, vec2(1_090.0, FOOT), 190.0);
    let tip = part(&SPRING, share)
        .last()
        .map_or(middle, |line| at(line.1));
    let size = 1.9;
    let foot = vec2(1_078.0, FOOT);
    // His brush follows what is drawn, as far as his arm is long.
    let reach =
        (vec2(foot.x - tip.x, foot.y - tip.y) / size - vec2(36.0, 84.0)).clamp_length_max(50.0);
    let wave = (time * 7.0).sin();
    let pose = Pose {
        mood: match () {
            () if hungry => Mood::Calm,
            () if cheer => Mood::Glad,
            () => Mood::Keen,
        },
        look: if hungry {
            vec2(0.9, -1.0)
        } else {
            vec2(0.8, 0.3)
        },
        time,
        hands: if cheer {
            [vec2(116.0, 122.0 + 8.0 * wave), vec2(0.0, 118.0)]
        } else if hungry {
            [vec2(112.0, 82.0 + 5.0 * wave), vec2(12.0, 80.0)]
        } else {
            [vec2(100.0, 66.0), vec2(36.0, 84.0) + reach]
        },
    };
    let prop = match () {
        () if hungry => Prop::Fork(0.0),
        () if cheer => Prop::Brush(0.5),
        () => Prop::Brush(-1.1),
    };
    pen(ink, foot, size).within(Vec2::ZERO, 0.0, vec2(-1.0, 1.0), |pen| {
        artist(pen, &pose, prop);
    });

    for k in 0..3 {
        let (mood, look) = match () {
            () if cheer => (Mood::Glad, Vec2::ZERO),
            () if hungry => (Mood::Shock, vec2(0.9, 0.5)),
            () => (Mood::Calm, vec2(0.7, 0.8)),
        };
        let hop = if cheer {
            16.0 * (time * 8.0 + k as f32).sin().abs()
        } else {
            0.0
        };
        let at = vec2(652.0 + 104.0 * k as f32, FOOT + 4.0);
        shadow(ink, at, 52.0);
        let pose = at_ease(mood, look, time + k as f32);
        lettuce(&mut pen(ink, at - vec2(0.0, hop), 1.2), k, &pose, 0.0);
    }
    let pose = Pose {
        mood: if cheer { Mood::Glad } else { Mood::Calm },
        look: vec2(0.7, 0.7),
        time,
        hands: NOTING,
    };
    shadow(ink, vec2(520.0, FOOT), 50.0);
    critic(&mut pen(ink, vec2(520.0, FOOT + 2.0), 1.3), &pose, 0.0);

    for (text, y, colour) in [("SNAIL", 44.0, GOLD), ("TRAIL", 166.0, WHITE)] {
        let style = Style::new(100.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(480.0, 500.0);

fn results(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, PINE);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        let at = vec2(SHEET.x + SHEET_SIZE.x / 2.0, y);
        raised(ink, letters, text, at, &style, mix(PINE, SOOT, 0.7));
    }
}

/// His pictures on the wall, in two rows of five.
fn exhibition(ink: &mut Ink, works: &[Work]) {
    for (k, work) in works.iter().enumerate() {
        if k % 5 == 0 {
            // A washing line holds each row.
            let y = 40.0 + 112.0 * (k / 5) as f32;
            ink.line(vec2(525.0, y - 9.0), vec2(WIDTH, y - 9.0), 3.0, SOOT);
        }
        let at = vec2(
            606.0 + 141.0 * (k % 5) as f32,
            84.0 + 112.0 * (k / 5) as f32,
        );
        framed(ink, &work.lines, at, vec2(126.0, 94.0));
        for side in [-40.0, 40.0] {
            ink.rect(at.x + side - 4.0, at.y - 60.0, 8.0, 21.0, CREAM);
            ink.rect(at.x + side + 1.0, at.y - 60.0, 3.0, 21.0, AMBER);
        }
    }
}

/// The first night of the exhibition, which is at noon.
pub fn won(ink: &mut Ink, letters: &Lettering, works: &[Work], world: &World, age: f32) {
    scene(
        ink,
        vec2(888.0, 470.0),
        mix(AMBER, CORAL, 0.45),
        &[
            (560.0, mix(AMBER, GOLD, 0.35)),
            (420.0, mix(AMBER, GOLD, 0.75)),
            (290.0, mix(GOLD, CREAM, 0.45)),
        ],
    );
    exhibition(ink, works);

    let wave = (age * 7.0).sin();
    for (x, wide) in [(888.0, 150.0), (620.0, 46.0), (1_176.0, 42.0)] {
        shadow(ink, vec2(x, FOOT), wide);
    }
    // A flower pot for a plinth.
    let mut pot = pen(ink, vec2(888.0, FOOT), 1.0);
    pot.cut(
        &[(-112.0, 50.0), (112.0, 50.0), (92.0, 0.0), (-92.0, 0.0)],
        KERB,
    );
    pot.cut(
        &[(-122.0, 68.0), (122.0, 68.0), (118.0, 46.0), (-118.0, 46.0)],
        mix(KERB, CORAL, 0.4),
    );
    let bow = ((age * 0.9).sin() * 1.6 - 0.8).clamp(0.0, 0.8);
    let pose = Pose {
        mood: if bow > 0.2 { Mood::Calm } else { Mood::Glad },
        look: Vec2::ZERO,
        time: age,
        hands: [
            vec2(118.0, 126.0 - 50.0 * bow + 5.0 * wave),
            vec2(10.0 + 20.0 * bow, 118.0 - 36.0 * bow),
        ],
    };
    pen(ink, vec2(900.0, FOOT - 68.0), 1.22).within(Vec2::ZERO, -0.16 * bow, Vec2::ONE, |pen| {
        artist(pen, &pose, Prop::Brush(0.5));
    });

    let clap = 7.0 * (age * 15.0).sin();
    let pose = Pose {
        mood: Mood::Glad,
        look: vec2(0.6, 0.6),
        time: age,
        hands: [vec2(20.0 + clap, 66.0), vec2(10.0 - clap, 64.0)],
    };
    critic(&mut pen(ink, vec2(620.0, FOOT), 1.15), &pose, 0.0);
    // He weeps, and does not mind who sees.
    for k in 0..2 {
        let t = (age * 0.9 + 0.5 * k as f32).fract();
        let at = vec2(614.0 + 24.0 * k as f32, 506.0 + 62.0 * t);
        ink.ellipse(at, vec2(3.4, 5.4), fade(SKY, 1.0 - t * t));
    }
    let pose = Pose {
        mood: Mood::Glad,
        look: Vec2::ZERO,
        time: age,
        hands: [
            vec2(30.0, 78.0 + 6.0 * wave),
            vec2(-24.0, 78.0 - 6.0 * wave),
        ],
    };
    pen(ink, vec2(1_176.0, FOOT), 1.2).within(Vec2::ZERO, 0.0, vec2(-1.0, 1.0), |pen| {
        ladybird(pen, &pose, false);
    });
    for k in 0..3 {
        let at = vec2([716.0, 1_040.0, 1_100.0][k], FOOT + 6.0);
        if k >= world.lettuces as usize {
            stump(&mut pen(ink, at, 0.9));
            continue;
        }
        let hop = 14.0 * (age * 8.0 + k as f32).sin().abs();
        let pose = at_ease(Mood::Laugh, Vec2::ZERO, age + k as f32);
        lettuce(&mut pen(ink, at - vec2(0.0, hop), 0.9), k, &pose, 0.0);
    }

    for k in 0..16_i64 {
        let chance = |i: i64| hash(91, k * 5 + i);
        let t = (chance(0) + age * (0.32 + 0.12 * chance(1))).fract();
        let from = if k % 2 == 0 { 560.0 } else { 1_250.0 };
        let to = 800.0 + 180.0 * chance(2);
        let at = vec2(
            from + (to - from) * t,
            640.0 - 420.0 * (t * PI * 0.86).sin() * (0.7 + 0.3 * chance(3)),
        );
        let paint = [RUBY, ROSE, WHITE, VIOLET][k as usize % 4];
        flower(ink, at, 11.0 + 4.0 * chance(4), age * 3.0 + k as f32, paint);
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let saved = match world.lettuces {
        3 => "NOT ONE LETTUCE WAS HARMED",
        2 => "ONE LETTUCE WAS DELICIOUS",
        _ => "TWO LETTUCES WERE DELICIOUS",
    };
    results(
        ink,
        letters,
        &[
            ("A TRIUMPH!", 92.0, 52.0, GOLD),
            ("TEN PICTURES, ALL HUNG", 176.0, 20.0, PAPER),
            (saved, 210.0, 17.0, PAPER),
            ("SCORE", 268.0, 18.0, LIME),
            (&shown.to_string(), 298.0, 60.0, WHITE),
            ("THE BEETLE WRITES:", 398.0, 15.0, LIME),
            ("I LAUGHED. I WEPT. I SLID.", 428.0, 18.0, WHITE),
            ("SIX STARS OUT OF FIVE", 462.0, 18.0, GOLD),
        ],
    );
    gate(ink, 1.0 - age / 0.45);
}

/// No lettuce is left, and the artist has eaten too much to go on.
pub fn lost(ink: &mut Ink, letters: &Lettering, works: &[Work], world: &World, age: f32) {
    scene(
        ink,
        vec2(900.0, 440.0),
        mix(VIOLET, PLUM, 0.35),
        &[
            (580.0, mix(VIOLET, ROSE, 0.45)),
            (440.0, mix(ROSE, CORAL, 0.5)),
            (310.0, mix(CORAL, AMBER, 0.6)),
            (200.0, mix(AMBER, GOLD, 0.8)),
        ],
    );
    exhibition(ink, works);

    // He can neither paint nor get up.
    shadow(ink, vec2(880.0, FOOT), 150.0);
    let burps = age % 4.2 > 3.6;
    let sigh = 3.0 * (age * 1.5).sin();
    let pose = Pose {
        mood: if burps { Mood::Shock } else { Mood::Calm },
        look: vec2(0.1, -0.6),
        time: age,
        hands: [
            vec2(106.0, 58.0 + sigh),
            vec2(62.0, if burps { 112.0 } else { 62.0 + sigh }),
        ],
    };
    pen(ink, vec2(880.0, FOOT), 1.5).within(Vec2::ZERO, 0.02 * sigh, Vec2::ONE, |pen| {
        artist(pen, &pose, Prop::Stuffed);
    });

    for (k, x) in [1_068.0, 1_142.0, 1_216.0].into_iter().enumerate() {
        shadow(ink, vec2(x, FOOT), 22.0);
        stump(&mut pen(ink, vec2(x, FOOT), 1.3 + 0.1 * (k % 2) as f32));
    }
    shadow(ink, vec2(612.0, FOOT), 46.0);
    let pose = Pose {
        mood: Mood::Calm,
        look: vec2(0.7, 0.2),
        time: age,
        hands: NOTING,
    };
    critic(&mut pen(ink, vec2(612.0, FOOT), 1.2), &pose, 0.0);

    let hung = match works.len() {
        0 => "NOTHING ON THE WALL YET".to_owned(),
        1 => "1 PICTURE ON THE WALL".to_owned(),
        count => format!("{count} OF {PICTURES} PICTURES ON THE WALL"),
    };
    results(
        ink,
        letters,
        &[
            ("NO MORE", 88.0, 46.0, CORAL),
            ("LETTUCE", 150.0, 46.0, CORAL),
            (&hung, 228.0, 17.5, PAPER),
            ("SCORE", 274.0, 18.0, LIME),
            (&world.score.to_string(), 304.0, 58.0, WHITE),
            ("THE BEETLE WRITES:", 400.0, 15.0, LIME),
            ("THE SALAD WAS SUPERB.", 430.0, 18.0, WHITE),
            ("COME BACK TOMORROW", 464.0, 18.0, GOLD),
        ],
    );
    gate(ink, 1.0 - age / 0.45);
}

/// The great man himself.
pub fn icon(ink: &mut Ink) {
    ink.rect(0.0, 0.0, WIDTH, 720.0, TEAL);
    let middle = vec2(640.0, 380.0);
    for (radius, colour) in [
        (440.0, mix(TEAL, SKY, 0.5)),
        (330.0, mix(GOLD, CREAM, 0.1)),
        (250.0, mix(GOLD, CREAM, 0.6)),
    ] {
        ink.circle(middle, radius, colour);
    }
    for (wide, colour) in [(96.0, SLATE), (66.0, hex(0xcfe2f8)), (16.0, WHITE)] {
        let rise = if wide < 20.0 { 18.0 } else { 0.0 };
        ink.line(
            vec2(200.0, 664.0 - rise),
            vec2(1_080.0, 664.0 - rise),
            wide,
            colour,
        );
    }
    let pose = at_ease(Mood::Calm, vec2(0.5, 0.0), 0.2);
    bust(&mut pen(ink, vec2(628.0, 400.0), 3.9), &pose, 90.0);
}
