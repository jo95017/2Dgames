//! The gauges beside the table, and the pictures that show what to do.

use macroquad::prelude::{Vec2, vec2};

use super::cake::heart;
use super::effects::star;
use super::foods;
use super::palette::*;
use super::plate::{Pose, plate};
use super::sketch::{Mood, Part, Pen, bar, card, corners, dot, label, pop};
use crate::clean_plate::{COURSE_TIME, Course, Kind, LANE, Phase, World};
use crate::shared::ink::{Ink, Place, fade, mix};
use crate::shared::lettering::{Lettering, Style};

const MIDDLE: f32 = (LANE.0 + LANE.1) / 2.0;

/// Edges of the cards on the left and on the right.
const LEFT: f32 = 14.0;
const RIGHT: f32 = 1062.0;
const WIDE: f32 = 204.0;

/// Seconds a course's name stays up.
const BANNER: f32 = 2.6;

pub fn draw(ink: &mut Ink, letters: &Lettering, world: &World, rise: f32) {
    score(ink, letters, world, rise);
    plates(ink, world);
    guide(ink);
    courses(ink, world);
    pile(ink, letters, world);
}

fn score(ink: &mut Ink, letters: &Lettering, world: &World, rise: f32) {
    card(ink, vec2(LEFT, 14.0), vec2(WIDE, 150.0), CREAM);
    let small = Style::new(15.0, mix(INK, CREAM, 0.25))
        .weight(0.2)
        .spread(0.08);
    letters.write(ink, "SCORE", vec2(LEFT + 16.0, 28.0), &small);
    let number = Style::new(34.0, INK).weight(0.2).centred();
    let text = world.score.to_string();
    // Six figures still fit the card.
    let fits = (WIDE - 24.0) / letters.width(&text, &number).max(WIDE - 24.0);
    let number = Style {
        size: 34.0 * fits,
        ..number
    };
    letters.write(ink, &text, vec2(LEFT + WIDE / 2.0, 54.0), &number);

    let times = world.times();
    let colour = [STEEL, LEAF, SKY, ORANGE, ROSE][(times as usize - 1).min(4)];
    let bump = 1.0 + 0.35 * (-rise * 6.0).exp();
    let at = vec2(LEFT + 36.0, 128.0);
    let round = Place::new(at).scaled(bump, bump);
    Pen::with(ink, round).figure(&[dot(0.0, 0.0, 21.0, colour)]);
    let style = Style::new(18.0 * bump, WHITE).weight(0.22).centred();
    let text = format!("X{times}");
    letters.write(ink, &text, at - vec2(0.0, 9.0 * bump), &style);

    let (from, to) = (LEFT + 72.0, LEFT + WIDE - 20.0);
    let y = 128.0;
    let along = from + (to - from) * world.towards_rise();
    let mut pen = Pen::new(ink, Vec2::ZERO);
    let line = |to: f32, colour| Part::Bar(vec2(from, -y), vec2(to, -y), 14.0, colour);
    pen.figure(&[line(to, SHADE)]);
    if world.towards_rise() > 0.0 {
        pen.parts(&[line(along, colour)]);
    }
}

fn plates(ink: &mut Ink, world: &World) {
    let most = world.skill.plates;
    card(ink, vec2(LEFT, 184.0), vec2(WIDE, 74.0), CREAM);
    let pitch = 37.0;
    for i in 0..most {
        let x = LEFT + WIDE / 2.0 + pitch * (i as f32 - (most as f32 - 1.0) / 2.0);
        let at = vec2(x, 221.0);
        if i < world.plates {
            let last = world.plates == 1;
            let shiver = if last {
                (world.time * 14.0).sin() * 1.2
            } else {
                0.0
            };
            let place = Place::new(at + vec2(shiver, 0.0)).scaled(0.27, 0.32);
            let mood = if last { Mood::Worried } else { Mood::Happy };
            plate(
                &mut Pen::with(ink, place),
                &Pose {
                    mood,
                    ..Pose::default()
                },
            );
        } else {
            ink.ellipse(at, vec2(16.0, 15.0), SHADE);
        }
    }
}

