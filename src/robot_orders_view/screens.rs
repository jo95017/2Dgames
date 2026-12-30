//! The title, the endings and the icon: the robot, close to.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, MINT, NIGHT, PAPER, Palette, SKY, SOOT, TEAL, WHITE, palette};
use super::robot::{Mood, Pose, bolt, robot};
use super::room::{pen, sky, star};
use super::tiles::{plate, tile};
use crate::robot_orders::{Order, ROOMS, Way, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, pressed, raised};
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

const GROUND: f32 = 540.0;

/// A floor of large tiles that runs away from us, and the planet behind it.
fn hall(ink: &mut Ink, colours: &Palette, heart: Vec2, time: f32) {
    let colours = &Palette { heart, ..*colours };
    sky(ink, colours, time);
    let far = 470.0;
    ink.rect(
        -20.0,
        far - 10.0,
        WIDTH + 40.0,
        12.0,
        mix(colours.slab, colours.sky[2], 0.5),
    );
    ink.rect(-20.0, far, WIDTH + 40.0, 280.0, colours.slab);
    let vanish = vec2(heart.x, 250.0);
    let rows = [far + 4.0, 506.0, 556.0, 626.0, 730.0];
    for (row, pair) in rows.windows(2).enumerate() {
        for column in -9..9 {
            if (row as i32 + column) % 2 != 0 {
                continue;
            }
            let edge = |column: i32, y: f32| {
                let near = heart.x + 210.0 * column as f32;
                vec2(
                    vanish.x + (near - vanish.x) * (y - vanish.y) / (730.0 - vanish.y),
                    y,
                )
            };
            let square = [
                edge(column, pair[0]),
                edge(column + 1, pair[0]),
                edge(column + 1, pair[1]),
                edge(column, pair[1]),
            ];
            ink.convex(&square, mix(colours.slab, colours.sky[3], 0.45));
        }
    }
}

/// The charger, large, on the floor.
fn pad(ink: &mut Ink, at: Vec2, size: f32, time: f32) {
    let glow = 1.0 + 0.04 * (time * 4.0).sin();
    for (radius, colour) in [
        (1.16 * glow, fade(MINT, 0.4)),
        (1.0, mix(TEAL, SOOT, 0.4)),
        (0.9, TEAL),
        (0.7, MINT),
    ] {
        ink.ellipse(at, vec2(radius, radius * 0.24) * size, colour);
    }
}

fn large(ink: &mut Ink, colours: &Palette, at: Vec2, size: f32, pose: &Pose) {
    ink.ellipse(
        at + vec2(10.0, 0.0),
        vec2(44.0, 9.0) * size,
        fade(SOOT, 0.4),
    );
    let way = if pose.way == Way::Left { -1.0 } else { 1.0 };
    robot(&mut pen(ink, colours, at, way, size), pose);
}

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    let colours = palette(1);
    hall(ink, colours, vec2(900.0, 262.0), time);

    // It works through a list of its own, and looks where the list says.
    const LIST: [(Order, Way); 6] = [
        (Order::Right, Way::Right),
        (Order::Down, Way::Down),
        (Order::Left, Way::Left),
        (Order::Down, Way::Down),
        (Order::Right, Way::Right),
        (Order::Down, Way::Down),
    ];
    let beat = (time * 1.1) as usize % (LIST.len() + 2);
    let (way, mood) = match LIST.get(beat) {
        Some(&(_, way)) => (way, Mood::Calm),
        None => (Way::Down, Mood::Glad),
    };
    pad(ink, vec2(905.0, 508.0), 236.0, time);
    let mut pose = Pose::facing(way, mood, time);
    pose.works = true;
    pose.gone = time * 40.0;
    large(ink, colours, vec2(905.0, 512.0), 3.7, &pose);
    for (k, &(order, _)) in LIST.iter().enumerate() {
        let corner = vec2(640.0 + 92.0 * k as f32, GROUND - 4.0);
        tile(ink, letters, order, corner, vec2(78.0, 64.0), k == beat);
    }

    for (text, y, colour) in [("ROBOT", 44.0, GOLD), ("ORDERS", 166.0, WHITE)] {
        let style = Style::new(100.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 500.0);
const SHEET_MIDDLE: f32 = SHEET.x + SHEET_SIZE.x / 2.0;

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(SHEET_MIDDLE, y), &style, pressed());
    }
}

