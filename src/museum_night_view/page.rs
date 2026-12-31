//! A finished dinosaur. Its bones fly in and click together, its painted hide appears, and it
//! opens an eye, finds Bonny, and does something of its own.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};

use super::bonny::{Bonny, Doing, Mood};
use super::carve::Joint;
use super::paint::{CREAM, GOLD, INK, NIGHT, PINK, TEAL, flags, inked, rays, star};
use super::rooms::ROOMS;
use super::skeleton::{Flight, Gaze, HOME, Pose, Skeleton};
use crate::museum_night::{DINOSAURS, WIDTH};
use crate::shared::ink::{Ink, Print, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// The order that the bones come in, counted as in [`crate::museum_night::PARTS`].
const ORDER: [usize; 7] = [2, 3, 5, 4, 6, 1, 0];
const APART: f32 = 0.13;
const FLYING: f32 = 0.42;

/// Seconds until every bone is in its place, the hide is on, and it wakes and moves.
const BUILT: f32 = APART * 6.0 + FLYING;
const PAINTED: f32 = BUILT + 0.12;
const AWAKE: f32 = PAINTED + 0.35;
const MOVING: f32 = AWAKE + 0.65;
/// And how often it does its turn.
const TURN: f32 = 6.0;

const GROUND: Vec2 = vec2(664.0, 560.0);
const BONNY: Vec2 = vec2(92.0, 562.0);
const SHEET: f32 = 600.0;

/// What each of them has to say for itself.
const WORDS: [&str; 8] = [
    "MUCH OBLIGED!",
    "MIND THE TAIL.",
    "WHO SAID TURKEY?",
    "TOP MARKS!",
    "BOOM!",
    "SNAP! SNAP!",
    "HELLO DOWN THERE!",
    "ROAR! I MEAN, THANK YOU.",
];

/// Whether a bone clicked into its place between these two times.
pub fn clicks(before: f32, now: f32) -> bool {
    (0..7).any(|k| {
        let at = APART * k as f32 + FLYING;
        before < at && now >= at
    })
}

/// Whether it woke, or began its turn.
pub fn wakes(before: f32, now: f32) -> bool {
    before < AWAKE && now >= AWAKE
}

pub fn moves(before: f32, now: f32) -> bool {
    let turn = |t: f32| ((t - MOVING) / TURN).floor();
    now >= MOVING && turn(now) > turn(before).max(-1.0)
}

/// 1 between two times, with soft ends.
fn during(t: f32, from: f32, to: f32) -> f32 {
    let soft = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    soft((t - from) / 0.3) * soft((to - t) / 0.3)
}

/// How a dinosaur moves `t` seconds after it began to, and how far it is off the ground.
fn acts(hall: usize, t: f32) -> (Pose, Vec2) {
    use Joint::*;
    let mut pose: Pose = [0.0; 12];
    let mut off = Vec2::ZERO;
    let mut turn = |joint: Joint, angle: f32| pose[joint as usize] += angle;
    if t <= 0.0 {
        return (pose, off);
    }
    let ease = t.min(1.0);
    let slow = (t * 1.5).sin() * ease;
    turn(Neck, 0.025 * slow);
    turn(Tail, 0.03 * slow);
    turn(Whip, 0.05 * (t * 1.5 - 0.8).sin() * ease);
    turn(Jaw, 0.03 * (t * 1.5).sin().max(0.0));
    let beat = t % TURN;
    let on = during(beat, 0.0, 2.6);
    let quick = |speed: f32| (beat * speed).sin();
    match hall {
        1 => {
            // A bow, and a paw at the ground.
            turn(Neck, 0.13 * on * quick(4.8).max(0.0));
            turn(Skull, 0.1 * on * quick(4.8).max(0.0));
            turn(Arm, -0.2 * on * quick(12.0).max(0.0));
            turn(Jaw, 0.08 * on * quick(9.0).abs());
        }
        2 => {
            turn(Tail, 0.13 * on * quick(7.0));
            turn(Whip, 0.38 * on * (beat * 7.0 - 0.9).sin());
            turn(Neck, -0.1 * on);
        }
        3 => {
            // Up and down, and it tilts its head as a bird does.
            off.y = -44.0 * during(beat, 0.0, 1.7) * quick(7.4).abs();
            turn(Tail, -0.14 * on * quick(7.4).abs());
            turn(Skull, -0.24 * during(beat, 1.9, 3.6));
            turn(Hand, 0.3 * on * quick(14.0));
            turn(FarArm, 0.2 * on * quick(14.0));
        }
        4 => {
            // Nobody else in the museum can do this half as well.
            let up = during(beat, 0.0, 3.4);
            turn(Arm, -1.22 * up);
            turn(Hand, (-0.1 + 0.08 * quick(9.0)) * up);
            turn(Neck, -0.08 * up);
            turn(Jaw, 0.07 * up);
        }
        5 => {
            // Up goes the club, and down.
            let lift = during(beat, 0.0, 0.95);
            turn(Tail, 0.24 * lift);
            turn(Whip, 0.3 * lift);
            turn(Neck, 0.08 * lift);
            if beat > 0.95 && beat < 1.5 {
                off.y = -10.0 * (1.0 - (beat - 0.95) / 0.55) * (beat * 40.0).sin().abs();
            }
        }
        6 => {
            turn(Jaw, 0.2 * on * quick(11.0).max(0.0));
            turn(Neck, -0.09 * on);
            turn(Tail, 0.1 * on * quick(5.0));
            turn(Whip, 0.17 * on * (beat * 5.0 - 0.9).sin());
            turn(Hand, 0.24 * on * quick(9.0));
        }
        7 => {
            // All the way down, for a better look.
            let down = during(beat, 0.0, 4.2);
            turn(Neck, 0.3 * down);
            turn(Skull, -0.32 * down + 0.05 * quick(3.0) * down);
            turn(Whip, 0.24 * on * quick(8.0));
        }
        _ => {
            let roar = during(beat, 0.0, 1.5);
            turn(Neck, -0.14 * roar);
            turn(Skull, -0.1 * roar);
            turn(Jaw, (0.24 + 0.03 * quick(40.0)) * roar);
            off += vec2(quick(47.0), quick(39.0)) * 2.4 * roar;
            // Then it claps, as far as it can.
            let claps = during(beat, 2.0, 4.0);
            turn(Hand, 0.42 * claps * quick(15.0));
            turn(FarArm, -0.34 * claps * quick(15.0));
        }
    }
    (pose, off)
}

/// Where a part is, `t` seconds after the page opened. None if it has not set out.
fn flight(part: usize, t: f32) -> Option<Flight> {
    let turn = ORDER.iter().position(|&it| it == part).unwrap_or(0);
    let t = (t - APART * turn as f32) / FLYING;
    if t <= 0.0 {
        return None;
    }
    if t >= 1.0 {
        return Some(HOME);
    }
    // A little too far, and back.
    let left = (1.0 - t).powi(2) * (1.0 - 1.9 * t);
    let way = Vec2::from_angle(-PI * (0.12 + 0.76 * hash(5, part as i64 * 3)));
    let spin = if part.is_multiple_of(2) { 2.6 } else { -2.6 };
    Some(Flight {
        off: way * 760.0 * left,
        angle: spin * left,
        size: 1.0 + 0.5 * left,
    })
}

/// The wall behind, printed for each hall.
pub fn backs() -> Vec<Print> {
    ROOMS
        .iter()
        .map(|room| {
            Print::new(1.5, |ink| {
                let deep = mix(room.wall, INK, 0.45);
                ink.rect(-30.0, -30.0, 1_340.0, 780.0, deep);
                let at = vec2(640.0, 350.0);
                for (k, radius) in [610.0, 470.0, 340.0].into_iter().enumerate() {
                    ink.circle(at, radius, mix(deep, room.glow, 0.24 + 0.17 * k as f32));
                }
                // The stand, painted as the floors are.
                ink.rect(-30.0, 554.0, 1_340.0, 200.0, INK);
                ink.rect(-30.0, 558.0, 1_340.0, 48.0, room.tiles.0);
                ink.hard = true;
                for k in 0..44 {
                    let x = 30.0 * k as f32 - 10.0;
                    let up = [vec2(x, 594.0), vec2(x + 26.0, 594.0), vec2(x + 13.0, 570.0)];
                    ink.convex(&up, room.tiles.1);
                }
                ink.hard = false;
                ink.rect(-30.0, 556.0, 1_340.0, 6.0, CREAM);
            })
        })
        .collect()
}

pub struct Page<'a> {
    pub hall: usize,
    /// Seconds since the last bone was found.
    pub age: f32,
    pub time: f32,
    pub points: u32,
    pub skeleton: &'a Skeleton,
    pub back: &'a Print,
}