/// Always on show: these go on the plate, and those go in a bin.
fn guide(ink: &mut Ink) {
    card(ink, vec2(LEFT, 278.0), vec2(WIDE, 172.0), CREAM);
    let rows = [
        (324.0, [Kind::Broccoli, Kind::Carrot], true),
        (404.0, [Kind::Chocolate, Kind::IceCream], false),
    ];
    for (y, kinds, catch) in rows {
        for (i, kind) in kinds.into_iter().enumerate() {
            let at = vec2(LEFT + 34.0 + 46.0 * i as f32, y + 2.0);
            let mood = if catch { Mood::Happy } else { Mood::Cheeky };
            let place = Place::new(at).scaled(0.68, 0.68);
            foods::food(&mut Pen::with(ink, place), kind, mood, vec2(1.0, 0.0), 0.0);
        }
        let mut pen = Pen::new(ink, vec2(LEFT + 118.0, y));
        arrow(&mut pen, if catch { LEAF } else { SKY });
        let at = vec2(LEFT + 164.0, y);
        if catch {
            let place = Place::new(at).scaled(0.44, 0.48);
            let pose = Pose {
                mood: Mood::Joy,
                ..Pose::default()
            };
            plate(&mut Pen::with(ink, place), &pose);
        } else {
            let place = Place::new(at + vec2(0.0, 4.0)).scaled(1.35, 1.35);
            foods::bin(&mut Pen::with(ink, place), 0.8, Mood::Happy);
        }
    }
}

fn arrow(pen: &mut Pen, colour: macroquad::prelude::Color) {
    let head = [vec2(3.0, -8.0), vec2(12.0, 0.0), vec2(3.0, 8.0)];
    pen.figure_with(
        &[
            bar((-11.0, 0.0), (2.0, 0.0), 8.0, colour),
            Part::Slab(&head, 2.0, colour),
        ],
        2.8,
    );
}

/// The way through the dinner, from the bottom up to the cake.
fn courses(ink: &mut Ink, world: &World) {
    card(ink, vec2(RIGHT, 14.0), vec2(WIDE, 400.0), CREAM);
    let x = RIGHT + 78.0;
    let (bottom, top) = (384.0, 84.0);
    let step = (bottom - top) / 5.0;
    let done = match world.phase {
        Phase::Ready => 0.0,
        Phase::Serving | Phase::Lost if world.cake.is_none() => {
            world.course as u8 as f32 + (world.course_time / COURSE_TIME).min(1.0)
        }
        _ => 5.0,
    };

    for (i, course) in Course::ALL.into_iter().enumerate() {
        let look = Look::of(course);
        let foot = bottom - step * i as f32;
        let mut pen = Pen::new(ink, vec2(x, foot));
        let cloth = corners(-9.0, 6.0, 9.0, step - 6.0);
        let shown = if i as f32 <= done {
            look.hem
        } else {
            mix(look.hem, CREAM, 0.6)
        };
        pen.figure_with(&[Part::Slab(&cloth, 4.0, shown)], 3.0);
    }

    let small = Place::new(vec2(x, 72.0)).scaled(0.34, 0.34);
    let mut pen = Pen::with(ink, small);
    for (i, colour) in [PINK, MINT, SUN].into_iter().enumerate() {
        let half = 56.0 - 18.0 * i as f32;
        let y = 34.0 * i as f32;
        let tier = corners(-half, y + 8.0, half, y + 26.0);
        pen.figure_with(&[Part::Slab(&tier, 7.0, colour)], 8.0);
        pen.parts(&[bar((-half, y + 28.0), (half, y + 28.0), 12.0, WHITE)]);
    }

    let bob = (world.time * 4.0).sin() * 2.0;
    let at = vec2(x, bottom - step * done.min(4.92) + bob);
    let place = Place::new(at).scaled(0.42, 0.42);
    plate(&mut Pen::with(ink, place), &Pose::default());

    // What each course brings, beside its cloth.
    for (i, course) in Course::ALL.into_iter().enumerate() {
        let at = vec2(x + 66.0, bottom - step * (i as f32 + 0.5));
        let faint = if (i as f32) < done.max(0.1) {
            0.0
        } else {
            0.55
        };
        let place = Place::new(at).scaled(0.6, 0.6);
        let mut pen = Pen::with(ink, place).washed(CREAM, faint);
        match course.newcomer() {
            Some(kind) => foods::food(&mut pen, kind, Mood::Happy, Vec2::ZERO, 0.0),
            None if course == Course::Breakfast => {
                foods::food(&mut pen, Kind::Carrot, Mood::Happy, Vec2::ZERO, 0.0);
            }
            None => foods::mouse(&mut pen, 0.0, None),
        }
    }
}

