//! How each of the five is carrying on: leaning, flying, sinking, somersaulting, and what
//! it thinks of it. The rules say where a tray is, and this says how it looks there.

use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};

use super::kitten::{self, CATS, MARK, Mood, Paws, Pose, RIM, YOU};
use super::palette::{GOLD, Mountain, RUBY, SOOT, pen};
use super::piste::heap;
use super::things::{LIP, RUN_UP, shadow};
use super::view::{ACROSS, View};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::model::Pen;
use crate::shared::nest::Nest;
use crate::tea_tray_derby::{Event, Kind, Phase, RAMP, RIVALS, Sled, TRAY, World};

/// How high a ramp throws a tray, in the mountain's units.
const SOAR: f32 = 64.0;
/// From one mark in the snow to the next, and how many are kept.
const MARKS: f32 = 22.0;
const KEPT: usize = 15;

/// How far through a tumble a kitten lands, its tray lands on it, and it gets back on.
const SAT: f32 = 0.36;
pub const BONK: f32 = 0.6;
const UP: f32 = 0.9;

#[derive(Default)]
struct Rider {
    lift: f32,
    lean: f32,
    sink: f32,
    wind: f32,
    /// A passing mood, and the seconds left of it.
    passing: Option<(Mood, f32)>,
    /// Where it has been, and whether it was on the snow there.
    marks: VecDeque<(Vec2, bool)>,
}

#[derive(Default)]
pub struct Riders([Rider; RIVALS + 1]);

/// The tray of one of the five.
pub fn sled(world: &World, who: usize) -> &Sled {
    world
        .rivals
        .get(who)
        .map_or(&world.player, |rival| &rival.sled)
}

fn place(world: &World, who: usize) -> Option<usize> {
    world
        .rivals
        .get(who)
        .map_or(world.place, |rival| rival.place)
}

/// The five in order, whether they are home yet or not.
pub fn order(world: &World) -> [usize; RIVALS + 1] {
    let mut all: [usize; RIVALS + 1] = std::array::from_fn(|k| k);
    all.sort_by(|&a, &b| {
        let key = |who| place(world, who).unwrap_or(usize::MAX);
        key(a)
            .cmp(&key(b))
            .then(sled(world, b).along.total_cmp(&sled(world, a).along))
    });
    all
}

impl Riders {
    pub fn react(&mut self, event: &Event) {
        let mut pass = |who: usize, mood: Mood, time: f32| self.0[who].passing = Some((mood, time));
        match *event {
            Event::RunStarted => *self = Self::default(),
            Event::Overtook { who } => {
                pass(YOU, Mood::Smug, 1.1);
                pass(who, Mood::Cross, 1.4);
            }
            Event::OvertakenBy { who } => {
                pass(YOU, Mood::Cross, 1.1);
                pass(who, Mood::Smug, 1.3);
            }
            Event::Bumped { who, with, hard } if hard > 0.25 => {
                pass(who.unwrap_or(YOU), Mood::Horror, 0.45);
                pass(with, Mood::Horror, 0.45);
            }
            Event::ThroughGate { .. } => pass(YOU, Mood::Merry, 1.0),
            Event::Landed { who } => pass(who.unwrap_or(YOU), Mood::Gritted, 0.5),
            _ => {}
        }
    }

