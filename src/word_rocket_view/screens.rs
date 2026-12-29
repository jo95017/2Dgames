//! The title, the two ends of a game, and the icon.

use macroquad::math::{Vec2, vec2};

use super::board::plate;
use super::palette::*;
use super::pen::{Mood, Spot, sticker};
use super::pictures;
use super::rocket::{self, Look};
use super::scene::shout;
use super::worlds::{self, GROUND, PLACES};
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;
use crate::word_rocket::{TRIPS, World};

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    worlds::sky(ink, 0, 0.15, time);
    worlds::planet(ink, 1, vec2(1118.0, 142.0), 92.0, time);
    worlds::planet(ink, 5, vec2(706.0, 118.0), 42.0, time + 1.0);
    worlds::planet(ink, 3, vec2(1180.0, 420.0), 44.0, time + 2.0);
    worlds::ground(ink, 0, 86.0, 0.0);

    // The rocket flies towards the Moon on a curl of smoke.
    let bob = vec2(6.0 * (time * 0.9).sin(), 10.0 * (time * 1.3).sin());
    let spot = Spot::new(vec2(792.0, 500.0) + bob, 0.88).turned(0.42 + 0.03 * (time * 0.8).sin());
    for i in (0..13).rev() {
        let age = (i as f32 + (time * 3.0).fract()) / 13.0;
        let along = spot.apply(10.0 * (i as f32 * 2.0).sin(), 90.0 + 300.0 * age);
        let size = 18.0 + 52.0 * age;
        ink.circle(along, size, fade(hex(0xdfe3f5), 0.75 * (1.0 - age)));
    }
    let look = Look::whole();
    rocket::draw(ink, spot, &look, time);

    name(ink, letters, time);
}

/// The game's name in its own letter tiles.
fn name(ink: &mut Ink, letters: &Lettering, time: f32) {
    let rows = [
        ("WORD", vec2(60.0, 74.0), 102.0),
        ("ROCKET", vec2(60.0, 208.0), 86.0),
    ];
    for (row, (word, corner, pitch)) in rows.into_iter().enumerate() {
        for (i, letter) in word.chars().enumerate() {
            // The tiles hop one after another, like a wave.
            let beat = (time * 0.45 - (row * 4 + i) as f32 * 0.045).rem_euclid(1.0);
            let hop = 16.0 * (beat * 16.0).sin().max(0.0) * f32::from(u8::from(beat < 0.2));
            let size = vec2(pitch - 10.0, pitch + 8.0);
            let at = corner + vec2(i as f32 * pitch, -hop);
            let (face, side, colour) = if row == 0 {
                (CREAM, hex(0xc9a877), OUTLINE)
            } else {
                (YELLOW, hex(0xd18f22), hex(0x8c2a3c))
            };
            plate(ink, at - 5.0, size + 10.0, 19.0, OUTLINE);
            plate(ink, at, size, 15.0, side);
            plate(ink, at, size - vec2(0.0, 9.0), 15.0, face);
            let tall = pitch * 0.62;
            let style = Style::new(tall, colour).weight(0.22).centred();
            let middle = at + vec2(size.x / 2.0, (size.y - 9.0 - tall) / 2.0);
            letters.write(ink, &letter.to_string(), middle, &style);
        }
    }
}

