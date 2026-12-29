//! The launch pad, the flight to the next world, and the rain.

use macroquad::math::{Vec2, vec2};

use super::board;
use super::palette::*;
use super::pen::{Mood, Spot, sticker};
use super::rocket::{self, LEGS, Look};
use super::worlds::{self, GROUND, PLACES};
use super::{WordRocket, pictures};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{hash, smoothstep};
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::word_rocket::{LAUNCH_TIME, Phase, SCRUB_TIME, TRIPS};

/// Size of the rocket on its pad.
const SIZE: f32 = 0.86;

/// Where the rocket stands.
pub const PAD: Vec2 = vec2(1012.0, GROUND - 12.0);

/// Moments of a launch, in seconds: 3, 2, 1, and off.
pub const COUNT: [f32; 4] = [0.5, 0.95, 1.4, IGNITION];
pub const IGNITION: f32 = 1.85;

/// When the next world is reached.
pub const ARRIVAL: f32 = 6.7;

/// Seconds of a fade between one pad and the next.
const VEIL: f32 = 0.35;

/// Where the rocket is during a launch.
#[derive(Debug, Clone, Copy)]
pub struct Flight {
    pub spot: Spot,
    /// How far the ground has dropped away.
    pub rise: f32,
    pub power: f32,
    /// How near the next world is, from 0 to 1.
    near: f32,
}

impl Flight {
    pub fn at(since: f32) -> Self {
        let flown = (since - IGNITION).max(0.0);
        let near = smoothstep(IGNITION + 2.0, ARRIVAL, since);
        let across = smoothstep(0.2, 2.6, flown);
        let start = PAD - vec2(0.0, LEGS * SIZE);
        let end = vec2(WIDTH / 2.0, 462.0);
        let bob = 5.0 * (since * 5.0).sin() * smoothstep(0.5, 2.0, flown);
        Self {
            spot: Spot::new(
                vec2(
                    start.x + (end.x - start.x) * across,
                    start.y.min(end.y + 6.0) + bob,
                ),
                SIZE + (0.23 - SIZE) * near,
            ),
            rise: 110.0 * flown * flown,
            power: smoothstep(COUNT[1], IGNITION, since) * (1.0 - 0.5 * near),
            near,
        }
    }
}

/// How hard the picture shakes during a launch, from 0 to 1.
pub fn rumble(since: f32) -> f32 {
    smoothstep(COUNT[1], IGNITION, since) * (1.0 - smoothstep(IGNITION + 0.6, 4.2, since))
}

pub fn draw(game: &WordRocket, ink: &mut Ink, letters: &Lettering) {
    let world = &game.world;
    let (here, time) = (world.launches.min(TRIPS), game.time);
    let launching = world.phase == Phase::Launching;
    let flight = Flight::at(if launching { world.since } else { 0.0 });
    let space = smoothstep(500.0, 1700.0, flight.rise);
    // The picture follows the rocket, which moves to the middle as it climbs.
    let across = flight.spot.at.x - PAD.x;

    worlds::sky(ink, here, space, time);
    // The next world hangs in the sky, slips out of the picture at lift-off, and comes back
    // much nearer.
    let away = if launching {
        smoothstep(0.0, 0.9, world.since)
    } else {
        0.0
    };
    if away < 1.0 {
        next_world(
            ink,
            letters,
            here + 1,
            vec2(772.0, 196.0 - 330.0 * away),
            time,
        );
    }
    if space < 1.0 {
        clouds(ink, here, flight.rise, across, 1.0 - space, time);
    }
    worlds::ground(ink, here, flight.rise, across);
    if flight.near > 0.0 {
        let at = vec2(WIDTH / 2.0, -260.0 + 478.0 * flight.near);
        worlds::planet(ink, here + 1, at, 168.0, time);
    }

    if flight.rise < 700.0 {
        let foot = PAD + vec2(across, flight.rise);
        let open = if launching {
            smoothstep(0.7, 1.7, world.since)
        } else {
            0.0
        };
        let hook = 30.0 * (1.0 - game.since_part.max(0.0) / 0.4).max(0.0);
        rocket::tower(ink, foot + vec2(126.0, 12.0), open, hook, time);
        pad(ink, foot);
    }

    let mood = match world.phase {
        Phase::Scrubbed => drowsy(world.since),
        _ => Mood::Awake,
    };
    let look = Look {
        parts: game.parts,
        mood,
        // Near the ground the flame has less room.
        power: if launching {
            flight.power * (0.35 + 0.65 * smoothstep(0.0, 160.0, flight.rise))
        } else {
            0.0
        },
        aboard: true,
    };
    // Smoke rolls in front of the pad, but the rocket rises out of it.
    if flight.rise < 60.0 {
        rocket::draw(ink, flight.spot, &look, time);
        game.effects.draw_smoke(ink);
    } else {
        game.effects.draw_smoke(ink);
        rocket::draw(ink, flight.spot, &look, time);
    }

    if world.phase == Phase::Scrubbed {
        shower(ink, world.since, time);
    }
}

