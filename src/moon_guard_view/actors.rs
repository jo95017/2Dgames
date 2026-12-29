//! Everything that moves: both sides, their shots, the shields and the mothership.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::MoonGuard;
use super::palette::*;
use super::scene::sky_at;
use super::sprites::{BLOCK, Sprites};
use crate::moon_guard::{
    ARRIVAL, Bomb, CELL, COLUMNS, GROUND, Invader, Kind, PODS, Phase, Power, ROWS, Shield,
};
use crate::shared::ink::{Ink, mix};
use crate::shared::random::{hash, smoothstep};

/// Seconds a part of the mothership stays white after a hit.
pub const FLASH: f32 = 0.09;

pub fn draw(game: &MoonGuard, ink: &mut Ink, sprites: &Sprites) {
    let world = &game.world;
    let look = World::of(world.wave);

    for (shield, mended) in world.shields.iter().zip(game.mended) {
        draw_shield(ink, shield, look, mended);
    }
    if let Some(ship) = &world.ship {
        draw_ship(ink, sprites, ship.at, ship.cargo, look, game.time);
    }
    if world.mothership.is_some() {
        draw_mothership(game, ink, sprites, look);
    }
    for invader in &world.invaders {
        draw_invader(game, ink, sprites, look, invader);
    }
    if let Some(capsule) = &world.capsule {
        let hidden = capsule.is_fading() && (game.time * 6.0).fract() < 0.4;
        if !hidden {
            let glow = 3.0 + 2.0 * (game.time * 6.0).sin();
            draw_power(ink, capsule.power, capsule.at, 18.0, glow);
        }
    }

    for shot in &world.shots {
        let tail = shot.at + vec2(0.0, 20.0);
        ink.ribbon(&[shot.at, tail, tail + vec2(0.0, 22.0)], |i| {
            [(6.0, CYAN), (4.0, mix(CYAN, BLUE, 0.5)), (1.0, BLUE)][i]
        });
        ink.rect(shot.at.x - 2.0, shot.at.y - 3.0, 4.0, 16.0, WHITE);
    }
    for bomb in &world.bombs {
        draw_bomb(ink, bomb, game.time);
    }
    draw_cannon(game, ink, sprites, look);
}

// --- the invaders ------------------------------------------------------------------

fn draw_invader(
    game: &MoonGuard,
    ink: &mut Ink,
    sprites: &Sprites,
    look: &World,
    invader: &Invader,
) {
    let world = &game.world;
    let mut at = game.seen(invader);
    let mut pose = game.pose;
    let mut flash = 0.0;

    if world.phase == Phase::Arriving {
        // Row by row, the lowest first.
        let late = (0.6 - invader.home.y / 700.0).max(0.0) + 0.0004 * invader.home.x;
        let t = smoothstep(late, ARRIVAL - 0.35, world.since);
        at.y -= (1.0 - t) * 560.0;
    } else if game.launched < 0.7
        && let Some(mothership) = &world.mothership
    {
        at = mothership.at.lerp(at, smoothstep(0.0, 0.7, game.launched));
    }
    if let Some(dive) = invader.dive {
        pose = (game.time * 9.0) as usize;
        if dive.warning() {
            at.x += 3.0 * (game.time * 70.0).sin();
            flash = 0.5 + 0.5 * (game.time * 30.0).sin();
        }
        mark_dive(ink, dive.target, game.time);
    }
    if at.y < -30.0 {
        return;
    }

    let paint = look.paint(invader.kind);
    let sprite = sprites.invader(invader.kind, pose);
    // They squash a little as each step lands.
    let squash = 0.10 * (1.0 - game.stepped / 0.12).clamp(0.0, 1.0);
    let block = vec2(1.0 + squash, 1.0 - squash) * BLOCK;
    sprite.draw_scaled(
        ink,
        at + vec2(0.0, squash * 14.0),
        block,
        &paint,
        flash * 0.6,
    );

    if invader.shield {
        let y = at.y + 24.0;
        let bow = [
            vec2(at.x - 31.0, y - 5.0),
            vec2(at.x - 20.0, y),
            vec2(at.x + 20.0, y),
            vec2(at.x + 31.0, y - 5.0),
        ];
        ink.stroke(&bow, 8.0, mix(CYAN, look.sky, 0.55), false);
        ink.stroke(&bow, 3.6, mix(CYAN, WHITE, 0.55), false);
    }
}

