//! A game in play: turns keys into the rules' input, and the rules' world into pictures.

use macroquad::prelude::{Vec2, vec2};

use super::effects::{Effects, puddle, star};
use super::palette::*;
use super::plate::{Pose, plate};
use super::screens::{self, Tally};
use super::sketch::{Mood, Pen, pop, shadow};
use super::table::{self, Cloth};
use super::{cake, foods, gauges, sound};
use crate::clean_plate::{Event, Food, Input, Kind, LANE, Phase, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Place};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// Seconds between the end of a game and its last screen.
const WON_LINGER: f32 = 3.2;
const LOST_LINGER: f32 = 2.2;

/// Seconds for which signs beside the food say what to do, at the gentle skills.
const HINT_TIME: f32 = 26.0;

/// Long enough ago that nothing of it still shows.
const LONG_AGO: f32 = 10.0;

/// Seconds since things that show on the plate for a moment.
struct Since {
    catch: f32,
    crack: f32,
    fire: f32,
    waste: f32,
    rise: f32,
}

pub struct CleanPlate {
    world: World,
    effects: Effects,
    /// Space was tapped since the last step.
    tapped: bool,
    cloths: Vec<Cloth>,
    since: Since,
    shake: f32,
    tally: Tally,
}

impl CleanPlate {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let pile = self.world.plate.pile.clone();
        self.world.step(input, STEP);
        for event in self.world.take_events() {
            self.effects.react(&event, &self.world, &pile);
            self.tally.count(&event);
            sound::play(&event, &self.world, audio);
            self.react(&event);
        }