    pub fn step(&mut self, world: &World, dt: f32) {
        for (who, rider) in self.0.iter_mut().enumerate() {
            let sled = sled(world, who);
            // A ramp is climbed before it throws.
            let under = world.course.ramps.iter().find(|ramp| {
                (ramp.along - RUN_UP..ramp.along).contains(&sled.along)
                    && (sled.x - ramp.x).abs() < RAMP
            });
            let high = match under {
                _ if sled.is_flying() => LIP * 0.5 + SOAR * sled.height(),
                Some(ramp) => LIP * (1.0 - (ramp.along - sled.along) / RUN_UP),
                None => 0.0,
            };
            let near = |now: f32, goal: f32, rate: f32| now + (goal - now) * (rate * dt).min(1.0);
            rider.lift = near(rider.lift, high, 22.0);
            rider.lean = near(rider.lean, -0.17 * sled.sideways / world.skill.turn, 10.0);
            rider.sink = near(rider.sink, f32::from(u8::from(sled.is_in_deep_snow())), 7.0);
            rider.wind = near(
                rider.wind,
                (sled.speed / world.skill.speed * 0.8).min(1.0),
                5.0,
            );
            if let Some((_, left)) = &mut rider.passing {
                *left -= dt;
                if *left <= 0.0 {
                    rider.passing = None;
                }
            }

            let here = vec2(sled.x, sled.along);
            if rider
                .marks
                .back()
                .is_none_or(|&(at, _)| (here - at).length() > MARKS)
            {
                rider.marks.push_back((here, rider.lift < 3.0));
                if rider.marks.len() > KEPT {
                    rider.marks.pop_front();
                }
            }
        }
    }

    /// The marks that trays leave in the snow.
    pub fn grooves(&self, ink: &mut Ink, view: &View, mountain: &Mountain) {
        let colour = mix(mountain.bands[0], mountain.piste[1], 0.55);
        for rider in &self.0 {
            let marks: Vec<(Vec2, bool)> = rider.marks.iter().copied().collect();
            for run in marks.split(|&(_, snow)| !snow).filter(|run| run.len() > 1) {
                for side in [-0.55, 0.55] {
                    let line: Vec<Vec2> = run
                        .iter()
                        .map(|&(at, _)| view.at(at.x + side * TRAY, at.y))
                        .collect();
                    let last = line.len() as f32;
                    ink.ribbon(&line, |k| (1.0 + 5.0 * k as f32 / last, colour));
                }
            }
        }
    }

    /// What the one in question makes of things.
    pub fn mood(&self, world: &World, who: usize) -> Mood {
        let sled = sled(world, who);
        let nature = CATS[who].nature;
        match world.phase {
            Phase::Ready if who == YOU && world.phase_time > 2.0 => return Mood::Gritted,
            Phase::Ready => return nature,
            Phase::Short | Phase::Lost if who == YOU => return Mood::Cross,
            _ => {}
        }
        if let Some(place) = place(world, who) {
            return match place {
                1 | 2 => Mood::Merry,
                _ if who == YOU => Mood::Merry,
                3 => Mood::Smug,
                _ => Mood::Cross,
            };
        }
        // Nothing wakes Pudding but snow down the neck.
        if sled.is_in_deep_snow() {
            return Mood::Frozen;
        }
        if who == 0 {
            return self.0[who].passing.map_or(nature, |(mood, _)| mood);
        }
        if sled.is_flying() {
            return match who {
                1 | 2 => Mood::Horror,
                _ => Mood::Glee,
            };
        }
        if let Some((kind, apart)) = ahead(world, sled) {
            match kind {
                Kind::Goose if who != 3 => return Mood::Horror,
                _ if apart < 120.0 && who != 3 => return Mood::Gritted,
                _ => {}
            }
        }
        if let Some((mood, _)) = self.0[who].passing {
            return mood;
        }
        if sled.is_boosted() {
            return Mood::Glee;
        }
        if who == YOU && (world.course.is_icy(sled.along) || self.0[who].wind > 0.9) {
            return Mood::Gritted;
        }
        nature
    }

    fn pose(&self, world: &World, who: usize, time: f32) -> Pose {
        let here = sled(world, who);
        let mood = self.mood(world, who);
        // Everyone watches whoever or whatever is nearest and below.
        let others = (0..=RIVALS)
            .filter(|&k| k != who)
            .map(|k| sled(world, k))
            .map(|other| vec2(other.x - here.x, other.along - here.along));
        let things = world
            .course
            .things
            .iter()
            .map(|thing| vec2(thing.at(world.run_time) - here.x, thing.along - here.along));
        let near = others
            .chain(things)
            .filter(|off| off.y > -60.0 && off.length() < 190.0)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        let look = near.map_or(vec2(here.sideways / world.skill.turn, -0.3), |off| {
            vec2(off.x, -off.y).normalize_or_zero()
        });
        Pose {
            look: look.clamp_length_max(1.0),
            wind: self.0[who].wind,
            ..Pose::still(mood, time + who as f32 * 1.7)
        }
    }