/// Arrows on the ground where a hawk will come down.
fn mark_dive(ink: &mut Ink, x: f32, time: f32) {
    let bright = if (time * 7.0).fract() < 0.6 {
        RED
    } else {
        GOLD
    };
    for i in 0..2 {
        let y = GROUND + 12.0 + 11.0 * i as f32;
        let arrow = [vec2(x - 16.0, y), vec2(x + 16.0, y), vec2(x, y + 9.0)];
        ink.convex(&arrow, bright);
    }
}

/// An enemy shot: hot, with a white heart and a dark edge that shows on any sky.
fn draw_bomb(ink: &mut Ink, bomb: &Bomb, time: f32) {
    let at = bomb.at;
    let step = (time * 16.0) as i32 % 2;
    let side = if step == 0 { 1.0 } else { -1.0 };
    let core = mix(HOT, WHITE, 0.9);
    let dark = mix(HOT, NIGHT, 0.85);
    match bomb.from {
        // An orb.
        Kind::Eye | Kind::Warden => {
            let orb = |size: f32| {
                [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]
                    .map(|way| at + Vec2::from(way) * size)
            };
            let size = 10.0 + side;
            ink.line(at - vec2(0.0, 28.0), at, 9.0, dark);
            ink.line(at - vec2(0.0, 26.0), at, 5.0, mix(HOT, NIGHT, 0.2));
            ink.convex(&orb(size + 3.0), dark);
            ink.convex(&orb(size), HOT);
            ink.rect(at.x - 3.5, at.y - 3.5, 7.0, 7.0, core);
        }
        // A bolt.
        Kind::Wasp | Kind::Hawk => {
            let points: [Vec2; 5] = std::array::from_fn(|i| {
                let off = if i.is_multiple_of(2) { side } else { -side };
                at + vec2(off * 5.5, 8.0 - 9.0 * i as f32)
            });
            for (width, colour) in [(13.0, dark), (8.5, HOT), (3.4, core)] {
                ink.stroke(&points, width, colour, false);
            }
        }
        // Three blocks in a row.
        _ => {
            for (grown, colour) in [(2.5, dark), (0.0, HOT)] {
                for i in 0..3 {
                    let size = 12.0 - 2.5 * i as f32 + grown * 2.0;
                    let y = at.y - 14.0 * i as f32;
                    ink.rect(at.x - size / 2.0, y - size / 2.0, size, size, colour);
                }
            }
            ink.rect(at.x - 3.0, at.y - 3.0, 6.0, 6.0, core);
        }
    }
}

// --- the mothership -------------------------------------------------------------------

fn draw_mothership(game: &MoonGuard, ink: &mut Ink, sprites: &Sprites, look: &World) {
    let world = &game.world;
    let Some(mothership) = &world.mothership else {
        return;
    };
    let mut at = mothership.at;
    if world.phase == Phase::Arriving {
        at.y -= 300.0 * (1.0 - smoothstep(0.0, ARRIVAL - 0.3, world.since));
    }

    // The beam behind the core lights up once it is bare.
    let bare = mothership.is_bare();
    let hull = Paint::glowing(mix(VIOLET, look.light(Kind::Hawk), 0.25), look.sky);
    sprites.mothership.draw(
        ink,
        at - vec2(0.0, 9.0),
        6.0,
        &hull,
        game.struck_hull / FLASH * 0.3,
    );

    for (i, off) in PODS.into_iter().enumerate() {
        let place = at + vec2(off, 37.0);
        let left = mothership.pods[i];
        if left == 0 {
            // A stump, with a spark now and then.
            ink.rect(
                place.x - 11.0,
                place.y - 8.0,
                22.0,
                6.0,
                mix(hull.body, NIGHT, 0.4),
            );
            if hash(7, (game.time * 8.0) as i64 + i as i64 * 91) > 0.75 {
                ink.rect(place.x - 3.0, place.y - 2.0, 6.0, 6.0, GOLD);
            }
            continue;
        }
        let health = left as f32 / world.skill.pod as f32;
        let paint = Paint::glowing(mix(RED, GOLD, health), look.sky);
        let flash = game.struck_pods[i] / FLASH;
        sprites.pod.draw(ink, place, 5.0, &paint, flash.min(1.0));
    }
    core(game, ink, at + vec2(0.0, 24.0), bare, hull);
}

