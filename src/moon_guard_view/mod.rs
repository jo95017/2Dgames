//! What Moon Guard looks and sounds like.

mod actors;
mod effects;
mod front;
mod palette;
mod scene;
mod screens;
mod sound;
mod sprites;

use std::rc::Rc;

use macroquad::math::{Vec2, vec2};

use crate::moon_guard::{self, Event, Input, Invader, Kind, PODS, Phase, SHIELDS};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use actors::FLASH;
use effects::Effects;
use palette::*;
use sprites::{BLOCK, Sprites};

/// How quickly the invaders' picture catches up with a step of the march.
const CATCH_UP: f32 = 24.0;

pub struct MoonGuard {
    world: moon_guard::World,
    /// Keys tapped since the last step.
    fire: bool,
    across: f32,
    /// Whether each kind of key has been tried, so that the game can stop showing it.
    moved: bool,
    shot: bool,

    time: f32,
    /// Where each squad is drawn, which glides after where it is.
    shown: Vec<Vec2>,
    pose: usize,
    /// Seconds since the last step of the march, shot, and launch from the mothership.
    stepped: f32,
    fired: f32,
    launched: f32,
    mended: [f32; SHIELDS],
    /// Seconds for which a part of the mothership is still white.
    struck_pods: [f32; PODS.len()],
    struck_hull: f32,
    shake: f32,
    effects: Effects,
    sprites: Rc<Sprites>,
}

impl MoonGuard {
    pub fn world(&self) -> &moon_guard::World {
        &self.world
    }

    /// Where an invader is drawn.
    fn seen(&self, invader: &Invader) -> Vec2 {
        let lag = self.shown.get(invader.squad).map_or(Vec2::ZERO, |&shown| {
            shown - self.world.squads[invader.squad].at
        });
        let place = self.world.place(invader);
        if invader.is_flying() {
            place
        } else {
            place + lag
        }
    }

    /// Whether the player may still need to be shown the keys.
    fn is_new(&self) -> bool {
        self.world.wave == 1
            && !matches!(self.world.phase, Phase::Over | Phase::Down)
            && !(self.moved && self.shot)
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.moved |= input.across != 0.0;
        self.shot |= input.fire && self.world.phase == Phase::Fighting;
        self.world.step(input, STEP);

        self.time += STEP;
        self.stepped += STEP;
        self.fired += STEP;
        self.launched += STEP;
        for mended in &mut self.mended {
            *mended += STEP;
        }
        for left in self.struck_pods.iter_mut().chain([&mut self.struck_hull]) {
            *left = (*left - STEP).max(0.0);
        }
        self.shake = (self.shake - STEP * 1.6).max(0.0);
        self.effects.step(STEP);

        for event in self.world.take_events() {
            self.react(&event);
            sound::react(&event, &self.world, audio);
        }
        self.glide();
    }

    fn glide(&mut self) {
        if self.shown.len() != self.world.squads.len() {
            self.shown = self.world.squads.iter().map(|s| s.at).collect();
        }
        for (shown, squad) in self.shown.iter_mut().zip(&self.world.squads) {
            *shown += (squad.at - *shown) * (CATCH_UP * STEP).min(1.0);
        }
    }

    fn react(&mut self, event: &Event) {
        let look = World::of(self.world.wave);
        match *event {
            Event::March { .. } => {
                self.pose += 1;
                self.stepped = 0.0;
            }
            Event::Fired => self.fired = 0.0,
            Event::Destroyed { kind, at, points } => {
                let colour = look.light(kind);
                let sprite = self.sprites.invader(kind, self.pose);
                let colours = [colour, mix(colour, WHITE, 0.6)];
                self.effects.shatter(sprite, at, BLOCK, colours, 22);
                self.effects.ring(at, 34.0, colour);
                if kind == Kind::Hawk && points > 0 {
                    self.effects.note(format!("+{points}"), at, 20.0, GOLD);
                }
            }
            Event::Bared { at } => {
                let at = at + vec2(0.0, 22.0);
                self.effects.burst(at, CYAN, 12, 190.0, -20.0);
            }
            Event::Crumbled { at } => self.effects.burst(at, MINT, 7, 130.0, 10.0),
            Event::Grounded { at } => {
                self.effects
                    .burst(at, mix(look.ground, WHITE, 0.4), 5, 90.0, 60.0);
            }
            Event::Met { at } => self.effects.burst(at, WHITE, 8, 160.0, 0.0),
            Event::ShipDestroyed { at, points } => {
                let ship = &self.sprites.ship;
                self.effects.shatter(ship, at, BLOCK, [GOLD, AMBER], 34);
                self.effects.ring(at, 70.0, GOLD);
                let below = at + vec2(0.0, 24.0);
                self.effects.note(format!("+{points}"), below, 28.0, GOLD);
            }
            Event::Collected { power, at } => {
                self.effects.ring(at, 60.0, WHITE);
                self.effects.burst(at, GOLD, 14, 220.0, 60.0);
                if power == moon_guard::Power::Repair {
                    self.mended = [0.0; SHIELDS];
                }
            }
            Event::CannonLost { at } => {
                let cannon = &self.sprites.cannon[0];
                self.effects.shatter(cannon, at, BLOCK, [PALE, AMBER], 46);
                self.effects.burst(at, GOLD, 26, 330.0, 120.0);
                self.effects.ring(at, 90.0, AMBER);
                self.shake = 0.6;
            }
            Event::CannonReady => self.effects.ring(self.world.cannon.place(), 46.0, CYAN),
            Event::ThrownBack => {
                self.effects.ring(vec2(640.0, 640.0), 620.0, CYAN);
                self.shake = 0.7;
            }
            Event::Glanced { at } => self.effects.burst(at, PALE, 4, 120.0, -60.0),
            Event::PodHit { at } => {
                self.effects.burst(at, AMBER, 6, 160.0, -50.0);
                self.strike_pod(at);
            }
            Event::PodLost { at, points } => {
                let pod = &self.sprites.pod;
                self.effects.shatter(pod, at, 5.0, [AMBER, GOLD], 40);
                self.effects.ring(at, 80.0, AMBER);
                self.effects.note(format!("+{points}"), at, 26.0, GOLD);
                self.shake = 0.35;
            }
            Event::CoreHit { at } => {
                self.effects.burst(at, GOLD, 8, 190.0, -60.0);
                self.struck_hull = FLASH;
            }
            Event::Reinforced => {
                self.launched = 0.0;
                self.shown.clear();
            }
            Event::MothershipLost { at, points } => {
                let hull = &self.sprites.mothership;
                self.effects.shatter(hull, at, 6.0, [VIOLET, GOLD], 150);
                self.effects.burst(at, AMBER, 60, 480.0, 0.0);
                for (reach, colour) in [(320.0, GOLD), (220.0, WHITE), (120.0, HOT)] {
                    self.effects.ring(at, reach, colour);
                }
                self.effects.note(format!("+{points}"), at, 44.0, GOLD);
                self.shake = 1.0;
            }
            Event::WaveBegan => {
                self.shown.clear();
                self.mended = [0.3; SHIELDS];
            }
            Event::WaveCleared { points } => {
                let at = vec2(640.0, 384.0);
                self.effects.note(format!("+{points}"), at, 28.0, GOLD);
            }
            Event::Bombed { .. }
            | Event::DiveWarned { .. }
            | Event::Dived { .. }
            | Event::ShipCame
            | Event::CoreBared
            | Event::Won
            | Event::Over => {}
        }
    }