/// What is on the plate, and what a lunchbox would give for it.
fn pile(ink: &mut Ink, letters: &Lettering, world: &World) {
    card(ink, vec2(RIGHT, 434.0), vec2(WIDE, 126.0), CREAM);
    let count = world.plate.pile.len();
    let place = Place::new(vec2(RIGHT + 62.0, 498.0)).scaled(0.82, 0.82);
    let mood = if count > 0 { Mood::Joy } else { Mood::Happy };
    let lid = if count > 0 {
        0.75 + 0.15 * (world.time * 5.0).sin()
    } else {
        0.2
    };
    foods::lunchbox(&mut Pen::with(ink, place), lid, mood);

    let number = Style::new(30.0, INK).weight(0.2).centred();
    let at = vec2(RIGHT + 154.0, 462.0);
    letters.write(ink, &count.to_string(), at, &number);
    let worth = Style::new(17.0, TEAL).weight(0.22).centred();
    let text = format!("+{}", world.pile_worth());
    letters.write(ink, &text, vec2(at.x, 512.0), &worth);
}

/// A course's name on a ribbon, with its newcomer and what to do about it.
pub fn banner(ink: &mut Ink, letters: &Lettering, world: &World) {
    let age = world.course_time;
    if age > BANNER || !matches!(world.phase, Phase::Serving | Phase::Cake) {
        return;
    }
    let slide = pop(age * 2.6) * (1.0 - ((age - BANNER + 0.3) / 0.3).clamp(0.0, 1.0));
    let y = -70.0 + 170.0 * slide;
    let (name, guest, colour) = match world.phase {
        Phase::Cake => ("THE CAKE!", None, ROSE),
        _ => match world.course {
            Course::Breakfast => ("BREAKFAST", None, DEEP),
            Course::Lunch => ("LUNCH", Some(Kind::PeaPod), TEAL),
            Course::Picnic => ("PICNIC", Some(Kind::Doughnut), TOMATO),
            Course::Party => ("PARTY", Some(Kind::Jelly), GRAPE),
            Course::Banquet => ("BANQUET", None, Look::of(Course::Banquet).hem),
        },
    };

    let mut pen = Pen::new(ink, vec2(MIDDLE, y));
    for side in [-1.0, 1.0] {
        let tail = [
            vec2(side * 210.0, -36.0),
            vec2(side * 270.0, -36.0),
            vec2(side * 250.0, -10.0),
            vec2(side * 270.0, 16.0),
            vec2(side * 210.0, 16.0),
        ];
        let (upper, lower) = ([tail[4], tail[3], tail[2]], [tail[0], tail[1], tail[2]]);
        let dark = mix(colour, INK, 0.3);
        let turned = |mut three: [Vec2; 3]| {
            if (three[1] - three[0]).perp_dot(three[2] - three[1]) < 0.0 {
                three.reverse();
            }
            three
        };
        let (upper, lower) = (turned(upper), turned(lower));
        let root = if side < 0.0 {
            corners(-250.0, -36.0, -200.0, 16.0)
        } else {
            corners(200.0, -36.0, 250.0, 16.0)
        };
        pen.figure(&[
            Part::Slab(&upper, 1.0, dark),
            Part::Slab(&lower, 1.0, dark),
            Part::Slab(&root, 1.0, dark),
        ]);
    }
    let ribbon = corners(-222.0, -26.0, 222.0, 26.0);
    pen.figure(&[Part::Slab(&ribbon, 6.0, colour)]);
    let shift = if guest.is_some() { 62.0 } else { 0.0 };
    let style = Style::new(34.0, WHITE).weight(0.21).spread(0.04).centred();
    label(
        ink,
        letters,
        name,
        vec2(MIDDLE - shift, y - 17.0),
        &style,
        3.0,
    );
    if let Some(kind) = guest {
        let at = vec2(MIDDLE + 104.0, y);
        let place = Place::new(at).scaled(0.72, 0.72);
        foods::food(
            &mut Pen::with(ink, place),
            kind,
            Mood::Happy,
            Vec2::ZERO,
            0.0,
        );
        answer(ink, at + vec2(76.0, 0.0), kind);
    }
}