        self.effects.update(STEP);
        self.shake = (self.shake - STEP * 2.4).max(0.0);
        let since = &mut self.since;
        for age in [
            &mut since.catch,
            &mut since.crack,
            &mut since.fire,
            &mut since.waste,
            &mut since.rise,
        ] {
            *age += STEP;
        }
        if self.world.phase == Phase::Won && ((self.world.ended * 60.0) as u32).is_multiple_of(24) {
            let x = LANE.0 + 120.0 + 540.0 * (self.world.ended * 7.3).sin().abs();
            self.effects.confetti(vec2(x, 180.0), 14);
        }
    }

    fn react(&mut self, event: &Event) {
        match event {
            Event::Caught { .. } | Event::Banked { .. } => self.since.catch = 0.0,
            Event::Cracked { .. } => {
                self.since.crack = 0.0;
                self.shake = 1.0;
            }
            Event::TierDown { .. } => self.shake = 0.7,
            Event::Fired { .. } => self.since.fire = 0.0,
            Event::Wasted { .. } | Event::Toppled { .. } => self.since.waste = 0.0,
            Event::RunGrew { .. } => self.since.rise = 0.0,
            Event::CourseBegan(course) => self.lay(Look::of(*course)),
            Event::CakeArrived => self.lay(Look::wedding()),
            _ => {}
        }
    }

    /// Brings a new cloth in behind the one on the table.
    fn lay(&mut self, look: Look) {
        // Breakfast's is already there when the game opens.
        if self
            .cloths
            .last()
            .is_some_and(|top| top.look.hem == look.hem)
        {
            return;
        }
        self.cloths.push(Cloth {
            look,
            from: self.world.slid,
        });
        if self.cloths.len() > 3 {
            self.cloths.remove(0);
        }
    }

    fn mood(&self) -> Mood {
        let world = &self.world;
        let at = world.plate.pos;
        let near = |food: &&Food| {
            food.kind.is_treat()
                && (food.pos.x - at.x).abs() < 80.0
                && (0.0..210.0).contains(&(at.y - food.pos.y))
        };
        if world.phase == Phase::Won {
            Mood::Joy
        } else if self.since.crack < 0.9 {
            Mood::Hurt
        } else if self.since.waste < 0.6 {
            Mood::Worried
        } else if self.since.catch < 0.4 {
            Mood::Joy
        } else if world.plate.shielded == 0.0 && world.foods.iter().any(|f| near(&f)) {
            Mood::Gasp
        } else if world.plate.lean.abs() > 0.5 {
            Mood::Worried
        } else {
            Mood::Happy
        }
    }

    /// Where the plate's eyes turn: to whatever is nearest above it.
    fn gaze(&self) -> Vec2 {
        let at = self.world.plate.pos;
        self.world
            .foods
            .iter()
            .map(|food| food.pos - at)
            .filter(|gap| gap.y < 0.0)
            .min_by(|a, b| a.length().total_cmp(&b.length()))
            .map_or(Vec2::ZERO, |gap| vec2(gap.x, -gap.y) / 160.0)
    }

    fn draw_plate(&self, ink: &mut Ink) {
        let world = &self.world;
        if world.phase == Phase::Lost {
            return;
        }
        let since = &self.since;
        let at = world.plate.pos;
        shadow(ink, at + vec2(0.0, 46.0), 60.0);

        let bounce = (-since.catch * 8.0).exp() * (since.catch * 26.0).cos() * 0.13;
        let kick = (-since.fire * 16.0).exp();
        let fresh = pop((since.crack - 0.12).max(0.0) * 2.6);
        let dance = if world.phase == Phase::Won {
            (world.ended * 9.0).sin()
        } else {
            0.0
        };
        let place = Place::new(at + vec2(0.0, 7.0 * kick - 16.0 * dance.abs()))
            .turned(-world.plate.vel.x / 440.0 * 0.13 + 0.16 * dance)
            .scaled(fresh * (1.0 + bounce), fresh * (1.0 - bounce - 0.05 * kick));
        let held = world
            .plate
            .pile
            .len()
            .saturating_sub(self.effects.arriving());
        let pose = Pose {
            mood: self.mood(),
            look: self.gaze(),
            pile: &world.plate.pile[..held],
            lean: world.plate.lean,
            mended: false,
        };
        plate(&mut Pen::with(ink, place), &pose);

        // A new plate shines for as long as nothing can crack it.
        if world.plate.shielded > 0.0 && world.phase != Phase::Won {
            for i in 0..6 {
                let turn = world.time * 3.0 + i as f32 * 1.047;
                let off = Vec2::from_angle(turn) * vec2(82.0, 64.0);
                let size = 9.0 * (world.plate.shielded * 2.0).min(1.0);
                star(&mut Pen::new(ink, at + off), size);
            }
        }
    }

    fn draw_food(&self, ink: &mut Ink, food: &Food) {
        let world = &self.world;
        let beat = food.serial as f32 * 1.7 + food.age * 7.0;
        shadow(ink, food.pos + vec2(0.0, 36.0), 24.0);

        let mut squash = 0.05 * beat.sin();
        let mut turn = 0.09 * (beat * 0.5).sin();
        let mut size = 1.0;
        match food.kind {
            Kind::Doughnut => {
                turn = -food.goal / 33.0;
                squash = 0.0;
            }
            Kind::Jelly => {
                squash = if food.bins < 2 {
                    size = 0.84;
                    0.16 * (food.age * 19.0).sin()
                } else {
                    0.09 * (food.age * 8.0).sin()
                };
                turn = 0.1 * (food.age * 4.0).cos();
            }
            // A pod shakes harder and harder before it bursts.
            Kind::PeaPod => {
                let ripe = 1.0 - ((food.bursts_at - food.pos.y) / 130.0).clamp(0.0, 1.0);
                turn += 0.2 * ripe * (food.age * 38.0).sin();
                size = 1.0 + 0.14 * ripe;
            }
            _ => {}
        }
        let mood = if food.kind.is_treat() {
            Mood::Cheeky
        } else if food.pos.distance(world.plate.pos) < 190.0 {
            Mood::Joy
        } else {
            Mood::Happy
        };
        let gap = world.plate.pos - food.pos;
        let look = vec2(gap.x, -gap.y) / 200.0;
        let melt = if food.melted { 1.0 } else { 0.0 };
        let place = Place::new(food.pos)
            .turned(turn)
            .scaled(size * (1.0 + squash), size * (1.0 - squash));
        foods::food(&mut Pen::with(ink, place), food.kind, mood, look, melt);
    }
}