fn next_world(ink: &mut Ink, letters: &Lettering, place: usize, at: Vec2, time: f32) {
    let bob = vec2(0.0, 5.0 * (time * 1.1).sin());
    worlds::planet(ink, place, at + bob, 60.0, time);
    let style = Style::new(19.0, CREAM).weight(0.2).spread(0.08).centred();
    let name = PLACES[place.min(PLACES.len() - 1)].name;
    letters.write(ink, name, at + vec2(0.0, 88.0), &style);
}

/// A round table of a launch pad.
fn pad(ink: &mut Ink, at: Vec2) {
    ink.ellipse(at + vec2(0.0, 12.0), vec2(150.0, 23.0), OUTLINE);
    ink.ellipse(at + vec2(0.0, 10.0), vec2(144.0, 18.0), SLATE);
    ink.ellipse(at + vec2(0.0, 5.0), vec2(144.0, 18.0), GREY);
    ink.ellipse(at + vec2(0.0, 5.0), vec2(112.0, 12.0), GREY_SHADE);
    for i in 0..9 {
        let turn = 0.25 + i as f32 / 8.0 * (std::f32::consts::PI - 0.5);
        let light = at + vec2(turn.cos() * 134.0, 6.0 + turn.sin() * 15.0);
        ink.circle(light, 4.0, YELLOW);
    }
}

/// Wisps that hang still over the pad and rush past in a climb.
fn clouds(ink: &mut Ink, place: usize, rise: f32, across: f32, clear: f32, time: f32) {
    let tint = mix(PLACES[place].low, WHITE, 0.45);
    for i in 0..13 {
        let depth = 0.6 + 0.5 * hash(21, i);
        let up = 150.0 * i as f32 - 330.0;
        let y = -up + rise * depth;
        if !(-110.0..HEIGHT + 90.0).contains(&y) {
            continue;
        }
        let drift = time * (3.0 + 5.0 * hash(22, i));
        let x = (hash(23, i) * 1700.0 + drift + across * depth).rem_euclid(1700.0) - 210.0;
        let size = 0.55 + 0.6 * hash(24, i);
        let colour = fade(tint, clear * (0.4 + 0.2 * hash(25, i)));
        wisp(ink, vec2(x, y), size, colour);
    }
}

/// A flat cloud in one piece, so that its parts do not show through each other.
fn wisp(ink: &mut Ink, at: Vec2, size: f32, colour: macroquad::prelude::Color) {
    const PUFFS: [(f32, f32); 5] = [
        (-84.0, 26.0),
        (-40.0, 44.0),
        (14.0, 58.0),
        (62.0, 40.0),
        (96.0, 24.0),
    ];
    let tops: Vec<f32> = (0..=40)
        .map(|i| {
            let x = i as f32 * 6.0 - 120.0;
            let puffs = PUFFS.iter().map(|&(middle, round)| {
                let off = (x - middle) / round;
                round * (1.0 - off * off).max(0.0).sqrt()
            });
            at.y - size * puffs.fold(0.0, f32::max)
        })
        .collect();
    ink.skyline(at.x - 120.0 * size, 6.0 * size, &tops, |_| {
        (at.y + 1.0, colour, fade(colour, 0.6))
    });
}

/// The crew yawns once and nods off.
fn drowsy(since: f32) -> Mood {
    match since {
        s if s < 1.6 => Mood::Awake,
        s if s < 3.0 => Mood::Yawning(((s - 1.6) / 1.4 * std::f32::consts::PI).sin()),
        _ => Mood::Asleep,
    }
}

/// A sleepy cloud that drifts over the pad and rains on it.
fn shower(ink: &mut Ink, since: f32, time: f32) {
    let come = smoothstep(0.0, 1.1, since);
    let at = vec2(
        PAD.x + 420.0 * (1.0 - come),
        116.0 + 5.0 * (time * 1.4).sin(),
    );

    if since > 0.9 {
        for i in 0..38 {
            let speed = 1.5 + 0.6 * hash(31, i);
            let fall = (time * speed + hash(32, i)).fract();
            let from = vec2(at.x - 150.0 + 300.0 * hash(33, i), at.y + 20.0);
            let y = from.y + (GROUND - from.y) * fall;
            ink.line(
                vec2(from.x - 14.0 * fall, y),
                vec2(from.x - 14.0 * fall - 2.0, y + 20.0),
                4.0,
                fade(SKY, 0.85),
            );
            if fall > 0.86 {
                let wide = 60.0 * (fall - 0.8);
                ink.ellipse(
                    vec2(from.x - 14.0, GROUND + 4.0),
                    vec2(wide, wide * 0.3),
                    fade(SKY, 0.5),
                );
            }
        }
    }

    sticker(ink, Spot::new(at, 1.75), 5.0, time, |pen| {
        pen.mood = drowsy(since);
        pictures::cloud(pen, 0.0, hex(0x9aa9d2));
        pen.eye(-20.0, -26.0, 7.0);
        pen.eye(24.0, -26.0, 7.0);
        pen.smile(2.0, -14.0, 24.0);
    });
}

