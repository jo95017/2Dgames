//! The running game: from keys to the rules, and from the rules to pictures and sound.

use macroquad::math::{Vec2, vec2};

use super::animals::{barrow, dog, geese, tractor};
use super::effects::Effects;
use super::kitten::{Mood, Pose, coat_of, kitten, stars};
use super::land::{self, Atlas, pen, row_y};
use super::palette::{CORAL, NIGHT, PAPER, SOOT, WHITE, palette};
use super::river::{log, pad, turtle};
use super::{panel, screens, sound};
use crate::river_hop::autopilot::Player;
use crate::river_hop::{
    BASKETS, Event, HOME, HOP, Hop, Input, Kind, MIDDLE, Mishap, NAMES, Phase, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::{Keys, Way};
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::{STEP, WIDTH};

/// Seconds a kitten stands before it looks round at us.
const BORED: f32 = 1.6;
/// How far below the middle of a row things stand.
const STAND: f32 = 23.0;

pub struct RiverHop {
    world: World,
    seed: u64,
    effects: Effects,
    /// A key pressed since the last step.
    waiting: Option<Hop>,
    /// Which kitten is in each basket.
    sleepers: [Option<usize>; BASKETS],
    time: f32,
}

fn hop_of(way: Way) -> Hop {
    match way {
        Way::Up => Hop::Up,
        Way::Down => Hop::Down,
        Way::Left => Hop::Left,
        Way::Right => Hop::Right,
    }
}

fn way_of(hop: Hop) -> Way {
    match hop {
        Hop::Up => Way::Up,
        Hop::Down => Way::Down,
        Hop::Left => Way::Left,
        Hop::Right => Way::Right,
    }
}

impl RiverHop {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn asleep(&self) -> usize {
        self.sleepers.iter().flatten().count()
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.world.step(input, STEP);
        self.time += STEP;
        for event in self.world.take_events() {
            self.effects.react(&event, &self.world);
            sound::react(&event, &self.world, audio);
            match event {
                Event::FarmStarted => self.sleepers = [None; BASKETS],
                Event::Home { basket, .. } => self.sleepers[basket] = Some(self.asleep()),
                _ => {}
            }
        }
        self.effects.step(STEP);
    }

    /// Everything that moves along one row.
    fn row(&self, ink: &mut Ink, row: usize) {
        let now = self.world.farm_time;
        let colours = palette(self.world.farm);
        let foot = row_y(row as f32) + STAND;
        let lands = self.world.lands();
        if row == MIDDLE {
            if let Some((x, way)) = lands.dog(now) {
                ink.ellipse(vec2(x + 6.0, foot), vec2(36.0, 7.0), fade(SOOT, 0.32));
                let mut pen = pen(ink, colours, vec2(x, foot), way, 1.0);
                dog(&mut pen, x * way, self.time);
            }
            return;
        }
        let Some(lane) = lands.lane(row) else { return };
        let way = lane.speed.signum();
        // What is about to come up shows before it can carry anyone.
        let soon: Vec<f32> = lane.things(now + 0.45).map(|(_, under)| under).collect();
        for (k, (left, under)) in lane.things(now).enumerate() {
            if left > WIDTH + 12.0 || left + lane.long < -12.0 {
                continue;
            }
            let middle = left + lane.long / 2.0;
            let bob = if lane.kind.floats() {
                1.2 * (self.time * 1.7 + k as f32 * 2.1 + row as f32).sin()
            } else {
                0.0
            };
            let shadow = if lane.kind.floats() { 0.26 } else { 0.32 };
            ink.convex(
                &[
                    vec2(left + 6.0, foot - 5.0),
                    vec2(left + lane.long + 4.0, foot - 5.0),
                    vec2(left + lane.long + 10.0, foot + 1.0),
                    vec2(left + lane.long, foot + 6.0),
                    vec2(left + 14.0, foot + 6.0),
                    vec2(left + 6.0, foot + 1.0),
                ],
                fade(SOOT, if under > 0.0 { 0.0 } else { shadow }),
            );
            let mut pen = pen(ink, colours, vec2(middle, foot + bob), way, 1.0);
            let gone = (lane.speed * now).abs();
            match lane.kind {
                Kind::Tractor => tractor(&mut pen, gone, self.time + k as f32),
                Kind::Geese => geese(&mut pen, gone),
                Kind::Barrow => barrow(&mut pen, gone),
                Kind::LongLog | Kind::ShortLog => log(&mut pen, lane.long, k + 7 * row),
                Kind::LilyPads | Kind::Turtles => {
                    let each = if lane.kind == Kind::LilyPads {
                        62.0
                    } else {
                        58.0
                    };
                    let count = (lane.long / each).round() as usize;
                    let place = pen.place;
                    for n in 0..count {
                        let x = each * (n as f32 + 0.5) - lane.long / 2.0;
                        pen.place.at = place.apply(vec2(x, 0.0));
                        if !(-32.0..WIDTH + 32.0).contains(&pen.place.at.x) {
                            continue;
                        }
                        if lane.kind == Kind::LilyPads {
                            pad(&mut pen, (n + k) % 3 == 0);
                        } else {
                            let rising = under >= 1.0 && soon[k] < 1.0;
                            let depth = if rising { 0.7 } else { under };
                            let time = self.time + 0.6 * n as f32;
                            turtle(&mut pen, depth, colours.water[3], time);
                        }
                    }
                }
            }
        }
    }

    /// The row whose things the kitten is drawn in front of, if it is about.
    fn kitten_row(&self) -> Option<usize> {
        let world = &self.world;
        let shown = matches!(
            world.phase,
            Phase::Arriving | Phase::Hopping | Phase::Trouble | Phase::Lost
        );
        let row = world.kitten.row;
        shown.then_some(if world.in_air() {
            row.min(world.kitten.from.0)
        } else {
            row
        })
    }

    fn kitten(&self, ink: &mut Ink) {
        let world = &self.world;
        let colours = palette(world.farm);
        let coat = coat_of(self.asleep());
        let here = vec2(world.kitten.x, row_y(world.kitten.row as f32) + STAND - 3.0);

        if matches!(world.phase, Phase::Trouble | Phase::Lost) {
            self.sorry(ink, here);
            return;
        }
        let t = 1.0 - world.kitten.air / HOP;
        let (row, x) = world.kitten.from;
        let from = vec2(x, row_y(row as f32) + STAND - 3.0);
        let (at, high) = if world.in_air() {
            (from.lerp(here, t), 30.0 * (t * std::f32::consts::PI).sin())
        } else {
            (here, 0.0)
        };
        let small = 1.0 - high / 90.0;
        ink.ellipse(
            at + vec2(4.0, 1.0),
            vec2(23.0, 6.0) * small,
            fade(SOOT, 0.38),
        );
        let bored = !world.in_air() && world.still > BORED;
        let faces = if bored || world.phase == Phase::Arriving {
            Hop::Down
        } else {
            world.kitten.faces
        };
        let pose = Pose {
            faces,
            hop: world.in_air().then_some(t),
            mood: Mood::Calm,
            time: self.time,
        };
        let way = if faces == Hop::Left { -1.0 } else { 1.0 };
        let at = at - vec2(0.0, high);
        kitten(&mut pen(ink, colours, at, way, 1.0), coat, &pose);
    }

    /// The kitten after a mishap: dizzy, wet or asleep, and never hurt.
    fn sorry(&self, ink: &mut Ink, here: Vec2) {
        let world = &self.world;
        let colours = palette(world.farm);
        let coat = coat_of(self.asleep());
        let age = if world.phase == Phase::Lost {
            2.0
        } else {
            world.phase_time
        };
        let at = vec2(here.x.clamp(40.0, WIDTH - 40.0), here.y);
        match world.mishap {
            Mishap::Splash => {
                // It comes up again, with only its head out.
                if age < 0.35 {
                    return;
                }
                let bob = 2.5 * (self.time * 4.0).sin();
                let mut pen = pen(ink, colours, at + vec2(0.0, bob + 22.0), 1.0, 1.0);
                let pose = Pose::sitting(Mood::Cross, self.time);
                super::kitten::face(&mut pen, coat, vec2(0.0, 38.0), &pose);
                let ripple = at + vec2(0.0, 2.0);
                ink.ellipse(ripple, vec2(36.0, 7.0), colours.water[3]);
                ink.ellipse(ripple - vec2(0.0, 3.0), vec2(30.0, 2.6), fade(WHITE, 0.8));
            }
            Mishap::Late => {
                ink.ellipse(at + vec2(4.0, 1.0), vec2(30.0, 7.0), fade(SOOT, 0.38));
                super::kitten::curled(&mut pen(ink, colours, at, 1.0, 1.15), coat, self.time);
            }
            Mishap::Bump(_) | Mishap::Dog => {
                let high = (age * 7.0).sin().max(0.0) * 46.0 * f32::from(u8::from(age < 0.45));
                ink.ellipse(at + vec2(4.0, 1.0), vec2(23.0, 6.0), fade(SOOT, 0.38));
                let place = at - vec2(0.0, high);
                let pose = Pose::sitting(Mood::Dizzy, self.time);
                kitten(&mut pen(ink, colours, place, 1.0, 1.0), coat, &pose);
                stars(ink, place - vec2(0.0, 74.0), self.time);
            }
        }
    }
}

impl Act for RiverHop {
    const FOLDER: &'static str = "river-hop";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "HOP"),
        ("W A S D", "HOP TOO"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PAPER,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: CORAL,
        lit: hex(0xffa060),
        bright: WHITE,
    };

    type Props = Atlas;

    fn props(_testing: bool) -> Atlas {
        Atlas::new()
    }

    fn new(level: u8, seed: u64, _: &Atlas) -> Self {
        Self {
            world: World::new(level, seed),
            seed,
            effects: Effects::default(),
            waiting: None,
            sleepers: [None; BASKETS],
            time: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        // One press is one hop, however long the key is held.
        self.waiting = keys.way.map(hop_of).or(self.waiting);
        for _ in 0..steps {
            let hop = self.waiting.take();
            self.step(&Input { hop }, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = Player::steady(self.world.skill.level, self.seed).decide(&self.world);
        Keys {
            way: input.hop.map(way_of),
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Hops up without looking.
        Keys {
            way: (!self.world.in_air()).then_some(Way::Up),
            ..Keys::default()
        }
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.phase == Phase::Won
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        let size = self.effects.shake * self.effects.shake * 6.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, _: &Atlas, time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, atlas: &Atlas) {
        let farm = self.world.farm;
        atlas.draw(ink, farm, self.time);
        self.effects.draw_low(ink);
        let kitten = self.kitten_row();
        for row in (0..=HOME).rev() {
            if row == HOME {
                land::baskets(ink, palette(farm), &self.sleepers, self.time);
            }
            self.row(ink, row);
            if kitten == Some(row) {
                self.kitten(ink);
            }
        }
        land::weather(ink, farm, self.time);
        self.effects.draw(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _: &Atlas) {
        panel::strip(ink, letters, &self.world, self.time);
        panel::sign(ink, letters, &self.world);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, _: &Atlas, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _: &Atlas) {
        screens::icon(ink);
    }
}