/// Fields of the tally on an end screen: a name and a number, one line each.
fn tally(ink: &mut Ink, letters: &Lettering, world: &World, corner: Vec2, age: f32) {
    let size = vec2(500.0, 300.0);
    plate(ink, corner - 5.0, size + 10.0, 27.0, OUTLINE);
    plate(ink, corner, size, 23.0, CREAM);
    let lines = [
        ("LAUNCHES", format!("{} / {TRIPS}", world.launches)),
        ("LETTERS FOUND", world.tally.letters.to_string()),
        ("BEST RUN", world.tally.best_run.to_string()),
        ("PERFECT WORDS", world.tally.perfect.to_string()),
    ];
    for (i, (what, number)) in lines.into_iter().enumerate() {
        if age < 0.3 + 0.2 * i as f32 {
            return;
        }
        let y = corner.y + 28.0 + 44.0 * i as f32;
        let style = Style::new(21.0, OUTLINE).weight(0.19).spread(0.05);
        letters.write(ink, what, vec2(corner.x + 30.0, y), &style);
        let right = vec2(corner.x + size.x - 30.0, y);
        letters.write(ink, &number, right, &style.right());
    }
    if age > 1.2 {
        let foot = corner + vec2(16.0, 208.0);
        plate(ink, foot, vec2(size.x - 32.0, 76.0), 16.0, NIGHT);
        let label = Style::new(23.0, SKY).weight(0.2).spread(0.08);
        letters.write(ink, "SCORE", foot + vec2(22.0, 27.0), &label);
        let number = Style::new(42.0, YELLOW).weight(0.2).spread(0.03).right();
        let right = foot + vec2(size.x - 54.0, 17.0);
        letters.write(ink, &world.score.to_string(), right, &number);
    }
}

/// Draws the three friends of the crew side by side, standing on `foot`.
fn crew(ink: &mut Ink, foot: Vec2, mood: Mood, time: f32) {
    for (i, name) in ["PIG", "BEAR", "CAT"].into_iter().enumerate() {
        let suit = [TEAL, ORANGE, PURPLE][i];
        let beat = (time * 5.0 + i as f32 * 1.1).sin();
        let awake = mood == Mood::Awake;
        let hop = if awake { 26.0 * beat.max(0.0) } else { 0.0 };
        let at = foot + vec2(122.0 * (i as f32 - 1.0), -hop);
        let breath = if awake {
            1.0
        } else {
            1.0 + 0.02 * (time * 1.6 + i as f32).sin()
        };
        let spot = Spot::new(at, 0.62).squashed(1.0, breath);
        sticker(ink, spot, 4.5, time, |pen| {
            pen.mood = mood;
            for side in [-1.0, 1.0] {
                pen.line(&[(side * 22.0, -20.0), (side * 24.0, -4.0)], 26.0, suit);
                let hand = if awake {
                    (side * 88.0, -112.0)
                } else {
                    (side * 52.0, -40.0)
                };
                pen.line(&[(side * 38.0, -74.0), hand], 22.0, suit);
                pen.oval(hand.0, hand.1, 15.0, 15.0, WHITE);
            }
            pen.blob(
                &[
                    (-40.0, -96.0),
                    (0.0, -102.0),
                    (40.0, -96.0),
                    (48.0, -50.0),
                    (38.0, -14.0),
                    (0.0, -10.0),
                    (-38.0, -14.0),
                    (-48.0, -50.0),
                ],
                suit,
            );
            pen.oval(0.0, -52.0, 13.0, 13.0, YELLOW);
            if let Some(face) = pictures::drawing(name) {
                pen.inside(0.0, -156.0, 0.86, face);
            }
        });
    }
}

/// Home, with every world watching and a party on the grass.
pub fn home(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    worlds::sky(ink, TRIPS, 0.0, age);
    for i in 1..TRIPS {
        let t = i as f32 / TRIPS as f32;
        let at = vec2(
            110.0 + 1230.0 * (t - 0.09),
            70.0 + 14.0 * (age * 1.2 + i as f32).sin(),
        );
        worlds::planet(ink, i, at, 34.0, age + i as f32);
    }
    fireworks(ink, age);
    worlds::ground(ink, TRIPS, 24.0, 0.0);
    let look = Look {
        power: 0.0,
        aboard: false,
        ..Look::whole()
    };
    rocket::draw(
        ink,
        Spot::new(vec2(1130.0, GROUND + 30.0), 0.78),
        &look,
        age,
    );
    crew(ink, vec2(806.0, GROUND + 74.0), Mood::Awake, age);
    paper(ink, age);

    shout(ink, letters, "HOME AGAIN!", vec2(304.0, 142.0), 56.0, 1.0);
    tally(ink, letters, world, vec2(54.0, 246.0), age);
}

