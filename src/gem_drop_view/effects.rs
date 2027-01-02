//! Shards, sparks, beams of light and floating points: quick to come and quick to go.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::board::{CELL, CORNER, centre, light_of, middle};
use super::gems::sparkle;
use super::palette::{GOLD_PALE, IVORY, WHITE, tones};
use super::panels;
use super::words;
use crate::gem_drop::board::{Cell, Colour, Kind, Line, SIDE};
use crate::gem_drop::levels::Target;
use crate::gem_drop::{Event, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{Random, smoothstep};

/// The most of each alive at once.
const MOST: usize = 260;
const MOST_MOTES: usize = 40;

const GRAVITY: f32 = 900.0;
const FLIGHT: f32 = 0.55;

/// Seconds until floating words start to fade, and until they have gone.
const LEAVING: f32 = 0.8;
const GONE: f32 = 1.0;

struct Shard {
    pos: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    /// A glint, which hangs in the air, rather than a splinter, which falls.
    glint: bool,
}

/// A light that flies from a cleared gem to the goal it counts towards.
struct Mote {
    from: Vec2,
    to: Vec2,
    age: f32,
    colour: Color,
}

enum Flash {
    Beam { cell: Cell, line: Line },
    Burst { at: Vec2 },
    Ray { from: Vec2, to: Vec2 },
}

struct Popup {
    pos: Vec2,
    age: f32,
    text: String,
    size: f32,
    colour: Color,
}

pub struct Effects {
    shards: Vec<Shard>,
    motes: Vec<Mote>,
    flashes: Vec<(Flash, Color, f32)>,
    popups: Vec<Popup>,
    /// Where the gems of this blow were, to put its points among them.
    cleared: Vec<Vec2>,
    /// How brightly each goal has just been lit.
    pub lit: [f32; 4],
    /// Goals already met, which want no more.
    met: [bool; 4],
    pub shake: f32,
    random: Random,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            shards: Vec::new(),
            motes: Vec::new(),
            flashes: Vec::new(),
            popups: Vec::new(),
            cleared: Vec::new(),
            lit: [0.0; 4],
            met: [false; 4],
            shake: 0.0,
            random: Random::new(7),
        }
    }

    pub fn react(&mut self, event: &Event, world: &World) {
        match *event {
            Event::Cleared { cell, kind, .. } => {
                let at = centre(cell);
                self.cleared.push(at);
                self.shatter(at, light_of(kind.colour()), 5);
                if let Some(colour) = kind.colour() {
                    self.send(at, Target::Gems(colour), light_of(Some(colour)), world);
                }
            }
            Event::IceBroken { cell, left } => {
                self.shatter(centre(cell), hex(0xd8f6ff), 5);
                if left == 0 {
                    self.send(centre(cell), Target::Ice, hex(0xd8f6ff), world);
                }
            }
            Event::KeyWon { cell } => {
                self.shatter(centre(cell), GOLD_PALE, 16);
                self.flash(Flash::Burst { at: centre(cell) }, GOLD_PALE);
                self.send(centre(cell), Target::Keys, GOLD_PALE, world);
            }
            Event::Fired { cell, kind, colour } => self.fire(cell, kind, colour, world),
            Event::Made { cell, .. } | Event::Spared { cell } => {
                self.flash(Flash::Burst { at: centre(cell) }, WHITE);
                self.glints(centre(cell), WHITE, 6);
            }
            Event::Wave {
                chain,
                gems,
                points,
            } => {
                // The last blow's words make way for this one's.
                for popup in &mut self.popups {
                    popup.age = popup.age.max(LEAVING);
                }
                let count = self.cleared.len().max(1) as f32;
                let at = self.cleared.drain(..).sum::<Vec2>() / count;
                let size = (20.0 + gems as f32 * 0.8 + chain as f32 * 3.0).min(48.0);
                self.say(at, points.to_string(), size, IVORY);
                if chain > 1 {
                    let size = (30.0 + chain as f32 * 4.0).min(56.0);
                    let lift = vec2(0.0, -size - 14.0);
                    self.say(at + lift, format!("CHAIN {chain}"), size * 0.8, GOLD_PALE);
                }
                if gems >= 20 {
                    self.shake = (gems as f32 / 64.0).clamp(0.4, 0.8);
                }
            }
            Event::GoalMet { target } => {
                for (met, goal) in self.met.iter_mut().zip(&world.goals) {
                    *met |= goal.target == target;
                }
            }
            Event::LevelBegun { .. } => {
                self.lit = [0.0; 4];
                self.met = [false; 4];
                self.motes.clear();
            }
            Event::LevelWon { .. } | Event::GameWon => {
                for i in 0..10 {
                    let at = CORNER + vec2(0.5 + i as f32 * 0.78, 2.0 + (i % 3) as f32) * CELL;
                    let colour = tones(Colour::ALL[i % 6])[3];
                    self.glints(at, colour, 9);
                }
            }
            _ => {}
        }
    }

    fn fire(&mut self, cell: Cell, kind: Kind, colour: Option<Colour>, world: &World) {
        let at = centre(cell);
        match kind {
            Kind::Beam(own, line) => self.flash(Flash::Beam { cell, line }, light_of(Some(own))),
            Kind::Burst(own) => {
                self.flash(Flash::Burst { at }, light_of(Some(own)));
                self.glints(at, GOLD_PALE, 10);
            }
            Kind::Prism => {
                for to in Cell::all() {
                    let hit = world.board.at(to).and_then(|piece| piece.kind.colour());
                    if hit.is_some() && hit == colour {
                        self.flash(
                            Flash::Ray {
                                from: at,
                                to: centre(to),
                            },
                            light_of(colour),
                        );
                    }
                }
                self.flash(Flash::Burst { at }, WHITE);
            }
            Kind::Gem(_) | Kind::Key => {}
        }
    }

    fn flash(&mut self, flash: Flash, colour: Color) {
        self.flashes.push((flash, colour, 0.0));
    }

    /// Sends a light to a goal, if the level has it.
    fn send(&mut self, from: Vec2, target: Target, colour: Color, world: &World) {
        let Some(i) = world.goals.iter().position(|goal| goal.target == target) else {
            return;
        };
        // By now the rules have counted the whole blow, so `left` is no guide to this gem.
        if self.met.get(i).is_none_or(|&met| met) {
            return;
        }
        if self.motes.len() < MOST_MOTES {
            self.motes.push(Mote {
                from,
                to: panels::goal_at(i),
                age: 0.0,
                colour,
            });
        }
        if let Some(lit) = self.lit.get_mut(i) {
            *lit = 1.0;
        }
    }

    fn say(&mut self, pos: Vec2, text: String, size: f32, colour: Color) {
        self.popups.push(Popup {
            pos,
            age: 0.0,
            text,
            size,
            colour,
        });
    }

    fn shatter(&mut self, at: Vec2, colour: Color, count: u32) {
        for _ in 0..count {
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let speed = self.random.range(90.0, 330.0);
            let shard = Shard {
                pos: at + way * 14.0,
                vel: way * speed - vec2(0.0, 120.0),
                age: 0.0,
                life: self.random.range(0.35, 0.75),
                size: self.random.range(4.0, 9.0),
                colour: mix(colour, WHITE, self.random.range(0.0, 0.5)),
                glint: false,
            };
            self.push(shard);
        }
        self.glints(at, colour, 2);
    }

    fn glints(&mut self, at: Vec2, colour: Color, count: u32) {
        for _ in 0..count {
            let off = vec2(self.random.spread(1.0), self.random.spread(1.0));
            let shard = Shard {
                pos: at + off * 34.0,
                vel: off * 60.0,
                age: -self.random.range(0.0, 0.2),
                life: self.random.range(0.4, 0.8),
                size: self.random.range(12.0, 26.0),
                colour: mix(colour, WHITE, 0.6),
                glint: true,
            };
            self.push(shard);
        }
    }

    fn push(&mut self, shard: Shard) {
        if self.shards.len() < MOST {
            self.shards.push(shard);
        }
    }

    pub fn step(&mut self, dt: f32) {
        for shard in &mut self.shards {
            shard.age += dt;
            if !shard.glint {
                shard.vel.y += GRAVITY * dt;
            }
            shard.pos += shard.vel * dt;
        }
        self.shards.retain(|shard| shard.age < shard.life);
        for mote in &mut self.motes {
            mote.age += dt;
        }
        self.motes.retain(|mote| mote.age < FLIGHT);
        for (_, _, age) in &mut self.flashes {
            *age += dt;
        }
        self.flashes.retain(|(_, _, age)| *age < 0.4);
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|popup| popup.age < GONE);
        for lit in &mut self.lit {
            *lit = (*lit - 2.2 * dt).max(0.0);
        }
        self.shake = (self.shake - 2.0 * dt).max(0.0);
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        for (flash, colour, age) in &self.flashes {
            draw_flash(ink, flash, *colour, age / 0.4);
        }
        for shard in self.shards.iter().filter(|shard| shard.age > 0.0) {
            let t = shard.age / shard.life;
            if shard.glint {
                let size = shard.size * (t * std::f32::consts::PI).sin();
                sparkle(ink, shard.pos, size, shard.colour);
                continue;
            }
            let turn = Vec2::from_angle(shard.age * 9.0 + shard.size) * shard.size * (1.0 - t * t);
            let points = [
                shard.pos + turn,
                shard.pos - turn * 0.5 + turn.perp() * 0.6,
                shard.pos - turn * 0.5 - turn.perp() * 0.6,
            ];
            ink.convex(&points, shard.colour);
        }
        for popup in &self.popups {
            draw_popup(ink, letters, popup);
        }
    }

    /// Lights on their way to the goals, over everything else.
    pub fn draw_motes(&self, ink: &mut Ink) {
        for mote in &self.motes {
            let place = |t: f32| {
                let t = smoothstep(0.0, 1.0, t.clamp(0.0, 1.0));
                let bend = vec2(0.0, -120.0) * (t * (1.0 - t) * 4.0);
                mote.from.lerp(mote.to, t) + bend
            };
            let t = mote.age / FLIGHT;
            let tail: Vec<Vec2> = (0..6).map(|i| place(t - i as f32 * 0.035)).collect();
            ink.ribbon(&tail, |i| {
                let left = 1.0 - i as f32 / 5.0;
                (9.0 * left + 0.5, fade(mote.colour, 0.7 * left))
            });
            sparkle(ink, tail[0], 15.0, WHITE);
        }
    }
}