/// The plate or a bin: what to do about a food.
fn answer(ink: &mut Ink, at: Vec2, kind: Kind) {
    if kind.is_treat() {
        let bins = if kind == Kind::Jelly { 2 } else { 1 };
        for i in 0..bins {
            let off = 26.0 * (i as f32 - (bins as f32 - 1.0) / 2.0);
            let place = Place::new(at + vec2(off, 3.0)).scaled(1.0, 1.0);
            foods::bin(&mut Pen::with(ink, place), 0.7, Mood::Happy);
        }
    } else {
        let place = Place::new(at).scaled(0.4, 0.42);
        plate(&mut Pen::with(ink, place), &Pose::default());
    }
}

/// A small sign beside a food, for a player who is just starting.
pub fn hint(ink: &mut Ink, at: Vec2, kind: Kind) {
    let at = at + vec2(40.0, -34.0);
    Pen::new(ink, at).figure_with(&[dot(0.0, 0.0, 17.0, CREAM)], 2.8);
    if kind.is_treat() {
        let place = Place::new(at + vec2(0.0, 2.0)).scaled(0.72, 0.72);
        foods::bin(&mut Pen::with(ink, place), 0.6, Mood::Happy);
    } else {
        let place = Place::new(at).scaled(0.95, 0.95);
        heart(&mut Pen::with(ink, place));
    }
}

/// How long the opening pictures stay up. They matter most to the youngest.
pub fn lesson_time(level: u8) -> f32 {
    if level <= 2 { 5.0 } else { 3.2 }
}

/// Three moving pictures: catch these, bin those, then fill the lunchbox.
pub fn lesson(ink: &mut Ink, world: &World) {
    let ends = lesson_time(world.skill.level);
    let time = world.time;
    if time > ends {
        return;
    }
    let size = pop(time * 2.4) * (1.0 - ((time - ends + 0.25) / 0.25).clamp(0.0, 1.0));
    if size < 0.05 {
        return;
    }
    // Each picture plays over and over.
    let beat = (time % 1.6) / 1.6;
    for (i, x) in [MIDDLE - 246.0, MIDDLE, MIDDLE + 246.0]
        .into_iter()
        .enumerate()
    {
        let mut pen = Pen::with(ink, Place::new(vec2(x, 246.0)).scaled(size, size));
        let frame = corners(-98.0, -128.0, 98.0, 128.0);
        pen.figure(&[Part::Slab(&frame, 14.0, CREAM)]);
        match i {
            0 => catching(&mut pen, beat),
            1 => shooting(&mut pen, beat),
            _ => banking(&mut pen, beat),
        }
    }
}

fn catching(pen: &mut Pen, beat: f32) {
    let caught = beat > 0.6;
    let slide = (beat / 0.6).min(1.0);
    let across = -46.0 + 46.0 * slide;
    let pile = [Kind::Carrot];
    let pose = Pose {
        mood: if caught { Mood::Joy } else { Mood::Happy },
        look: vec2(0.3, 1.0),
        pile: if caught { &pile } else { &[] },
        ..Pose::default()
    };
    plate(&mut pen.within(vec2(across, -40.0), 0.78, 0.0), &pose);
    if caught {
        heart(&mut pen.within(vec2(0.0, 50.0 + 40.0 * (beat - 0.6)), 1.6, 0.0));
    } else {
        let at = vec2(0.0, 92.0 - 105.0 * slide);
        foods::food(
            &mut pen.within(at, 0.95, 0.0),
            Kind::Carrot,
            Mood::Happy,
            vec2(0.0, -1.0),
            0.0,
        );
    }
    for (x, way) in [(-34.0, -1.0), (34.0, 1.0)] {
        let pressed = way > 0.0 && !caught;
        key(&mut pen.within(vec2(x, -112.0), 1.0, 0.0), 22.0, pressed);
        let tip = [
            vec2(way * 7.0, 0.0),
            vec2(-way * 5.0, way * 7.0),
            vec2(-way * 5.0, -way * 7.0),
        ];
        pen.within(vec2(x, if pressed { -112.0 } else { -109.0 }), 1.0, 0.0)
            .parts(&[Part::Slab(&tip, 1.5, INK)]);
    }
}

