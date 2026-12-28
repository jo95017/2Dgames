//! A steady pilot, for tests and for the title screen. It sees what a player sees and
//! uses the same [`Input`].

use macroquad::math::Vec2;

use super::Input;
use super::aircraft::{Aircraft, Flight, HOVER_SPEED, TOP_SPEED, WHEELS};
use super::course::{FINISH, SPACING, Stage};
use super::enemies::Kind;
use super::weapons::{Shell, bomb_target};
use super::world::{DECK_HEIGHT, Phase, SHIP_SPEED, World};

/// Fast enough to cross the islands with fuel to spare.
const CRUISE: f32 = 345.0;

pub fn fly(world: &World) -> Input {
    match world.phase {
        Phase::Ready => Input {
            climb: if world.time > 1.5 { 1.0 } else { 0.0 },
            ..Input::default()
        },
        Phase::Flying if world.aircraft.flight == Flight::Falling => Input {
            eject: true,
            ..Input::default()
        },
        Phase::Flying => {
            let home = world.ship.x - world.aircraft.pos.x;
            if world.ship.home && home < 1800.0 {
                land(world, home)
            } else {
                attack(world)
            }
        }
        _ => Input::default(),
    }
}

fn land(world: &World, home: f32) -> Input {
    let craft = &world.aircraft;
    let deck = DECK_HEIGHT + WHEELS;
    let over = home.abs() < 200.0;

    // Slow in step with the distance left, then keep pace with the ship.
    let closing = if home > 0.0 {
        (home * 0.42).min(CRUISE - SHIP_SPEED)
    } else {
        home * 0.4
    };
    let height = if over && (craft.vel.x - world.ship.vel).abs() < 45.0 {
        craft.pos.y - 22.0
    } else {
        deck + 95.0
    };

    Input {
        throttle: throttle_for(world, world.ship.vel + closing),
        climb: climb_to(craft.pos.y, craft.vel.y, height),
        ..Input::default()
    }
}

fn attack(world: &World) -> Input {
    let craft = &world.aircraft;
    let pos = craft.pos;

    let fuel_home = Aircraft::burn_rate(CRUISE / TOP_SPEED, CRUISE) * (FINISH - pos.x) / CRUISE;
    let launching = !world.ship.home && world.over_deck();
    let speed = if launching && pos.y < DECK_HEIGHT + 70.0 {
        world.ship.vel
    } else if world.stage == Stage::Storm && craft.hull > 50.0 && craft.fuel > fuel_home + 12.0 {
        TOP_SPEED
    } else {
        CRUISE
    };

    let height = if launching {
        DECK_HEIGHT + 130.0
    } else {
        safe_height(world, wanted_height(world))
    };
    Input {
        throttle: throttle_for(world, speed),
        climb: climb_to(pos.y, craft.vel.y, height),
        cannon: craft.heat < 80.0 && target_ahead(world, 780.0, false),
        rocket: craft.rockets > 0 && blink(world, 0.7) && target_ahead(world, 620.0, true),
        bomb: craft.bombs > 0 && blink(world, 0.45) && bomb_would_hit(world),
        eject: false,
    }
}

fn wanted_height(world: &World) -> f32 {
    let pos = world.aircraft.pos;
    let floor = climb_line(world);
    let cruise = floor
        + if world.stage == Stage::Harbour {
            128.0
        } else {
            108.0
        };

    // Step aside from anything about to arrive.
    let threat = world
        .shots
        .iter()
        .filter(|shot| shot.shell != Shell::Round)
        .map(|shot| (shot.pos, shot.vel))
        .chain(world.missiles.iter().map(|m| (m.pos, m.vel())))
        .filter_map(|(at, vel)| miss_distance(at - pos, vel - world.aircraft.vel))
        .min_by(|a, b| a.abs().total_cmp(&b.abs()));
    if let Some(miss) = threat {
        let away = if miss > 0.0 { -1.0 } else { 1.0 };
        return pos.y + away * 90.0;
    }

    // Line up on a fighter in front.
    world
        .enemies
        .iter()
        .filter(|e| matches!(e.kind, Kind::Fighter | Kind::Drone))
        .filter(|e| (120.0..800.0).contains(&(e.pos.x - pos.x)))
        .map(|e| e.pos.y)
        .next()
        .unwrap_or(cruise)
}