/// Stars that open like flowers above the party.
fn fireworks(ink: &mut Ink, age: f32) {
    for i in 0..4 {
        let turn = age * 0.55 + i as f32 * 0.27;
        let (round, t) = (turn.floor() as i64, turn.fract());
        let at = vec2(
            640.0 + 520.0 * hash(41 + i as u64, round),
            150.0 + 130.0 * hash(51 + i as u64, round),
        );
        let colour = [YELLOW, PINK, SKY, ORANGE][i];
        let open = 1.0 - (1.0 - t).powi(3);
        for k in 0..12 {
            let way = Vec2::from_angle(k as f32 / 12.0 * std::f32::consts::TAU);
            let size = 11.0 * (1.0 - t);
            worlds::spark(ink, at + way * 95.0 * open, size, colour);
        }
    }
}

fn paper(ink: &mut Ink, age: f32) {
    for i in 0..60 {
        let speed = 60.0 + 70.0 * hash(61, i);
        let y = (hash(62, i) * 700.0 + age * speed) % 700.0 - 20.0;
        let x = hash(63, i) * WIDTH + 22.0 * (age * 1.5 + i as f32).sin();
        let turn = age * 4.0 + i as f32;
        let along = Vec2::from_angle(turn * 0.5) * 8.0;
        let across = along.perp() * 0.6 * turn.cos();
        let at = vec2(x, y);
        let colour = [RED, YELLOW, TEAL, PINK, SKY, ORANGE][i as usize % 6];
        ink.convex(
            &[
                at - along - across,
                at + along - across,
                at + along + across,
                at - along + across,
            ],
            colour,
        );
    }
}

/// No spare launch left: the crew camps where it got to, and sleeps under the stars.
pub fn bedtime(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let here = world.launches.min(TRIPS - 1);
    worlds::sky(ink, here, 0.0, age);
    worlds::planet(ink, here + 1, vec2(1010.0, 142.0), 74.0, age);
    worlds::ground(ink, here, 24.0, 0.0);

    sticker(
        ink,
        Spot::new(vec2(1130.0, GROUND - 40.0), 1.35),
        5.0,
        age,
        |pen| {
            if let Some(tent) = pictures::drawing("TENT") {
                tent(pen);
            }
        },
    );
    crew(ink, vec2(806.0, GROUND + 74.0), Mood::Asleep, age);
    for i in 0..3 {
        let t = (age * 0.35 + i as f32 / 3.0).fract();
        let at = vec2(890.0 + 60.0 * t + 10.0 * (t * 9.0).sin(), 350.0 - 120.0 * t);
        let clear = (t * 5.0).min(1.0) * (1.0 - t);
        let style = Style::new(16.0 + 22.0 * t, fade(WHITE, clear)).weight(0.2);
        letters.write(ink, "Z", at, &style);
    }

    shout(ink, letters, "TIME FOR BED", vec2(304.0, 76.0), 52.0, 1.0);
    let place = PLACES[here].name;
    let line = if here == 0 {
        "THERE IS ALWAYS TOMORROW".to_owned()
    } else {
        format!("YOU FLEW AS FAR AS {place}")
    };
    let style = Style::new(21.0, CREAM).weight(0.2).spread(0.06).centred();
    letters.write(ink, &line, vec2(304.0, 164.0), &style);
    tally(ink, letters, world, vec2(54.0, 226.0), age);
}

/// The rocket over the Moon, in the middle square of the picture.
pub fn icon(ink: &mut Ink) {
    worlds::sky(ink, 0, 0.3, 0.4);
    for (x, y, size) in [
        (900.0, 400.0, 28.0),
        (356.0, 420.0, 30.0),
        (600.0, 84.0, 18.0),
        (846.0, 610.0, 16.0),
    ] {
        worlds::spark(ink, vec2(x, y), size, YELLOW);
    }
    worlds::planet(ink, 1, vec2(428.0, 190.0), 112.0, 0.4);
    let spot = Spot::new(vec2(556.0, 560.0), 1.24).turned(0.5);
    rocket::draw(ink, spot, &Look::whole(), 0.4);
}