/// Fully charged, with its arms in the air.
pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let colours = palette(9);
    hall(ink, colours, vec2(905.0, 262.0), age);
    pad(ink, vec2(905.0, 560.0), 250.0, age);
    let hop = 26.0 * (age * 5.0).sin().max(0.0);
    let mut pose = Pose::facing(Way::Down, Mood::Glad, age);
    pose.works = true;
    large(ink, colours, vec2(905.0, 566.0 - hop), 4.1, &pose);
    for k in 0..18_i64 {
        let chance = |i: i64| hash(44, k * 4 + i);
        let rise = (chance(0) + age * (0.09 + 0.08 * chance(1))) % 1.0;
        let at = vec2(570.0 + 690.0 * chance(2), 610.0 - 640.0 * rise);
        if k % 2 == 0 {
            star(ink, at, 12.0 + 12.0 * chance(3), GOLD);
        } else {
            let mut pen = pen(ink, colours, at, 1.0, 1.0);
            bolt(&mut pen, Vec2::ZERO, 13.0 + 8.0 * chance(3), MINT);
        }
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let batteries = format!("BATTERIES LEFT {}", world.batteries);
    let mut lines = vec![
        ("ALL ORDERS", 96.0, 46.0, CORAL),
        ("CARRIED OUT", 164.0, 46.0, CORAL),
        ("TEN ROOMS SOLVED", 246.0, 22.0, PAPER),
        ("SCORE", 310.0, 18.0, SKY),
    ];
    let shown = shown.to_string();
    lines.push((&shown, 340.0, 56.0, PAPER));
    if world.skill.tries.is_some() {
        lines.push((&batteries, 446.0, 22.0, PAPER));
    }
    sheet(ink, letters, &lines);
}

/// Asleep, with no battery left.
pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let colours = palette(5);
    hall(ink, colours, vec2(905.0, 262.0), age);
    let mut pose = Pose::facing(Way::Down, Mood::Asleep, age);
    pose.sat = 1.0;
    large(ink, colours, vec2(905.0, 580.0), 4.1, &pose);
    for k in 0..3 {
        let t = (age * 0.3 + k as f32 / 3.0).fract();
        let style = Style::new(20.0 + 28.0 * t, fade(WHITE, (1.0 - t) * 0.95)).weight(0.2);
        let place = vec2(
            1_060.0 + 90.0 * t + 8.0 * (t * 9.0).sin(),
            230.0 - 180.0 * t,
        );
        letters.write(ink, "Z", place, &style);
    }
    let rooms = format!("ROOMS {} OF {ROOMS}", world.number - 1);
    sheet(
        ink,
        letters,
        &[
            ("GOOD", 96.0, 50.0, CORAL),
            ("THINKING", 164.0, 50.0, CORAL),
            (&rooms, 254.0, 22.0, PAPER),
            ("TIME FOR A RECHARGE", 292.0, 22.0, PAPER),
            ("SCORE", 352.0, 18.0, SKY),
            (&world.score.to_string(), 382.0, 56.0, PAPER),
        ],
    );
}

/// The robot's face against its planet, large enough to know at a glance.
pub fn icon(ink: &mut Ink) {
    let colours = palette(3);
    ink.target(
        vec2(640.0, 330.0),
        &[
            (240.0, colours.sky[1]),
            (330.0, colours.sky[2]),
            (420.0, colours.sky[3]),
            (900.0, colours.sky[4]),
        ],
    );
    let floor = plate(vec2(200.0, 640.0), vec2(880.0, 200.0), 10.0);
    ink.convex(&floor, colours.slab);
    let mut pose = Pose::facing(Way::Down, Mood::Calm, 1.0);
    pose.works = true;
    robot(&mut pen(ink, colours, vec2(640.0, 742.0), 1.0, 6.1), &pose);
}