pub fn draw_front(game: &WordRocket, ink: &mut Ink, letters: &Lettering) {
    let world = &game.world;
    let since = world.since;
    let launching = world.phase == Phase::Launching;
    let away = if launching {
        smoothstep(0.35, 1.1, since)
    } else {
        0.0
    };

    let board = game.board(letters);
    if world.phase == Phase::Scrubbed {
        // The alphabet makes way for the news, and the rest stays.
        board.draw_beside(ink);
        rained_off(game, ink, letters);
    } else {
        board.draw(ink, away);
    }
    board.word(
        ink,
        if launching {
            smoothstep(0.7, 1.8, since)
        } else {
            0.0
        },
    );

    if away < 1.0 {
        let up = vec2(0.0, -110.0 * away);
        board::journey(ink, vec2(46.0, 40.0) + up, world.launches, game.time);
        score(ink, letters, world.score, up);
    }
    if launching {
        calls(ink, letters, world.launches + 1, since);
    }
    game.effects.draw_bits(ink);
    game.effects.draw_notes(ink, letters);

    let ending = match world.phase {
        Phase::Launching => LAUNCH_TIME - since,
        Phase::Scrubbed => SCRUB_TIME - since,
        _ if world.is_first() => VEIL,
        _ => since,
    };
    let veil = 1.0 - (ending / VEIL).clamp(0.0, 1.0);
    if veil > 0.0 {
        ink.rect(-10.0, -10.0, WIDTH + 20.0, HEIGHT + 20.0, fade(NIGHT, veil));
    }
}

fn score(ink: &mut Ink, letters: &Lettering, score: u32, up: Vec2) {
    let at = vec2(850.0, 24.0) + up;
    let style = Style::new(32.0, YELLOW).weight(0.2).spread(0.04).right();
    letters.write(ink, &score.to_string(), at, &style);
}

/// The big words of a launch: 3, 2, 1, lift-off, and hello.
fn calls(ink: &mut Ink, letters: &Lettering, place: usize, since: f32) {
    let passed = COUNT.iter().filter(|&&moment| since >= moment).count();
    if (1..=4).contains(&passed) && since < IGNITION + 1.5 {
        let began = COUNT[passed - 1];
        let (text, size) = [
            ("3", 170.0),
            ("2", 170.0),
            ("1", 170.0),
            ("LIFT OFF!", 74.0),
        ][passed - 1];
        let age = since - began;
        let size = size * (1.0 + 0.5 * (1.0 - age / 0.16).max(0.0));
        let clear = ((IGNITION + 1.5 - since) * 3.0).min(1.0);
        shout(
            ink,
            letters,
            text,
            vec2(330.0, 250.0 - size / 2.0),
            size,
            clear,
        );
    }
    if since >= ARRIVAL {
        let age = since - ARRIVAL;
        let size = 42.0 * (1.0 + 0.5 * (1.0 - age / 0.2).max(0.0));
        let name = PLACES[place.min(PLACES.len() - 1)].name;
        let text = if place == TRIPS {
            "WELCOME HOME!".to_owned()
        } else {
            format!("HELLO, {}!", name.trim_start_matches("THE "))
        };
        shout(
            ink,
            letters,
            &text,
            vec2(WIDTH / 2.0, 530.0 - size / 2.0),
            size,
            1.0,
        );
    }
}

/// Large letters with a dark edge.
pub fn shout(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, size: f32, clear: f32) {
    let face = Style::new(size, fade(YELLOW, clear))
        .weight(0.2)
        .spread(0.09)
        .centred();
    let edge = Style {
        colour: fade(OUTLINE, clear),
        ..face
    };
    for i in 0..8 {
        let way = Vec2::from_angle(i as f32 / 8.0 * std::f32::consts::TAU);
        let off = way * 0.06 + vec2(0.0, 0.025);
        letters.write(ink, text, at + off * size, &edge);
    }
    letters.write(ink, text, at, &face);
}

fn rained_off(game: &WordRocket, ink: &mut Ink, letters: &Lettering) {
    let world = &game.world;
    let first = format!("RAINED OFF. THE WORD WAS {}", world.word());
    let second = if world.is_last() {
        "TIME FOR BED"
    } else {
        "TRY AGAIN WITH A NEW WORD"
    };
    let shown = smoothstep(0.3, 0.9, world.since);
    board::message(ink, letters, &first, second, shown);
}