    /// One of the five, and the shadow, the ring or the snow that goes with it.
    pub fn draw(
        &self,
        ink: &mut Ink,
        view: &View,
        world: &World,
        who: usize,
        mountain: &Mountain,
        time: f32,
    ) {
        let rider = &self.0[who];
        let sled = sled(world, who);
        let ground = view.at(sled.x, sled.along);
        let small = 1.0 - rider.lift / 260.0;
        shadow(
            ink,
            mountain,
            ground,
            View::flat(TRAY) * small,
            0.4 * (1.0 - rider.sink),
        );
        let you = who == YOU;
        if you {
            let size = View::flat(TRAY + 9.0) * (1.0 + 0.04 * (time * 4.0).sin());
            let ring: Vec<Vec2> = (0..28)
                .map(|k| ground + Vec2::from_angle(k as f32 / 28.0 * TAU) * size)
                .collect();
            ink.stroke(&ring, 7.0, SOOT, true);
            ink.stroke(&ring, 4.4, MARK, true);
        }
        let rim = if you { MARK } else { RIM };
        let sunk = 9.0 * rider.sink * ACROSS;
        let at = ground - vec2(0.0, rider.lift * ACROSS - sunk);

        if let Some(t) = sled.tumbled() {
            heap(ink, ground, 25.0 * (t / SAT).min(1.0), mountain);
            let mut pen = pen(ink, mountain.light, at, ACROSS);
            somersault(&mut pen, who, t, time, rim);
            if (SAT..UP).contains(&t) {
                heap(ink, ground + vec2(0.0, 13.0), 23.0, mountain);
            }
        } else {
            if sled.is_boosted() && who == YOU {
                streamers(ink, at, time);
            }
            let pose = self.pose(world, who, time);
            let mut shiver = 0.0;
            if pose.mood == Mood::Frozen {
                shiver = 1.3 * (time * 47.0).sin();
            } else if world.course.is_icy(sled.along) && rider.lift < 2.0 {
                shiver = 2.2 * (time * 13.0 + who as f32).sin();
            }
            // It cannot sit still at the start, and bounces as it goes.
            let bounce = match world.phase {
                Phase::Ready => 2.0 * (time * 7.0 + 2.0 * who as f32).sin().abs(),
                _ => 1.4 * rider.wind * (time * 15.0 + 2.0 * who as f32).sin().abs(),
            };
            let mut pen = pen(ink, mountain.light, at + vec2(shiver, -bounce), ACROSS);
            let flip = if rider.lift > LIP {
                0.12 * (time * 9.0).sin()
            } else {
                0.0
            };
            pen.place.angle = rider.lean + flip;
            kitten::rider(&mut pen, who, &pose, rim);
            if rider.sink > 0.05 {
                let front = ground + vec2(0.0, 5.0 + 9.0 * rider.sink);
                heap(ink, front, 29.0 * rider.sink, mountain);
            }
        }

        if you {
            let high = if sled.is_tumbling() { 116.0 } else { 82.0 };
            let tip = at - vec2(0.0, high + 4.0 * (time * 5.0).sin());
            arrow(ink, tip);
        }
    }
}

