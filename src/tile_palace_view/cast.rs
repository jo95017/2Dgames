//! The Queen and her tiler, who stand on either side of the wall and take an interest.

use macroquad::math::{Vec2, vec2};

use super::mole::{self, Kit, bucket, mole};
use super::palette::{
    AMBER, EMERALD, Nest, PLASTER, RUBY, SAPPHIRE, SOOT, TEAL, VIOLET, WARM, WHITE, WINE, pen,
};
use super::queen::{self, Holds, queen};
use super::wall::Wall;
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, fade};
use crate::shared::model::{Pen, limb};
use crate::tile_palace::{Phase, WALLS, World};

const QUEEN: Vec2 = vec2(160.0, 654.0);
const QUEEN_SIZE: f32 = 1.4;
const MOLE: Vec2 = vec2(1_098.0, 654.0);
const MOLE_SIZE: f32 = 1.3;

/// Where the plaster lands: on the best wig in the kingdom.
pub const WIG: Vec2 = vec2(166.0, 366.0);

/// Seconds after a trowel is spent when its plaster lands, and when they see the joke.
pub const SPLAT: f32 = 0.62;
pub const JOKE: f32 = 1.05;

/// She has a gown for every room.
const GOWNS: [macroquad::prelude::Color; WALLS] = [RUBY, SAPPHIRE, WINE, EMERALD, TEAL, VIOLET];

/// What they have noticed lately.
#[derive(Debug, Clone)]
pub struct Cast {
    /// Seconds since a tile slid, and since one stuck.
    pub slid: f32,
    pub stuck: f32,
    /// What they are looking at.
    pub watched: Vec2,
    /// Where their hands have got to.
    queen: [Vec2; 2],
    mole: [Vec2; 2],
    pub time: f32,
}

impl Default for Cast {
    fn default() -> Self {
        Self {
            slid: 99.0,
            stuck: 99.0,
            watched: vec2(640.0, 330.0),
            queen: queen::REST,
            mole: mole::REST,
            time: 0.0,
        }
    }
}

/// How far eyes at `head` turn to see `thing`. `way` is -1 for a face that looks left.
fn look(head: Vec2, thing: Vec2, way: f32) -> Vec2 {
    let off = (thing - head) / 260.0;
    vec2(off.x * way, -off.y).clamp(Vec2::splat(-1.0), Vec2::ONE)
}

impl Cast {
    pub fn step(&mut self, world: &World, dt: f32) {
        self.time += dt;
        self.slid += dt;
        self.stuck += dt;
        let (queen, mole) = (self.queen_hands(world), self.mole_hands(world));
        let share = (13.0 * dt).min(1.0);
        for k in 0..2 {
            self.queen[k] = self.queen[k].lerp(queen[k], share);
            self.mole[k] = self.mole[k].lerp(mole[k], share);
        }
    }

    fn queen_mood(&self, world: &World) -> Mood {
        let hurry = world
            .allowed()
            .is_some_and(|all| world.moves_left().is_some_and(|left| left * 6 < all));
        match world.phase {
            Phase::Mended | Phase::Won => Mood::Glad,
            Phase::Spent if world.phase_time < SPLAT => Mood::Keen,
            Phase::Spent if world.phase_time < JOKE => Mood::Shock,
            Phase::Spent => Mood::Laugh,
            Phase::Lost => Mood::Cross,
            Phase::Arriving if world.phase_time < 1.2 => Mood::Shock,
            _ if self.stuck < 0.5 => Mood::Wince,
            _ if self.slid < 1.2 || world.hint.is_some() => Mood::Keen,
            _ if hurry => Mood::Cross,
            _ => Mood::Calm,
        }
    }

    fn mole_mood(&self, world: &World) -> Mood {
        match world.phase {
            Phase::Mended | Phase::Won => Mood::Glad,
            Phase::Spent if world.phase_time < JOKE => Mood::Shock,
            Phase::Spent => Mood::Laugh,
            Phase::Lost => Mood::Wince,
            _ if self.stuck < 0.5 => Mood::Wince,
            _ => Mood::Keen,
        }
    }