fn core(game: &MoonGuard, ink: &mut Ink, at: Vec2, bare: bool, hull: Paint) {
    let Some(mothership) = &game.world.mothership else {
        return;
    };
    let steps = |radius: f32| {
        // A blocky ring of eight sides suits the hull.
        let corner = |i: usize| {
            let turn = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
            at + Vec2::from_angle(turn) * radius
        };
        std::array::from_fn::<Vec2, 8, _>(corner)
    };
    ink.convex(&steps(38.0), hull.halo);
    ink.convex(&steps(35.0), hull.edge);
    ink.convex(&steps(29.0), NIGHT);
    if !bare {
        // Shut, with a thin line of light.
        ink.convex(&steps(27.0), hull.body);
        ink.rect(at.x - 25.0, at.y - 2.0, 50.0, 4.0, mix(RED, NIGHT, 0.25));
        return;
    }
    let health = mothership.core as f32 / game.world.skill.core as f32;
    let beat = 0.5 + 0.5 * (game.time * (6.0 + 8.0 * (1.0 - health))).sin();
    let flash = (game.struck_hull / FLASH).min(1.0);
    let glow = mix(mix(RED, GOLD, health), WHITE, flash);
    ink.convex(&steps(20.0 + 7.0 * beat), mix(glow, NIGHT, 0.35));
    ink.convex(&steps(15.0 + 4.0 * beat), glow);
    ink.rect(at.x - 4.0, at.y - 12.0, 8.0, 24.0, NIGHT);
}

// --- the bonus ship and its powers -------------------------------------------------------

pub fn draw_ship(
    ink: &mut Ink,
    sprites: &Sprites,
    at: Vec2,
    cargo: Power,
    look: &World,
    time: f32,
) {
    let at = at + vec2(0.0, 2.5 * (time * 5.0).sin());
    let paint = Paint {
        edge: GOLD,
        body: mix(AMBER, NIGHT, 0.5),
        light: if (time * 6.0).fract() < 0.5 {
            WHITE
        } else {
            RED
        },
        spark: WHITE,
        halo: mix(mix(GOLD, look.sky, 0.65), NIGHT, 0.35),
    };
    sprites
        .ship
        .draw(ink, at - vec2(0.0, 4.0), BLOCK, &paint, 0.0);
    draw_power(ink, cargo, at + vec2(0.0, 12.0), 13.0, 0.0);
}

/// A power's picture on a round badge.
pub fn draw_power(ink: &mut Ink, power: Power, at: Vec2, radius: f32, glow: f32) {
    let colour = match power {
        Power::Double => CYAN,
        Power::Repair => MINT,
        Power::Slow => VIOLET,
        Power::Spare => GOLD,
    };
    if glow > 0.0 {
        ink.ring(at, radius + 3.0 + glow, 2.5, mix(colour, NIGHT, 0.2));
    }
    ink.circle(at, radius + 2.0, WHITE);
    ink.circle(at, radius, mix(colour, NIGHT, 0.62));
    let unit = radius / 18.0;
    let block = |ink: &mut Ink, x: f32, y: f32, wide: f32, tall: f32, colour: Color| {
        ink.rect(
            at.x + x * unit,
            at.y + y * unit,
            wide * unit,
            tall * unit,
            colour,
        );
    };
    match power {
        Power::Double => {
            for x in [-8.0, 3.0] {
                block(ink, x, -10.0, 5.0, 14.0, WHITE);
                block(ink, x, 5.0, 5.0, 5.0, colour);
            }
        }
        // A small shield, whole.
        Power::Repair => {
            block(ink, -8.0, -9.0, 16.0, 5.0, colour);
            block(ink, -11.0, -5.0, 22.0, 8.0, colour);
            block(ink, -11.0, 2.0, 7.0, 7.0, colour);
            block(ink, 4.0, 2.0, 7.0, 7.0, colour);
        }
        // An hourglass.
        Power::Slow => {
            let glass = |s: f32| {
                [(-8.0, -10.0 * s), (8.0, -10.0 * s), (0.0, 1.0 * s)]
                    .map(|(x, y)| at + vec2(x, y) * unit)
            };
            ink.convex(&glass(1.0), colour);
            ink.convex(&glass(-1.0), WHITE);
            block(ink, -10.0, -12.0, 20.0, 3.5, WHITE);
            block(ink, -10.0, 8.5, 20.0, 3.5, WHITE);
        }
        Power::Spare => little_cannon(ink, at, unit * 0.62, colour),
    }
}