fn shooting(pen: &mut Pen, beat: f32) {
    let hit = beat > 0.5;
    let pose = Pose {
        mood: if hit { Mood::Joy } else { Mood::Happy },
        look: vec2(0.0, 1.0),
        ..Pose::default()
    };
    plate(&mut pen.within(vec2(0.0, -40.0), 0.78, 0.0), &pose);
    let target = vec2(0.0, 74.0);
    if hit {
        let t = beat - 0.5;
        let shake = 0.3 * (t * 40.0).sin() * (1.0 - t * 2.0);
        foods::bin(&mut pen.within(target, 1.7, shake), 0.0, Mood::Joy);
        for i in 0..5 {
            let way = Vec2::from_angle(i as f32 * 1.257 + 0.3) * (34.0 + 60.0 * t);
            star(&mut pen.within(target + way, 1.0, 0.0), 9.0);
        }
    } else {
        foods::food(
            &mut pen.within(target, 0.95, 0.0),
            Kind::Chocolate,
            Mood::Cheeky,
            vec2(0.0, -1.0),
            0.0,
        );
        if beat > 0.15 {
            let up = -4.0 + 64.0 * ((beat - 0.15) / 0.35);
            foods::bin(&mut pen.within(vec2(0.0, up), 1.0, 0.0), 1.0, Mood::Happy);
        }
    }
    key(
        &mut pen.within(vec2(0.0, -112.0), 1.0, 0.0),
        104.0,
        (0.08..0.3).contains(&beat),
    );
}

fn banking(pen: &mut Pen, beat: f32) {
    let full = beat > 0.55;
    let slide = (beat / 0.55).min(1.0);
    let pile = [
        Kind::Carrot,
        Kind::Broccoli,
        Kind::Carrot,
        Kind::Broccoli,
        Kind::Carrot,
        Kind::Broccoli,
        Kind::Pea,
        Kind::Carrot,
    ];
    let pose = Pose {
        mood: if full { Mood::Joy } else { Mood::Happy },
        look: vec2(0.0, 1.0),
        pile: if full { &[] } else { &pile },
        ..Pose::default()
    };
    plate(&mut pen.within(vec2(0.0, -72.0), 0.78, 0.0), &pose);
    let at = vec2(0.0, 92.0 - 62.0 * slide);
    let lid = if full { 0.0 } else { 1.0 };
    foods::lunchbox(&mut pen.within(at, 0.95, 0.0), lid, Mood::Joy);
    if full {
        for i in 0..5 {
            let way = Vec2::from_angle(0.4 + i as f32 * 0.58) * (56.0 + 50.0 * (beat - 0.55));
            star(&mut pen.within(at + way, 1.1, 0.0), 10.0);
        }
    }
}

/// A key on a keyboard, `wide` across.
fn key(pen: &mut Pen, wide: f32, pressed: bool) {
    let half = wide / 2.0;
    let cap = corners(-half, -9.0, half, 9.0);
    let lift = if pressed { 0.0 } else { 4.0 };
    pen.figure(&[Part::Slab(&cap, 5.0, STEEL)]);
    let colour = if pressed { SUN } else { WHITE };
    pen.within(vec2(0.0, lift), 1.0, 0.0)
        .parts(&[Part::Slab(&cap, 4.0, colour)]);
    if wide > 60.0 {
        let line = fade(INK, 0.8);
        pen.within(vec2(0.0, lift - 2.0), 1.0, 0.0).parts(&[
            bar((-24.0, 0.0), (24.0, 0.0), 3.5, line),
            bar((-24.0, 0.0), (-24.0, 6.0), 3.5, line),
            bar((24.0, 0.0), (24.0, 6.0), 3.5, line),
        ]);
    }
}