/// Everything that may shake.
pub fn scene(ink: &mut Ink, page: &Page) {
    let Page {
        hall,
        age,
        time,
        skeleton,
        ..
    } = *page;
    let room = &ROOMS[hall - 1];
    ink.print(page.back);
    rays(
        ink,
        vec2(640.0, 350.0),
        900.0,
        16,
        time * 0.05,
        fade(mix(room.glow, CREAM, 0.4), 0.13),
    );

    let (pose, off) = acts(hall, age - MOVING);
    // A small animal stands on a box, so as to be seen.
    let ground = if skeleton.size < 0.9 {
        let top = GROUND.y - 74.0;
        ink.rect(GROUND.x - 300.0, top, 600.0, 76.0, INK);
        ink.rect(
            GROUND.x - 296.0,
            top + 4.0,
            592.0,
            72.0,
            mix(room.tiles.0, INK, 0.3),
        );
        ink.rect(GROUND.x - 296.0, top + 4.0, 592.0, 6.0, CREAM);
        for k in 0..9 {
            star(
                ink,
                vec2(GROUND.x - 256.0 + 64.0 * k as f32, top + 42.0),
                19.0,
                8,
                0.0,
                room.tiles.1,
            );
        }
        vec2(GROUND.x, top + 4.0)
    } else {
        GROUND
    };
    let at = ground + off;
    let painted = age > PAINTED;
    skeleton.draw(
        ink,
        at,
        skeleton.size,
        &pose,
        |part| flight(part, age),
        painted,
    );
    // A spark for each bone as it clicks into its place.
    for (k, &part) in ORDER.iter().enumerate() {
        let since = age - APART * k as f32 - FLYING;
        if (0.0..0.25).contains(&since) {
            let t = since / 0.25;
            let spot = at + skeleton.middle(part) * skeleton.size;
            star(ink, spot, 90.0 * t.sqrt(), 12, 0.0, fade(CREAM, 1.0 - t));
        }
    }
    let since = age - PAINTED + 0.08;
    if (0.0..0.5).contains(&since) {
        // Painted all at once, behind a flash.
        let t = since / 0.5;
        let middle = at - vec2(0.0, 220.0 * skeleton.size);
        star(
            ink,
            middle,
            300.0 + 700.0 * t,
            20,
            t,
            fade(CREAM, 0.85 * (1.0 - t)),
        );
        star(
            ink,
            middle,
            200.0 + 500.0 * t,
            20,
            0.16 - t,
            fade(room.tiles.1, 0.8 * (1.0 - t)),
        );
    }
    let gaze = if age < AWAKE {
        Gaze::Asleep
    } else if (age - MOVING) % TURN > 4.6 && age > MOVING {
        Gaze::Glad
    } else {
        Gaze::At(BONNY - vec2(0.0, 60.0))
    };
    skeleton.draw_eye(ink, at, skeleton.size, &pose, gaze);

    let turn = (age - MOVING) % TURN;
    let roars = hall == 8 && age > MOVING && turn < 1.4;
    let (doing, mood) = if roars {
        (Doing::Falling, Mood::Shock)
    } else if age > BUILT {
        (Doing::Cheering, Mood::Glad)
    } else {
        (Doing::Waiting(0.5), Mood::Shock)
    };
    let bonny = Bonny {
        doing,
        mood,
        facing: 1.0,
        looks: at - vec2(300.0, 260.0),
        time,
        squash: 1.0,
        lit: true,
    };
    bonny.draw(ink, BONNY, 1.9);
    flags(ink, vec2(-20.0, -6.0), vec2(296.0, 4.0), 24.0, 38.0, time);
    flags(ink, vec2(984.0, 4.0), vec2(1_300.0, -6.0), 24.0, 38.0, time);
}