/// How far above (or, if negative, below) the aircraft something will pass, if it is
/// about to pass close.
fn miss_distance(gap: Vec2, closing: Vec2) -> Option<f32> {
    let when = -gap.dot(closing) / closing.length_squared().max(1.0);
    let nearest = gap + closing * when;
    ((0.0..0.7).contains(&when) && nearest.length() < 60.0).then_some(nearest.y)
}

/// Lowest height from which a steady climb clears all the ground ahead. It follows the
/// land down into valleys, and starts up the far side in time.
fn climb_line(world: &World) -> f32 {
    const CLIMB: f32 = 0.42;
    let craft = &world.aircraft;
    let reach = craft.vel.x.max(HOVER_SPEED) * 2.6;

    (-1..(reach / SPACING) as i32)
        .map(|i| i as f32 * SPACING)
        .map(|ahead| world.course.surface(craft.pos.x + ahead) - CLIMB * (ahead - 90.0).max(0.0))
        .fold(0.0, f32::max)
}

/// Keeps a height clear of the ground and of tall things ahead.
fn safe_height(world: &World, wanted: f32) -> f32 {
    let pos = world.aircraft.pos;

    let tall = world
        .enemies
        .iter()
        .filter(|e| e.kind != Kind::Fighter && (-60.0..380.0).contains(&(e.pos.x - pos.x)))
        .map(|e| e.pos.y + e.kind.half_size().y)
        .fold(0.0, f32::max);
    wanted.max(climb_line(world) + 62.0).max(tall + 40.0)
}

fn target_ahead(world: &World, range: f32, tough: bool) -> bool {
    let craft = &world.aircraft;
    world.enemies.iter().any(|enemy| {
        let gap = enemy.pos - craft.pos;
        let line = craft.pitch.tan() * gap.x;
        let worth_it = !tough || enemy.toughness > 3.0 && enemy.kind != Kind::Shed;
        worth_it
            && (60.0..range).contains(&gap.x)
            && (gap.y - line).abs() < enemy.kind.half_size().y + 10.0
    })
}

fn bomb_would_hit(world: &World) -> bool {
    let craft = &world.aircraft;
    let impact = bomb_target(craft.pos, craft.vel, &world.course);

    // One bomb at a time at one place is enough.
    let on_its_way = world
        .bombs
        .iter()
        .any(|b| (bomb_target(b.pos, b.vel, &world.course).x - impact.x).abs() < 260.0);

    !on_its_way
        && world.enemies.iter().any(|enemy| {
            let saved_for_domes = craft.bombs <= 5 && enemy.kind != Kind::Dome;
            let worth_it = !matches!(enemy.kind, Kind::Fighter | Kind::Drone | Kind::Shed);
            worth_it
                && !(saved_for_domes && world.stage < Stage::Storm)
                && (enemy.pos.x - impact.x).abs() < enemy.kind.half_size().x + 25.0
        })
}

/// True for one step in each `period` seconds, so a trigger is let go between shots.
fn blink(world: &World, period: f32) -> bool {
    world.time % period < 1.0 / 60.0
}

fn throttle_for(world: &World, speed: f32) -> f32 {
    let drift = if world.over_deck() {
        world.ship.vel
    } else {
        0.0
    };
    let wanted = ((speed - drift) / (TOP_SPEED - drift)).clamp(0.0, 1.0);
    ((wanted - world.aircraft.throttle) * 12.0).clamp(-1.0, 1.0)
}

fn climb_to(from: f32, rising: f32, to: f32) -> f32 {
    ((to - from) * 0.028 - rising * 0.0022).clamp(-1.0, 1.0)
}