    fn queen_hands(&self, world: &World) -> [Vec2; 2] {
        let clap = 13.0 * (self.time * 13.0).sin();
        match self.queen_mood(world) {
            Mood::Glad => [vec2(58.0, 168.0 + clap), vec2(-54.0, 168.0 - clap)],
            Mood::Shock => [vec2(44.0, 152.0), vec2(-42.0, 150.0)],
            Mood::Laugh => [vec2(28.0, 104.0), vec2(-14.0, 100.0)],
            Mood::Wince => [vec2(46.0, 146.0), vec2(-40.0, 142.0)],
            Mood::Cross => [vec2(40.0, 92.0), vec2(-34.0, 92.0)],
            // Back to the mirror, as soon as there is nothing better to see.
            Mood::Calm => [vec2(56.0, 122.0), queen::REST[1]],
            Mood::Keen => [vec2(56.0, 96.0), vec2(-32.0, 96.0)],
        }
    }

    fn mole_hands(&self, world: &World) -> [Vec2; 2] {
        let wave = 12.0 * (self.time * 12.0).sin();
        match self.mole_mood(world) {
            _ if world.phase == Phase::Sliding && world.hint.is_some() => {
                [vec2(58.0, 84.0), vec2(36.0, 72.0)]
            }
            Mood::Glad => [vec2(52.0, 130.0 + wave), vec2(-52.0, 128.0 - wave)],
            Mood::Laugh => [vec2(34.0, 52.0), vec2(-10.0, 50.0)],
            Mood::Shock => [vec2(56.0, 96.0), vec2(-50.0, 100.0)],
            Mood::Wince => [vec2(44.0, 92.0), vec2(-38.0, 96.0)],
            _ => mole::REST,
        }
    }

    pub fn draw(&self, ink: &mut Ink, world: &World, wall: &Wall) {
        for (at, wide) in [(QUEEN, 100.0), (MOLE, 74.0)] {
            ink.ellipse(at + vec2(10.0, 0.0), vec2(wide, 11.0), fade(SOOT, 0.45));
        }
        self.draw_queen(ink, world);
        self.draw_mole(ink, world);
        if world.phase == Phase::Sliding
            && let Some(cell) = world.hint
        {
            self.pointer(ink, wall, vec2(cell.0 as f32, cell.1 as f32));
        }
        if world.phase == Phase::Spent {
            dollop(ink, world.phase_time);
        }
    }

    fn draw_queen(&self, ink: &mut Ink, world: &World) {
        let mood = self.queen_mood(world);
        let head = QUEEN - vec2(0.0, 165.0 * QUEEN_SIZE);
        let look = match mood {
            Mood::Calm => vec2(0.95, 0.1),
            _ => look(head, self.watched, 1.0),
        };
        let pose = Pose {
            mood,
            look,
            time: self.time,
            hands: self.queen,
        };
        let holds = match mood {
            Mood::Calm | Mood::Keen => Holds::Mirror,
            _ => Holds::Nothing,
        };
        let (lean, hop) = self.jig(mood, 0.0);
        let mut pen = pen(ink, WARM, QUEEN - vec2(0.0, hop), QUEEN_SIZE);
        pen.within(Vec2::ZERO, lean, Vec2::ONE, |pen| {
            queen(pen, &pose, GOWNS[world.picture()], holds);
            if world.phase == Phase::Spent && world.phase_time > SPLAT {
                splat(pen, world.phase_time - SPLAT);
            }
        });
    }

    fn draw_mole(&self, ink: &mut Ink, world: &World) {
        let mood = self.mole_mood(world);
        let head = MOLE - vec2(0.0, 118.0 * MOLE_SIZE);
        let pose = Pose {
            mood,
            look: look(head, self.watched, -1.0),
            time: self.time,
            hands: self.mole,
        };
        let kit = match world.phase {
            Phase::Spent | Phase::Lost => Kit::Bent,
            Phase::Sliding if world.hint.is_some() => Kit::Nothing,
            _ => Kit::Trowel,
        };
        let (lean, hop) = self.jig(mood, 1.7);
        bucket(&mut pen(ink, WARM, MOLE + vec2(64.0, -2.0), 0.95));
        let mut pen = pen(ink, WARM, MOLE - vec2(0.0, hop), MOLE_SIZE);
        pen.within(Vec2::ZERO, lean, vec2(-1.0, 1.0), |pen| {
            mole(pen, &pose, kit);
        });
    }