fn draw_flash(ink: &mut Ink, flash: &Flash, colour: Color, t: f32) {
    let left = 1.0 - t;
    match *flash {
        Flash::Beam { cell, line } => {
            let at = centre(cell);
            let far = CELL * SIDE as f32 / 2.0 + 4.0;
            let (from, to) = match line {
                Line::Across => (vec2(middle().x - far, at.y), vec2(middle().x + far, at.y)),
                Line::Down => (vec2(at.x, middle().y - far), vec2(at.x, middle().y + far)),
            };
            // Opens from the gem outwards.
            let open = smoothstep(0.0, 0.3, t);
            let (from, to) = (at.lerp(from, open), at.lerp(to, open));
            for (wide, colour) in [(58.0, fade(colour, 0.5)), (30.0, colour), (13.0, WHITE)] {
                ink.ribbon(&[from, at, to], |i| {
                    let taper = if i == 1 { 1.0 } else { 0.55 };
                    (wide * left * taper, fade(colour, left.sqrt()))
                });
            }
        }
        Flash::Burst { at } => {
            let radius = 24.0 + 130.0 * smoothstep(-0.4, 1.0, t);
            ink.ring(at, radius, 20.0 * left, fade(colour, left));
            ink.ring(at, radius * 0.72, 7.0 * left, fade(WHITE, left));
        }
        Flash::Ray { from, to } => {
            let tip = from.lerp(to, smoothstep(0.0, 0.35, t));
            ink.line(from, tip, 10.0 * left, fade(colour, 0.8 * left));
            ink.line(from, tip, 3.5 * left, fade(WHITE, left));
        }
    }
}