    fn strike_pod(&mut self, at: Vec2) {
        let Some(mothership) = &self.world.mothership else {
            return;
        };
        let off = |i: usize| (mothership.at.x + PODS[i] - at.x).abs();
        let nearest = (0..PODS.len()).min_by(|&a, &b| off(a).total_cmp(&off(b)));
        if let Some(pod) = nearest {
            self.struck_pods[pod] = FLASH;
        }
    }
}

impl Act for MoonGuard {
    const FOLDER: &'static str = "moon-guard";
    const SKILLS: [&'static str; 5] = ["CADET", "PILOT", "CAPTAIN", "MAJOR", "LEGEND"];
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS / A D", "MOVE"),
        ("SPACE", "FIRE - HOLD IT"),
        ("P / ESC", "PAUSE"),
        ("M", "MUTE"),
        ("F11", "FULL SCREEN"),
    ];
    const THEME: Theme = Theme {
        ink: NIGHT,
        paper: PALE,
        shade: hex(0xb7c8e6),
        accent: hex(0xd23a5e),
        lit: GOLD,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NOBODY ON WATCH YET";

    type Props = Rc<Sprites>;

    fn props(_testing: bool) -> Rc<Sprites> {
        Rc::new(Sprites::new())
    }

    fn new(level: u8, seed: u64, sprites: &Rc<Sprites>) -> Self {
        Self {
            world: moon_guard::World::new(level, seed),
            fire: false,
            across: 0.0,
            moved: false,
            shot: false,
            time: 0.0,
            shown: Vec::new(),
            pose: 0,
            stepped: 1.0,
            fired: 1.0,
            launched: 10.0,
            mended: [1.0; SHIELDS],
            struck_pods: [0.0; PODS.len()],
            struck_hull: 0.0,
            shake: 0.0,
            effects: Effects::new(),
            sprites: Rc::clone(sprites),
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.fire |= keys.fire;
        if keys.across != 0.0 {
            self.across = keys.across;
        }
        for _ in 0..steps {
            let input = Input {
                across: self.across,
                fire: self.fire,
            };
            self.fire = false;
            self.across = keys.across;
            self.step(&input, audio);
        }
        sound::follow(&self.world, audio);
    }

    fn autopilot(&self) -> Keys {
        let input = self.world.autopilot();
        Keys {
            across: input.across,
            fire: input.fire,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // The first waves go well, so that there is something to look back on.
        if self.world.wave < 4 {
            self.autopilot()
        } else {
            Keys::default()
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
        let size = 9.0 * self.shake * self.shake;
        vec2(noise(1, self.time * 22.0), noise(2, self.time * 22.0)) * size
    }

    fn draw_title(ink: &mut Ink, _: &Lettering, sprites: &Rc<Sprites>, time: f32) {
        screens::title(ink, sprites, time);
    }

    fn draw_scene(&self, ink: &mut Ink, _: &Lettering, sprites: &Rc<Sprites>) {
        let wave = self.world.wave;
        let look = World::of(wave);
        scene::sky(ink, look, self.time);
        let (at, radius) = scene::planet_spot(wave);
        scene::planet(ink, look, at, radius, wave, self.time);
        scene::moon(ink, look, moon_guard::GROUND, 1.0, self.time);
        actors::draw(self, ink, sprites);
        self.effects.draw(ink);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _: &Rc<Sprites>) {
        front::draw(self, ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, sprites: &Rc<Sprites>, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, sprites, &self.world, age);
        } else {
            screens::lost(ink, letters, sprites, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _: &Lettering, sprites: &Rc<Sprites>) {
        screens::icon(ink, sprites);
    }
}
