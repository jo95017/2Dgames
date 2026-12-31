//! The running game: from keys to the rules, and from the rules to pictures and sound.

use macroquad::math::{Vec2, vec2};

use super::effects::Effects;
use super::lands::{LANDS, Land, brush};
use super::rocket::{bubble, cracker, rocket};
use super::{captain, cat, cheese, gauges, horizon, screens, sound};
use crate::moon_cheese::autopilot::Player;
use crate::moon_cheese::{
    ARRIVING, Event, HEIGHT, Input, NAMES, Phase, ROCKET, WIDTH, World, apart,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use crate::tile_palace_view::face::{Mood, Pose};

/// Crumbs scooped up within this many seconds of each other are one run, and climb a scale.
const RUN: f32 = 1.3;

/// Seconds for lumps to swell up, and for the way to the next world to shut and open.
const SWELL: f32 = 0.7;
const JUMP: f32 = 0.38;
/// The jump shuts as the rules leave a cleared patch, 4 seconds after its last lump.
const LEAVE: f32 = 4.0 - JUMP;

/// Skies that are printed once, and those behind the title and the endings.
pub struct Props {
    pub skies: Vec<Print>,
    pub stages: screens::Stages,
}

pub struct MoonCheese {
    world: World,
    /// Flies for the captures and tests, and has always made up its mind about the next step.
    pilot: Player,
    planned: Input,
    /// Whether the fire key was tapped in a frame that ran no steps.
    tapped: bool,
    effects: Effects,
    time: f32,
    count: u32,
    run: u32,
    since_scoop: f32,
    since_shot: f32,
    since_throw: f32,
    /// How far the flame is out, and the cat's porthole is open, from 0 to 1.
    flame: f32,
    came: f32,
    /// Points for the patch that was cleared last.
    bonus: u32,
}

/// The places at which something shows: its own, and beyond any edges that it crosses.
fn places(at: Vec2, reach: f32) -> impl Iterator<Item = Vec2> {
    const NEAR: [f32; 3] = [0.0, -1.0, 1.0];
    NEAR.into_iter()
        .flat_map(|x| NEAR.map(|y| vec2(x, y)))
        .map(move |off| at + off * vec2(WIDTH, HEIGHT))
        .filter(move |at| {
            (-reach..WIDTH + reach).contains(&at.x) && (-reach..HEIGHT + reach).contains(&at.y)
        })
}

impl MoonCheese {
    /// A game that begins at a later patch, for tests and pictures.
    pub fn at_patch(level: u8, seed: u64, patch: usize) -> Self {
        Self::going_on(World::at_patch(level, seed, patch), seed)
    }

    /// Any game at all, for tests and pictures.
    pub fn going_on(world: World, seed: u64) -> Self {
        let mut pilot = Player::steady(world.skill.level, seed);
        Self {
            planned: pilot.decide(&world),
            pilot,
            world,
            tapped: false,
            effects: Effects::default(),
            time: 0.0,
            count: 0,
            run: 0,
            since_scoop: 9.0,
            since_shot: 9.0,
            since_throw: 9.0,
            flame: 0.0,
            came: 0.0,
            bonus: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn land(&self) -> &'static Land {
        &LANDS[self.world.patch - 1]
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let land = self.land();
        self.world.step(input, STEP);
        self.time += STEP;
        self.since_scoop += STEP;
        self.since_shot += STEP;
        self.since_throw += STEP;

        for event in self.world.take_events() {
            self.count += 1;
            if let Event::Scooped { .. } = event {
                self.run = if self.since_scoop < RUN {
                    self.run + 1
                } else {
                    0
                };
                self.since_scoop = 0.0;
            }
            sound::react(&event, &self.world, self.count, self.run, audio);
            let effects = &mut self.effects;
            match event {
                Event::Fired => {
                    self.since_shot = 0.0;
                    effects.fired(&self.world.rocket);
                }
                Event::Broken { at, size, points } => effects.broken(at, size, land, points),
                Event::Scooped { at, points } => effects.scooped(at, points, self.run),
                Event::Bumped { at } => effects.bumped(at, self.world.rockets as usize),
                Event::RocketReady { at } => effects.pop(at, 80.0, hex(0x90f0ff)),
                Event::CatThrew { .. } => self.since_throw = 0.0,
                Event::WoolBurst { at } => effects.pop(at, 40.0, hex(0xff4090)),
                Event::CatHit { at, points } => effects.cat_hit(at, points),
                Event::PatchCleared { points } => {
                    self.bonus = points;
                    effects.cleared(self.world.rocket.at);
                }
                Event::PatchBegan | Event::CatCame | Event::CatLeft | Event::Won | Event::Over => {}
            }
        }

        let world = &self.world;
        let pushing = world.is_flying() && world.rocket.thrusting;
        if pushing && ((self.time / STEP).round() as u32).is_multiple_of(3) {
            self.effects.thrust(&world.rocket);
        }
        let toward = |now: f32, on: bool, speed: f32| {
            (now + if on { speed } else { -speed } * STEP).clamp(0.0, 1.0)
        };
        self.flame = toward(self.flame, pushing, 9.0);
        self.came = toward(self.came, world.cat.is_some(), 4.0);
        self.effects.step(STEP);
        self.planned = self.pilot.decide(&self.world);
    }

    /// How the captain is taking it.
    fn his_pose(&self) -> Pose {
        let world = &self.world;
        let from = world.rocket.at;
        let lumps = world
            .lumps
            .iter()
            .map(|lump| (apart(from, lump.at), lump.size.radius()));
        let wools = world.wools.iter().map(|wool| (apart(from, wool.at), 10.0));
        let near = lumps
            .chain(wools)
            .map(|(to, radius)| (to, to.length() - radius - ROCKET))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let (to, room) = near.unwrap_or((Vec2::X, 999.0));
        let mood = match world.phase {
            Phase::Won | Phase::Cleared => Mood::Glad,
            Phase::Over => Mood::Wince,
            Phase::Floating if world.phase_time < 0.7 => Mood::Shock,
            Phase::Floating => Mood::Calm,
            _ if self.since_scoop < 0.7 => Mood::Glad,
            _ if room < 55.0 => Mood::Shock,
            _ if room < 150.0 || world.rocket.thrusting => Mood::Keen,
            _ => Mood::Calm,
        };
        let look = to.normalize_or_zero() * vec2(1.0, -1.0);
        Pose {
            mood,
            look,
            time: self.time,
            hands: captain::REST,
        }
    }

    fn cats_pose(&self) -> Pose {
        let at = self.world.cat.map_or(vec2(1_214.0, 146.0), |cat| cat.at);
        let look = apart(at, self.world.rocket.at).normalize_or_zero() * vec2(1.0, -1.0);
        let mut hands = cat::plotting(self.time);
        if self.since_throw < 0.3 {
            hands[1] = vec2(-46.0, 62.0);
        }
        let gloats = matches!(self.world.phase, Phase::Floating | Phase::Over);
        Pose {
            mood: if gloats { Mood::Laugh } else { Mood::Calm },
            look,
            time: self.time,
            hands,
        }
    }

    fn draw_lumps(&self, ink: &mut Ink) {
        let (world, land) = (&self.world, self.land());
        let lamp = land.lamp();
        let grow = if world.phase == Phase::Arriving {
            let t = (world.phase_time / SWELL).min(1.0);
            // A little too far, and back.
            1.0 - (1.0 - t).powi(2) * (1.0 - 2.4 * t)
        } else {
            1.0
        };
        for lump in &world.lumps {
            let radius = lump.size.radius() * grow;
            for at in places(lump.at, radius * 1.15 + 4.0) {
                let cut = cheese::Cut {
                    at,
                    radius,
                    size: lump.size,
                    angle: lump.angle,
                    id: lump.id,
                };
                cut.draw(ink, land, &lamp);
            }
        }
    }

    fn draw_rocket(&self, ink: &mut Ink) {
        let world = &self.world;
        let lamp = self.land().lamp();
        let craft = &world.rocket;
        if !world.is_flying() {
            self.draw_parachute(ink);
            return;
        }
        let kick = 5.0 * (1.0 - self.since_shot / 0.12).max(0.0);
        let pose = self.his_pose();
        let left = match world.phase {
            Phase::Arriving => ARRIVING - world.phase_time + 1.0,
            _ => craft.safe,
        };
        for at in places(craft.at, 60.0) {
            if left > 0.0 {
                bubble(ink, at, left, self.time, true);
            }
            let mut pen = brush(ink, lamp, at - craft.nose() * kick, 1.12);
            pen.place.angle = -craft.angle;
            rocket(&mut pen, &pose, self.flame);
            if left > 0.0 {
                bubble(ink, at, left, self.time, false);
            }
        }
    }

    /// Up he goes, and then down, with a cup of tea.
    fn draw_parachute(&self, ink: &mut Ink) {
        let age = self.world.phase_time;
        let up = 62.0 * (1.0 - (1.0 - (age / 0.5).min(1.0)).powi(2));
        let down = 34.0 * (age - 0.5).max(0.0);
        let sway = 14.0 * (age * 2.0).sin();
        let at = self.world.rocket.at + vec2(sway, down - up);
        let open = ((age - 0.35) / 0.3).clamp(0.0, 1.0);
        for at in places(at, 110.0) {
            let mut pen = brush(ink, self.land().lamp(), at, 0.56);
            captain::parachute(&mut pen, self.time, open);
        }
    }

    /// Bars of light that shut over one sky and open on the next. `shut` is from 0 to 1.
    fn draw_jump(&self, ink: &mut Ink, shut: f32) {
        if shut <= 0.0 {
            return;
        }
        let sky = &self.land().sky;
        const BARS: usize = 9;
        for k in 0..BARS {
            let wide = (WIDTH + 260.0) / BARS as f32;
            let x = -130.0 + wide * (k as f32 + 0.5);
            let half = wide * 0.53 * (shut * 1.5 - 0.5 * (k % 3) as f32 / 2.0).clamp(0.0, 1.0);
            let paint = [sky[1], GOLD, sky[3], gauges::PAPER, sky[2]][k % 5];
            ink.convex(
                &[
                    vec2(x - half + 90.0, -20.0),
                    vec2(x + half + 90.0, -20.0),
                    vec2(x + half - 90.0, HEIGHT + 20.0),
                    vec2(x - half - 90.0, HEIGHT + 20.0),
                ],
                paint,
            );
        }
    }
}

impl Act for MoonCheese {
    const FOLDER: &'static str = "moon-cheese";
    const START: &'static str = "BLAST OFF";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("LEFT RIGHT", "TURN"),
        ("UP", "THRUST"),
        ("SPACE", "FIRE CRACKERS"),
        ("P", "PAUSE"),
        ("W A D", "FLY TOO"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: gauges::PAPER,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: hex(0xe02048),
        lit: GOLD,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NO MOUSE YET";

    type Props = Props;

    fn props(_testing: bool) -> Props {
        Props {
            skies: horizon::all(),
            stages: screens::Stages::new(),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_patch(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        let mut input = Input {
            turn: keys.across,
            thrust: keys.upward > 0.0,
            fire: keys.fire || self.tapped,
        };
        self.tapped = steps == 0 && input.fire;
        for _ in 0..steps {
            self.step(&input, audio);
            input.fire = keys.fire;
        }
        sound::engine(&self.world, audio);
    }

    fn autopilot(&self) -> Keys {
        Keys {
            across: self.planned.turn,
            upward: f32::from(u8::from(self.planned.thrust)),
            fire: self.planned.fire,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Full speed ahead, and hope.
        Keys {
            upward: 1.0,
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
        let size = self.effects.shake * self.effects.shake * 11.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, &props.stages, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let lamp = self.land().lamp();
        ink.print(&props.skies[world.patch - 1]);
        let (his, cats) = (self.his_pose(), self.cats_pose());
        gauges::draw(ink, letters, world, lamp, (&his, &cats), self.came);
        self.draw_lumps(ink);

        if let Some(saucer) = &world.cat {
            let tilt = 0.12 * (saucer.age * 1.7).sin();
            let mut pen = brush(ink, lamp, saucer.at, 1.0);
            pen.place.angle = tilt;
            cat::shadow(&mut pen);
            cat::saucer(&mut pen, &cats, 0.5 + 0.5 * (self.time * 5.0).sin());
        }
        for crumb in &world.crumbs {
            if cheese::shows(crumb.left) {
                for at in places(crumb.at, 20.0) {
                    cheese::crumb(ink, lamp, at, self.time);
                }
            }
        }
        for wool in &world.wools {
            for at in places(wool.at, 50.0) {
                cat::wool(ink, lamp, at, wool.velocity, self.time);
            }
        }
        for shot in &world.crackers {
            for at in places(shot.at, 34.0) {
                cracker(ink, at, shot.velocity, self.time);
            }
        }
        let shut = match world.phase {
            Phase::Cleared => (world.phase_time - LEAVE) / JUMP,
            Phase::Arriving if world.patch > 1 && self.time > JUMP * 2.0 => {
                1.0 - world.phase_time / JUMP
            }
            _ => 0.0,
        };
        self.draw_jump(ink, shut.min(1.0));
        self.effects.draw(ink, lamp);
        self.draw_rocket(ink);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _props: &Props) {
        gauges::banner(ink, letters, &self.world, self.bonus);
        self.effects.draw_words(ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &props.stages, &self.world, age);
        } else {
            screens::lost(ink, letters, &props.stages, &self.world, age);
        }
        // Fades up from the dark of space.
        let dark = (1.0 - age / 0.4).max(0.0);
        ink.rect(
            -20.0,
            -20.0,
            1_320.0,
            760.0,
            crate::shared::ink::fade(SOOT, dark),
        );
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _props: &Props) {
        screens::icon(ink);
    }
}