/// The cannon as a small mark, `unit` times as big as its picture.
pub fn little_cannon(ink: &mut Ink, at: Vec2, unit: f32, colour: Color) {
    for (x, y, wide, tall) in [
        (-3.0, -18.0, 6.0, 14.0),
        (-9.0, -7.0, 18.0, 8.0),
        (-19.0, 0.0, 38.0, 14.0),
    ] {
        ink.rect(
            at.x + x * unit,
            at.y + y * unit,
            wide * unit,
            tall * unit,
            colour,
        );
    }
}

// --- the base's side -----------------------------------------------------------------------

fn draw_shield(ink: &mut Ink, shield: &Shield, look: &World, mended: f32) {
    let base = mix(MINT, look.light(Kind::Wasp), 0.12);
    let fresh = (1.0 - mended / 0.6).clamp(0.0, 1.0);
    for row in 0..ROWS {
        let y = shield.corner.y + CELL * row as f32;
        let body = mix(base, BLUE, 0.25 + 0.5 * row as f32 / ROWS as f32);
        // Blocks with nothing above them catch the light.
        let tone = |column: usize| {
            shield
                .has(column, row)
                .then(|| row == 0 || !shield.has(column, row - 1))
        };
        let mut column = 0;
        while column < COLUMNS {
            let Some(rim) = tone(column) else {
                column += 1;
                continue;
            };
            let count = (column..COLUMNS)
                .take_while(|&i| tone(i) == Some(rim))
                .count();
            let colour = if rim { mix(base, WHITE, 0.55) } else { body };
            ink.rect(
                shield.corner.x + CELL * column as f32 - 0.3,
                y - 0.3,
                CELL * count as f32 + 0.6,
                CELL + 0.6,
                mix(colour, WHITE, fresh),
            );
            column += count;
        }
    }
}

fn draw_cannon(game: &MoonGuard, ink: &mut Ink, sprites: &Sprites, look: &World) {
    let world = &game.world;
    if matches!(world.phase, Phase::Down | Phase::Over) {
        return;
    }
    let safe = world.cannon.safe;
    let at = world.cannon.place();
    if safe > 0.0 {
        // The shield round a new cannon thins as its time runs out.
        let width = 1.5 + 2.5 * safe / world.skill.safe;
        ink.ring(at + vec2(0.0, 2.0), 36.0, width, mix(CYAN, look.low, 0.25));
        if (game.time * 7.0).fract() < 0.4 {
            return;
        }
    }
    let kick = 5.0 * (1.0 - game.fired / 0.1).clamp(0.0, 1.0);
    let mut paint = ours(sky_at(look, at.y));
    if world.double > 0.0 {
        paint.edge = mix(CYAN, WHITE, 0.4);
    }
    let pose = (world.cannon.x / 7.0) as usize % 2;
    let block = vec2(BLOCK * (1.0 + kick * 0.012), BLOCK * (1.0 - kick * 0.02));
    sprites.cannon[pose].draw_scaled(ink, at + vec2(0.0, 2.0 + kick * 0.6), block, &paint, 0.0);
    if world.double > 0.0 {
        for side in [-12.0, 12.0] {
            ink.rect(at.x + side - 3.0, at.y - 14.0 + kick, 6.0, 20.0, paint.edge);
        }
    }
    if game.fired < 0.05 {
        let barrels: &[f32] = if world.double > 0.0 {
            &[-12.0, 12.0]
        } else {
            &[0.0]
        };
        for off in barrels {
            let tip = at + vec2(*off, -26.0);
            let flash = [(-9.0, 6.0), (0.0, -12.0), (9.0, 6.0)].map(|p| tip + Vec2::from(p));
            ink.convex(&flash, mix(CYAN, WHITE, 0.6));
        }
    }
}