fn draw_popup(ink: &mut Ink, letters: &Lettering, popup: &Popup) {
    let pop = 1.0 + 0.5 * (1.0 - smoothstep(0.0, 0.14, popup.age));
    let alpha = 1.0 - smoothstep(LEAVING, GONE, popup.age);
    let size = popup.size * pop;
    let at = vec2(
        popup
            .pos
            .x
            .clamp(CORNER.x + 70.0, CORNER.x + CELL * SIDE as f32 - 70.0),
        popup.pos.y - size / 2.0 - 34.0 * popup.age,
    );
    let style = Style::new(size, fade(popup.colour, alpha))
        .weight(0.19)
        .centred();
    words::edged(ink, letters, &popup.text, at, &style);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gem_drop::levels::Goal;

    /// A game whose only goal has just been met.
    fn met(target: Target) -> World {
        let mut world = World::new(1, 1);
        world.goals = vec![Goal {
            target,
            left: 0,
            total: 1,
        }];
        world
    }

    #[test]
    fn what_meets_a_goal_sends_it_a_light_and_what_comes_after_does_not() {
        let cell = Cell { col: 2, row: 2 };
        let kind = Kind::Gem(Colour::Ruby);
        let gem = Event::Cleared {
            cell,
            kind,
            chain: 1,
        };
        let ice = Event::IceBroken { cell, left: 0 };
        let key = Event::KeyWon { cell };
        for (target, last) in [
            (Target::Gems(Colour::Ruby), gem),
            (Target::Ice, ice),
            (Target::Keys, key),
        ] {
            let world = met(target);
            let mut effects = Effects::new();
            effects.react(&last, &world);
            effects.react(&Event::GoalMet { target }, &world);
            assert_eq!(effects.motes.len(), 1, "{target:?}");
            assert_eq!(effects.lit[0], 1.0, "{target:?}");

            effects.react(&last, &world);
            assert_eq!(effects.motes.len(), 1, "{target:?} once it is met");
        }
    }
}
