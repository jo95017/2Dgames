//! The title, the two ends of a game, and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::actors::draw_ship;
use super::effects::shout;
use super::palette::*;
use super::scene;
use super::sprites::{BLOCK, Sprites};
use crate::moon_guard::{self, Kind, Power, WAVES};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{hash, smoothstep};
use crate::shared::stage::WIDTH;

/// Where the base stands, clear of the strip along the bottom.
const GROUND: f32 = 598.0;

pub fn title(ink: &mut Ink, sprites: &Sprites, time: f32) {
    let look = World::of(1);
    scene::sky(ink, look, time);
    scene::planet(ink, look, vec2(1010.0, 300.0), 205.0, 1, time);
    scene::moon(ink, look, GROUND, 1.0, time);
    battle(ink, sprites, look, time);
    name(ink, sprites, time);
}

/// A formation marching over the base, and a cannon that never misses.
fn battle(ink: &mut Ink, sprites: &Sprites, look: &World, time: f32) {
    const EVERY: f32 = 0.55;
    let beat = (time / EVERY) as i64;
    let phase = (time / EVERY).fract();
    let place = |beat: i64| {
        let turn = beat.rem_euclid(24);
        (if turn < 12 { turn } else { 24 - turn }) as f32
    };
    let slide = smoothstep(0.0, 0.25, phase);
    let across = 10.0 * (place(beat - 1) + (place(beat) - place(beat - 1)) * slide);

    let rows = [Kind::Eye, Kind::Wasp, Kind::Warden, Kind::Drone];
    // One of the front row is shot every few beats, and is back a little later.
    let round = beat.div_euclid(4);
    let gone = (hash(5, round) * 6.0) as i64;
    let age = (time / EVERY).rem_euclid(4.0) * EVERY;
    let spot = |row: usize, column: i64| {
        vec2(
            660.0 + across + 88.0 * column as f32,
            182.0 + 66.0 * row as f32,
        )
    };
    for (row, kind) in rows.into_iter().enumerate() {
        for column in 0..6 {
            let at = spot(row, column);
            let shot = row == 3 && column == gone;
            if shot && age > 1.0 {
                let paint = look.light(kind);
                let since = age - 1.0;
                for i in 0..16 {
                    let way = Vec2::from_angle(hash(6, i + round * 31) * 6.3);
                    let far = 90.0 * hash(7, i) + 30.0;
                    let size = 8.0 * (1.0 - since / 0.7);
                    if size > 0.0 {
                        let p = at + way * far * since.sqrt();
                        ink.rect(p.x, p.y, size, size, paint);
                    }
                }
                continue;
            }
            let sprite = sprites.invader(kind, beat.rem_euclid(2) as usize);
            sprite.draw(ink, at, BLOCK * 1.15, &look.paint(kind), 0.0);
        }
    }

    // The cannon has gone to stand under the next, and fires.
    let before = (hash(5, round - 1) * 6.0) as i64;
    let (from, to) = (spot(3, before).x, spot(3, gone).x);
    let x = from + (to - from) * smoothstep(0.0, 0.5, age);
    let foot = vec2(x, GROUND - 19.0);
    let pose = (x / 7.0) as usize % 2;
    sprites.cannon[pose].draw(ink, foot, BLOCK * 1.15, &ours(look.low), 0.0);
    if (0.62..1.0).contains(&age) {
        let t = (age - 0.62) / 0.38;
        let y = 546.0 + (spot(3, 0).y + 22.0 - 546.0) * t;
        ink.ribbon(&[vec2(x, y), vec2(x, y + 44.0)], |i| {
            [(7.0, CYAN), (1.0, BLUE)][i]
        });
        ink.rect(x - 2.0, y, 4.0, 16.0, WHITE);
    }

    let lane = (time * 90.0) % 2_600.0 - 100.0;
    if lane < WIDTH + 100.0 {
        let at = vec2(WIDTH - lane, 104.0);
        draw_ship(ink, sprites, at, Power::Double, look, time);
    }
}