    /// How far someone leans, and how high they jump.
    fn jig(&self, mood: Mood, beat: f32) -> (f32, f32) {
        match mood {
            Mood::Glad => (0.0, 24.0 * (self.time * 7.5 + beat).sin().abs()),
            Mood::Laugh => (0.11 * (self.time * 8.5 + beat).sin(), 0.0),
            _ => (0.0, 0.0),
        }
    }

    /// A long stick with a glove on the end, to show which tile he means.
    fn pointer(&self, ink: &mut Ink, wall: &Wall, tile: Vec2) {
        let hand = MOLE + vec2(-self.mole[0].x, -self.mole[0].y) * MOLE_SIZE;
        let poke = 7.0 * (self.time * 7.0).sin();
        let tip = wall.at(tile + vec2(0.72, 0.8));
        let way = (tip - hand).normalize_or_zero();
        let tip = tip + way * poke;
        let mut pen = pen(ink, WARM, Vec2::ZERO, 1.0);
        let up = |at: Vec2| vec2(at.x, -at.y);
        pen.ribbon(&[up(hand - way * 34.0), up(tip)], |_| 13.0, SOOT);
        pen.rope(&[up(hand - way * 32.0), up(tip)], |_| 9.0, AMBER);
        pen.ball(up(hand), vec2(16.0, 16.0), super::palette::PINK);
        let angle = vec2(way.x, -way.y).to_angle();
        pen.within(up(tip), angle, Vec2::ONE, |pen| {
            for (grow, paint) in [(3.0, Some(SOOT)), (0.0, None)] {
                let part = |pen: &mut Pen, from: Vec2, to: Vec2, size: f32| {
                    let points = limb(from, to, size + grow, size + grow);
                    match paint {
                        Some(paint) => pen.flat(&points, paint),
                        None => pen.form(&points, WHITE),
                    }
                };
                part(pen, vec2(8.0, 4.0), vec2(38.0, 4.0), 6.6);
                part(pen, vec2(4.0, 12.0), vec2(13.0, 20.0), 6.0);
                part(pen, vec2(-2.0, 0.0), vec2(8.0, -1.0), 15.0);
            }
            pen.ball(vec2(-15.0, 0.0), vec2(7.0, 15.0), RUBY);
        });
    }
}

/// Plaster on its way across the room.
fn dollop(ink: &mut Ink, time: f32) {
    let t = (time - 0.12) / (SPLAT - 0.12);
    if !(0.0..1.0).contains(&t) {
        return;
    }
    let from = MOLE + vec2(-80.0, -190.0);
    for k in (0..5).rev() {
        let t = (t - 0.035 * k as f32).max(0.0);
        let at = from.lerp(WIG, t) - vec2(0.0, 300.0 * 4.0 * t * (1.0 - t) * 0.55);
        let size = 25.0 - 4.0 * k as f32;
        ink.circle(at, size + 3.0, SOOT);
        pen(ink, WARM, at, 1.0).ball(Vec2::ZERO, Vec2::splat(size), PLASTER);
    }
}

/// Plaster that has arrived, and is sliding down.
fn splat(pen: &mut Pen, time: f32) {
    let run = 26.0 * (1.0 - (-time * 1.4).exp());
    for (x, y, long) in [
        (-22.0, 222.0, 0.7),
        (-4.0, 226.0, 1.25),
        (15.0, 220.0, 0.9),
        (28.0, 226.0, 0.5),
    ] {
        let foot = vec2(x * 1.1, y - 12.0 - run * long);
        pen.form(&limb(vec2(x, y), foot, 8.0, 6.0), PLASTER);
    }
    pen.solid(
        &[
            vec2(-38.0, 226.0),
            vec2(-28.0, 244.0),
            vec2(-4.0, 254.0),
            vec2(22.0, 248.0),
            vec2(40.0, 232.0),
            vec2(26.0, 218.0),
            vec2(-20.0, 214.0),
        ],
        PLASTER,
    );
}