/// The name, the fact and what to press.
pub fn words(ink: &mut Ink, letters: &Lettering, page: &Page) {
    let dinosaur = &DINOSAURS[page.hall - 1];
    let name = dinosaur.name.to_uppercase();
    let style = Style::new(58.0, CREAM)
        .weight(0.21)
        .spread(0.05)
        .centred()
        .light();
    inked(ink, letters, &name, vec2(640.0, 26.0), &style, INK);
    if page.age > MOVING {
        let hot = Style::new(24.0, page.skeleton.hot)
            .weight(0.2)
            .spread(0.05)
            .right()
            .light();
        inked(
            ink,
            letters,
            WORDS[page.hall - 1],
            vec2(1_244.0, 100.0),
            &hot,
            INK,
        );
    }

    ink.rect(-4.0, SHEET, WIDTH + 8.0, 130.0, NIGHT);
    ink.rect(-4.0, SHEET, WIDTH + 8.0, 4.0, GOLD);
    let text = Style::new(21.0, CREAM).weight(0.18).spread(0.045).light();
    for (k, line) in letters
        .lines(&dinosaur.fact.to_uppercase(), &text, 985.0)
        .iter()
        .enumerate()
    {
        letters.write(ink, line, vec2(34.0, SHEET + 21.0 + 32.0 * k as f32), &text);
    }
    let points = Style::new(30.0, GOLD).weight(0.2).right().light();
    letters.write(
        ink,
        &format!("+{}", page.points),
        vec2(1_250.0, SHEET + 19.0),
        &points,
    );
    if page.age > 1.0 {
        let beat = 0.5 + 0.5 * (page.time * TAU * 0.8).sin();
        let at = vec2(1_092.0, SHEET + 66.0);
        ink.rect(at.x, at.y, 82.0, 30.0, mix(PINK, CREAM, 0.25 * beat));
        let key = Style::new(15.0, CREAM)
            .weight(0.2)
            .spread(0.05)
            .centred()
            .light();
        letters.write(ink, "SPACE", at + vec2(41.0, 8.0), &key);
        letters.write(
            ink,
            "GO ON",
            at + vec2(125.0, 7.0),
            &Style {
                colour: TEAL,
                size: 17.0,
                ..key
            },
        );
    }
}

/// Whether a dinosaur's turn is one that shakes the floor, just now.
pub fn thumps(hall: usize, before: f32, now: f32) -> bool {
    let at = MOVING + 0.98;
    let turn = |t: f32| ((t - at) / TURN).floor();
    hall == 5 && now > at && turn(now) > turn(before).max(-1.0)
}