/// The game's name in blocks of light.
fn name(ink: &mut Ink, sprites: &Sprites, time: f32) {
    let rows = [
        ("MOON", vec2(62.0, 66.0), 17.0, CYAN),
        ("GUARD", vec2(62.0, 212.0), 13.6, GOLD),
    ];
    for (row, (word, corner, block, colour)) in rows.into_iter().enumerate() {
        for (i, letter) in word.chars().enumerate() {
            let Some(sprite) = sprites.letter(letter) else {
                continue;
            };
            // A light runs along the letters now and then.
            let beat = (time * 0.35 - (row * 4 + i) as f32 * 0.05).rem_euclid(1.0);
            let shine = (1.0 - beat * 7.0).max(0.0);
            let at = corner + vec2(6.0 * block * i as f32, 0.0) + sprite.size * block / 2.0
                - vec2(0.0, 6.0 * shine);
            let paint = Paint {
                body: colour,
                edge: colour,
                halo: NIGHT,
                light: WHITE,
                spark: WHITE,
            };
            let shadow = Paint {
                body: mix(colour, NIGHT, 0.68),
                edge: mix(colour, NIGHT, 0.68),
                ..paint
            };
            sprite.draw(ink, at + vec2(5.0, 6.0), block, &shadow, 0.0);
            sprite.draw(ink, at, block, &paint, shine * 0.7);
        }
    }
}

/// The base is safe: the wreck smokes behind the hills, and lights go up over it.
pub fn won(
    ink: &mut Ink,
    letters: &Lettering,
    sprites: &Sprites,
    world: &moon_guard::World,
    age: f32,
) {
    let look = World::of(1);
    scene::sky(ink, look, age);
    scene::planet(ink, look, vec2(1040.0, 230.0), 170.0, 0, age);
    scene::horizon_light(ink, GOLD, 0.45);

    let hull = Paint::glowing(mix(VIOLET, NIGHT, 0.45), look.low);
    let wreck = vec2(1000.0, 494.0);
    for i in 0..7 {
        let t = (age * 0.22 + i as f32 / 7.0).fract();
        let at = wreck + vec2(-40.0 + 70.0 * t, -40.0 - 190.0 * t);
        let size = 16.0 + 30.0 * t;
        ink.rect(
            at.x - size / 2.0,
            at.y - size / 2.0,
            size,
            size,
            fade(scene::SMOKE, 0.7 * (1.0 - t)),
        );
    }
    sprites.mothership.draw(ink, wreck, 5.0, &hull, 0.0);
    scene::moon(ink, look, GROUND, 1.0, age);

    fireworks(ink, age);
    for i in 0..3 {
        let x = 392.0 + 60.0 * i as f32;
        let hop = 14.0 * (age * 4.0 + i as f32).sin().max(0.0);
        let at = vec2(x, GROUND - 16.0 - hop);
        sprites.cannon[0].draw(ink, at, BLOCK, &ours(look.low), 0.0);
    }

    let pop = smoothstep(0.0, 0.4, age);
    let middle = 480.0;
    let at = |y: f32| vec2(middle, y);
    shout(
        ink,
        letters,
        "THE MOON IS SAFE",
        at(96.0),
        48.0 * pop.max(0.1),
        GOLD,
        pop,
    );
    let second = "YOU BEAT THE MOTHERSHIP";
    shout(ink, letters, second, at(172.0), 22.0, WHITE, pop);
    result(ink, letters, world, vec2(290.0, 232.0), pop);
}

fn fireworks(ink: &mut Ink, age: f32) {
    let colours = [GOLD, CYAN, MINT, HOT, VIOLET];
    for i in 0..5i64 {
        let clock = age * 0.55 + i as f32 * 0.2;
        let (round, t) = (clock as i64, clock.fract());
        let key = round * 7 + i;
        let at = vec2(760.0 + 420.0 * hash(31, key), 90.0 + 230.0 * hash(32, key));
        let colour = colours[(hash(33, key) * 5.0) as usize % 5];
        let reach = 100.0 * (1.0 - (1.0 - t).powi(3));
        for k in 0..18 {
            let way = Vec2::from_angle(k as f32 / 18.0 * std::f32::consts::TAU);
            let far = if k % 2 == 0 { reach } else { reach * 0.6 };
            let p = at + way * far + vec2(0.0, 40.0 * t * t);
            let size = 11.0 * (1.0 - t * t);
            ink.rect(p.x, p.y, size, size, colour);
        }
    }
}

