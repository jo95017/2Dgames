//! A steady player, for tests and captures. It sees what a player sees and answers with
//! the same [`Input`].

use macroquad::math::Vec2;

use super::food::Food;
use super::world::{BIN_SPEED, World};
use super::{Input, LANE};

/// Seconds ahead that it looks for trouble, and for things worth having.
const WARY: f32 = 1.1;
const KEEN: f32 = 3.2;

pub fn play(world: &World) -> Input {
    let here = world.plate.pos.x;
    let goal = best_place(world);
    // On a puddle it steers against its own slide.
    let slide = if world.plate.slipping > 0.0 {
        world.plate.vel.x * 0.3
    } else {
        0.0
    };
    let far = goal - here - slide;
    let shoot = should_fire(world);

    Input {
        // Eases in over the last few units, which also keeps the pile steady.
        across: (far / 34.0).clamp(-1.0, 1.0),
        upward: ((world.plate.pos.y - 570.0) / 20.0).clamp(-1.0, 1.0),
        fire: shoot,
        tap: shoot,
    }
}

fn best_place(world: &World) -> f32 {
    let mut best = (f32::NEG_INFINITY, world.plate.pos.x);
    let mut x = LANE.0 + 66.0;
    while x < LANE.1 - 64.0 {
        let merit = merit(world, x);
        if merit > best.0 {
            best = (merit, x);
        }
        x += 18.0;
    }
    best.1
}

/// How good it would be to head for `goal`.
fn merit(world: &World, goal: f32) -> f32 {
    let plate = world.plate.pos;
    let grip = if world.plate.slipping > 0.0 {
        0.45
    } else {
        0.85
    };
    let speed = world.plate.top_speed() * grip;
    let fall = world.fall_speed();
    let at = |time: f32| {
        let far = goal - plate.x;
        plate.x + far.signum() * far.abs().min(speed * time)
    };

    let mut merit = -(goal - plate.x).abs() * 0.004;
    for food in &world.foods {
        let time = (plate.y - food.pos.y) / fall;
        if food.kind.is_treat() {
            merit -= danger(world, food, time, &at);
            // It stands under a treat to shoot it, when there is nothing better to do.
            if (0.5..KEEN).contains(&time) && (food.soon(fall, 0.3).x - goal).abs() < 22.0 {
                merit += 3.0 / (1.0 + time);
            }
        } else if (0.0..KEEN).contains(&time) {
            let miss = (food.soon(fall, time).x - at(time)).abs();
            let reach = world.skill.reach.x * 0.75;
            merit += 10.0 / (1.0 + time) * (1.0 - miss / reach).clamp(0.0, 0.4);
        }
    }

    if let Some(lunchbox) = world.lunchbox.filter(|lunchbox| lunchbox.full.is_none()) {
        let time = (plate.y - lunchbox.pos.y) / fall;
        if (0.0..KEEN).contains(&time) && (lunchbox.pos.x - at(time)).abs() < 70.0 {
            merit += (2.0 + world.plate.pile.len() as f32) / (1.0 + time);
        }
    }
    for puddle in &world.puddles {
        let time = (plate.y - puddle.pos.y) / (fall * 0.8);
        if (-0.32..WARY).contains(&time) && (puddle.pos.x - at(time.max(0.0))).abs() < 74.0 {
            merit -= 9.0 / (1.0 + time.max(0.0));
        }
    }
    if let Some(cake) = &world.cake {
        let lead = (plate.y - cake.pos.y) / BIN_SPEED;
        let swing = (cake.pos.x - goal).abs() * (1.0 - lead * 0.2);
        merit += 2.0 * (1.0 - swing / 120.0).max(0.0);
    }
    merit
}

/// How surely a treat would be met on the way to where `at` leads.
fn danger(world: &World, food: &Food, time: f32, at: &impl Fn(f32) -> f32) -> f32 {
    let fall = world.fall_speed();
    let spell = world.skill.hurt.y * 1.15 / fall;
    if time < -spell || time > WARY {
        return 0.0;
    }
    let nearest = [-1.0, -0.5, 0.0, 0.5, 1.0]
        .into_iter()
        .map(|part| (time + part * spell).max(0.0))
        .map(|when| (food.soon(fall, when).x - at(when)).abs())
        .fold(f32::INFINITY, f32::min);
    let near = 1.0 - nearest / (world.skill.hurt.x * 1.2);
    if near > 0.0 {
        (60.0 + 60.0 * near) * (1.0 - time.max(0.0) / WARY * 0.8)
    } else {
        0.0
    }
}

/// Fires only when the first thing a bin would meet wants shooting, and when no bin is
/// already on its way there.
fn should_fire(world: &World) -> bool {
    let from = world.plate.pos;
    let fall = world.fall_speed();
    let time_to = |at: Vec2| (from.y - 40.0 - at.y) / (BIN_SPEED + fall);
    let in_line = |food: &&Food| {
        let time = time_to(food.pos);
        let aim = if food.kind.is_treat() {
            world.skill.aim * 0.7
        } else {
            36.0
        };
        food.pos.y > 0.0 && time > -0.05 && (food.soon(fall, time.max(0.0)).x - from.x).abs() < aim
    };

    let first = world
        .foods
        .iter()
        .filter(in_line)
        .max_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
    let flying = |above: f32| {
        world
            .bins
            .iter()
            .filter(|bin| (bin.pos.x - from.x).abs() < 40.0 && bin.pos.y > above)
            .count()
    };
    if let Some(food) = first {
        return food.kind.is_treat() && flying(food.pos.y) < food.bins as usize;
    }
    if let Some(mouse) = &world.mouse
        && mouse.carries.is_some()
        && (mouse.pos.x - from.x).abs() < 40.0
    {
        return true;
    }
    world.cake.as_ref().is_some_and(|cake| {
        cake.pos.y > 150.0
            && (cake.pos.x - from.x).abs() < super::Cake::half_width(cake.tiers.len() - 1)
    })
}