/// The nearest thing that a tray is about to meet, and how far off it is.
fn ahead(world: &World, sled: &Sled) -> Option<(Kind, f32)> {
    world
        .course
        .things
        .iter()
        .filter_map(|thing| {
            let down = thing.along - sled.along;
            let across = (thing.at(world.run_time) - sled.x).abs();
            (down > -10.0 && down < 210.0 && across < 62.0).then_some((thing.kind, down))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// An arrow over the player's head.
fn arrow(ink: &mut Ink, tip: Vec2) {
    let at = |x: f32, y: f32| tip + vec2(x, y);
    ink.convex(&[at(-15.0, -17.0), at(15.0, -17.0), at(0.0, 3.0)], SOOT);
    ink.convex(&[at(-10.0, -14.0), at(10.0, -14.0), at(0.0, -1.0)], MARK);
}

/// Paper streamers behind a tray with a burst of speed.
fn streamers(ink: &mut Ink, at: Vec2, time: f32) {
    for (k, colour) in [GOLD, RUBY, MARK].into_iter().enumerate() {
        let x = 20.0 * (k as f32 - 1.0);
        let line: Vec<Vec2> = (0..9)
            .map(|n| {
                let n = n as f32;
                at + vec2(
                    x + 7.0 * (time * 13.0 - n * 0.9 + k as f32).sin(),
                    -14.0 * n,
                )
            })
            .collect();
        ink.ribbon(&line, |n| {
            (8.0 - 0.7 * n as f32, fade(colour, 1.0 - n as f32 / 10.0))
        });
    }
}

/// Head over heels, then sitting in a heap, until the tray comes down on its head.
fn somersault(pen: &mut Pen, who: usize, t: f32, time: f32, rim: macroquad::prelude::Color) {
    const MIDDLE: Vec2 = vec2(0.0, 26.0);
    let way = if who.is_multiple_of(2) { 1.0 } else { -1.0 };
    let over = (t / SAT).min(1.0);
    let back = ((t - UP) / (1.0 - UP)).clamp(0.0, 1.0);
    let mood = match t {
        _ if t < SAT => Mood::Horror,
        _ if t < 0.74 => Mood::Dizzy,
        _ => Mood::Cross,
    };
    let pose = Pose {
        paws: if t < SAT { Paws::Up } else { Paws::Hold },
        ..Pose::still(mood, time)
    };
    let high = 52.0 * (over * PI).sin() + 14.0 * (back * PI).sin();
    let knock = if (BONK..BONK + 0.1).contains(&t) {
        -4.0
    } else {
        0.0
    };
    let tray = |pen: &mut Pen| {
        // Up, over and down again, flat on top of the hat.
        let fall = (t / BONK).min(1.0);
        let on = vec2(0.0, 58.0 + knock);
        let at = vec2(-26.0 * way * (fall * PI).sin(), 96.0 * (fall * PI).sin())
            + on * fall * (1.0 - back);
        let spin = way * TAU * 1.5 * fall.min(1.0);
        let settle = if fall < 1.0 {
            spin
        } else {
            0.12 * way * (1.0 - back)
        };
        pen.within(at, settle, Vec2::ONE, |pen| kitten::tray(pen, who));
    };
    if back > 0.5 {
        tray(pen);
    }
    pen.within(
        MIDDLE + vec2(0.0, high),
        -way * TAU * 2.0 * over,
        Vec2::ONE,
        |pen| {
            pen.within(-MIDDLE, 0.0, Vec2::ONE, |pen| {
                kitten::kitten(pen, who, &pose, rim)
            });
        },
    );
    if back <= 0.5 {
        tray(pen);
    }
    if mood == Mood::Dizzy {
        stars(
            pen,
            vec2(0.0, 62.0 + if t > BONK { 12.0 } else { 0.0 }),
            time,
        );
    }
}

/// Stars that go round a dizzy head.
pub fn stars(pen: &mut Pen, at: Vec2, time: f32) {
    for k in 0..4 {
        let turn = time * 4.4 + TAU * k as f32 / 4.0;
        let place = at + vec2(turn.cos() * 25.0, turn.sin() * 6.0);
        star(pen, place, 6.4, time);
    }
}

pub fn star(pen: &mut Pen, at: Vec2, size: f32, turn: f32) {
    for (size, colour) in [(size + 1.8, SOOT), (size, GOLD)] {
        for spin in [0.0, TAU / 8.0] {
            let arm = |k: f32| at + Vec2::from_angle(spin + turn + TAU * k / 4.0) * size;
            pen.flat(&[arm(0.0), arm(1.0), arm(2.0), arm(3.0)], colour);
        }
    }
}