/// They got through: they march across a dark base, and the cannons will be back.
pub fn lost(
    ink: &mut Ink,
    letters: &Lettering,
    sprites: &Sprites,
    world: &moon_guard::World,
    age: f32,
) {
    let look = World::of(WAVES);
    scene::sky(ink, look, age);
    scene::planet(ink, look, vec2(1060.0, 220.0), 160.0, 1, age);
    scene::horizon_light(ink, RED, 0.35);
    scene::moon(ink, look, GROUND, 0.12, age);

    let kinds = [
        Kind::Drone,
        Kind::Wasp,
        Kind::Eye,
        Kind::Splitter,
        Kind::Warden,
    ];
    let beat = (age / 0.6) as usize;
    for i in 0..7 {
        let step = (beat as f32 * 12.0 + 190.0 * i as f32) % 1_400.0 - 60.0;
        let at = vec2(step, 560.0 + 12.0 * (i % 2) as f32);
        let kind = kinds[i % kinds.len()];
        let sprite = sprites.invader(kind, beat + i);
        sprite.draw(ink, at, BLOCK * 1.2, &look.paint(kind), 0.0);
    }

    let pop = smoothstep(0.0, 0.4, age);
    let at = |y: f32| vec2(480.0, y);
    shout(ink, letters, "THEY GOT THROUGH", at(96.0), 48.0, WHITE, pop);
    shout(
        ink,
        letters,
        "THE MOON NEEDS YOU BACK",
        at(172.0),
        22.0,
        GOLD,
        pop,
    );
    result(ink, letters, world, vec2(290.0, 232.0), pop);
}

/// The score, and how many waves were beaten.
fn result(ink: &mut Ink, letters: &Lettering, world: &moon_guard::World, corner: Vec2, clear: f32) {
    let panel = |ink: &mut Ink, grown: f32, colour: Color| {
        ink.rect(
            corner.x - grown,
            corner.y - grown,
            380.0 + grown * 2.0,
            158.0 + grown * 2.0,
            fade(colour, clear),
        );
    };
    panel(ink, 4.0, CYAN);
    panel(ink, 0.0, NIGHT);
    let label = Style::new(18.0, fade(CYAN, clear)).weight(0.2).spread(0.1);
    letters.write(ink, "SCORE", corner + vec2(26.0, 34.0), &label);
    let number = Style::new(38.0, fade(WHITE, clear)).weight(0.19).right();
    let score = world.score.to_string();
    letters.write(ink, &score, corner + vec2(354.0, 24.0), &number);

    letters.write(ink, "WAVES", corner + vec2(26.0, 104.0), &label);
    let beaten = if world.phase == moon_guard::Phase::Won {
        WAVES
    } else {
        world.wave - 1
    };
    for i in 0..WAVES {
        let colour = if i < beaten { MINT } else { fade(PALE, 0.22) };
        let x = corner.x + 354.0 - 25.0 * (WAVES - i) as f32 + 6.0;
        ink.rect(x, corner.y + 103.0, 19.0, 19.0, fade(colour, clear));
    }
}

/// An invader in front of a full moon.
pub fn icon(ink: &mut Ink, sprites: &Sprites) {
    let look = World::of(1);
    scene::sky(ink, look, 0.0);
    let moon = vec2(640.0, 360.0);
    let (lit, dark) = (hex(0xe9ecf8), hex(0xc3c9e2));
    ink.circle(moon, 326.0, fade(lit, 0.16));
    ink.circle(moon, 304.0, lit);
    for (x, y, size) in [
        (-150.0, -190.0, 46.0),
        (60.0, -236.0, 30.0),
        (190.0, -170.0, 38.0),
        (-60.0, 214.0, 50.0),
        (130.0, 196.0, 30.0),
        (-190.0, 150.0, 26.0),
    ] {
        ink.circle(moon + vec2(x, y), size, dark);
    }
    let invader = sprites.invader(Kind::Drone, 0);
    let outline = Paint {
        edge: NIGHT,
        body: NIGHT,
        light: NIGHT,
        halo: NIGHT,
        spark: NIGHT,
    };
    for i in 0..8 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
        invader.draw(ink, moon + way * 14.0, 31.0, &outline, 0.0);
    }
    invader.draw(ink, moon, 31.0, &look.paint(Kind::Drone), 0.0);
}