impl Act for CleanPlate {
    const FOLDER: &'static str = "clean-plate";
    const SKILLS: [&'static str; 5] = ["NIBBLE", "SNACK", "MEAL", "FEAST", "BANQUET"];
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS / WASD", "GLIDE"),
        ("SPACE", "FIRE A BIN"),
        ("P / ESC", "PAUSE"),
        ("M", "MUTE"),
        ("F11", "FULL SCREEN"),
    ];
    const THEME: Theme = Theme {
        ink: INK,
        paper: CREAM,
        shade: SHADE,
        accent: TOMATO,
        lit: SUN,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NOBODY HAS DINED YET";

    type Props = ();

    fn props(_testing: bool) {}

    fn new(level: u8, seed: u64, (): &()) -> Self {
        Self {
            world: World::new(level, seed),
            effects: Effects::default(),
            tapped: false,
            cloths: vec![Cloth {
                look: Look::of(crate::clean_plate::Course::Breakfast),
                // The first cloth already covers the whole table.
                from: -2_000.0,
            }],
            since: Since {
                catch: LONG_AGO,
                crack: LONG_AGO,
                fire: LONG_AGO,
                waste: LONG_AGO,
                rise: LONG_AGO,
            },
            shake: 0.0,
            tally: Tally::default(),
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.tapped |= keys.space;
        for _ in 0..steps {
            let input = Input {
                across: keys.across,
                upward: keys.upward,
                fire: keys.fire,
                tap: std::mem::take(&mut self.tapped),
            };
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = self.world.autopilot();
        Keys {
            across: input.across,
            upward: input.upward,
            fire: input.fire,
            space: input.tap,
            ..Keys::default()
        }
    }

    /// Runs into every treat it can reach.
    fn give_up(&self) -> Keys {
        let at = self.world.plate.pos;
        let across = self
            .world
            .foods
            .iter()
            .filter(|food| food.kind.is_treat() && food.pos.y < at.y)
            .max_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
            .map_or(0.0, |food| ((food.pos.x - at.x) / 20.0).clamp(-1.0, 1.0));
        Keys {
            across,
            ..Keys::default()
        }
    }

    fn is_finished(&self) -> bool {
        let linger = if self.is_won() {
            WON_LINGER
        } else {
            LOST_LINGER
        };
        self.world.is_over() && self.world.ended > linger
    }

    fn is_won(&self) -> bool {
        self.world.phase == Phase::Won
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        let size = self.shake * self.shake * 9.0;
        let time = self.world.time * 22.0;
        vec2(noise(1, time), noise(2, time)) * size
    }

    fn draw_title(ink: &mut Ink, _: &Lettering, (): &(), time: f32) {
        screens::title(ink, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        let world = &self.world;
        table::draw(ink, &self.cloths, world.slid);
        for wet in &world.puddles {
            puddle(ink, wet.pos, wet.age);
        }

        if let Some(lunchbox) = &world.lunchbox {
            let (lid, squash) = match lunchbox.full {
                // It waits for the last vegetable, then snaps shut.
                Some(age) => {
                    let shut = ((age - 0.55) * 9.0).clamp(0.0, 1.0);
                    let jolt = (-(age - 0.62).max(0.0) * 7.0).exp() * shut;
                    (1.0 - shut, jolt * 0.2 * (age * 30.0).cos())
                }
                None => (0.85 + 0.15 * (world.time * 5.0).sin(), 0.0),
            };
            shadow(ink, lunchbox.pos + vec2(0.0, 38.0), 56.0);
            let place = Place::new(lunchbox.pos).scaled(1.0 + squash, 1.0 - squash);
            foods::lunchbox(&mut Pen::with(ink, place), lid, Mood::Joy);
        }

        for food in &world.foods {
            self.draw_food(ink, food);
        }
        if let Some(mouse) = &world.mouse {
            shadow(ink, mouse.pos + vec2(0.0, 24.0), 32.0);
            let place = Place::new(mouse.pos).scaled(1.15 * mouse.way, 1.15);
            foods::mouse(&mut Pen::with(ink, place), mouse.age, mouse.carries);
        }
        if let Some(boss) = &world.cake {
            let gap = world.plate.pos - boss.pos;
            cake::draw(ink, boss, vec2(gap.x, -gap.y) / 200.0);
        }
        for bin in &world.bins {
            let stretch = 1.0 + 0.25 * (-bin.age * 9.0).exp();
            let size = 1.1 * (0.5 + 5.0 * bin.age).min(1.0);
            let place = Place::new(bin.pos)
                .turned(0.12 * (bin.age * 20.0).sin())
                .scaled(size / stretch, size * stretch);
            foods::bin(&mut Pen::with(ink, place), 1.0, Mood::Happy);
        }

        self.draw_plate(ink);
        if world.skill.level <= 2 && world.time < HINT_TIME {
            for food in &world.foods {
                gauges::hint(ink, food.pos, food.kind);
            }
        }
        self.effects.draw(ink, letters, world);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        gauges::draw(ink, letters, &self.world, self.since.rise);
        gauges::banner(ink, letters, &self.world);
        gauges::lesson(ink, &self.world);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, (): &(), age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.tally, self.score(), age);
        } else {
            screens::lost(ink, letters, &self.tally, self.score(), age);
        }
    }

    fn draw_icon(ink: &mut Ink, _: &Lettering, (): &()) {
        screens::icon(ink);
    }
}
