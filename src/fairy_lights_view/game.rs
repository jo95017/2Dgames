//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::beetle::{self, State, beetle};
use super::effects::{Effects, leaves};
use super::folk;
use super::gauges::{Gauges, LOG, log, on_hint};
use super::lamp::{self, Cable, GLOBE, Humour, Lamp, cable, glove, knot, lamp};
use super::palette::{CORAL, GOLD, MINT, NIGHT, Nest, PAPER, SOOT, STEEL, WARM, WHITE, pen};
use super::screens;
use super::sound::{self, Chimes};
use super::villages::{Glow, NAMES as VILLAGE_NAMES, Village};
use crate::fairy_lights::autopilot::Player;
use crate::fairy_lights::{
    ARRIVING, BULB, Event, FIELD, Input, LIT, NAMES, Phase, SPENT, VILLAGES, Way, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::raised;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::{STEP, WIDTH};

/// The top left corner of the field in the picture.
pub const CORNER: Vec2 = vec2(80.0, 42.0);

/// More presses than this in one frame are a cat on the keyboard.
const QUEUE: usize = 8;

/// Seconds that the leaves take to open or shut.
const LEAVES: f32 = 0.4;
/// The rules show the last scene for this long before an ending.
const ENDING: f32 = 2.0;

/// Seconds that a lamp is in the air when a tangle is thrown down, and between two of them.
const THROWN: f32 = 0.6;

/// Seconds for which an old lamp shakes its head.
const REFUSES: f32 = 0.6;

/// Where the beetle stands while he works, and where he dances.
const BENCH: Vec2 = vec2(72.0, 712.0);
const STAGE: Vec2 = vec2(150.0, 628.0);
const SMALL: f32 = 0.7;

/// Seconds that somebody may look at the first tangle before the glove shows what to do.
const PATIENCE: f32 = 2.2;

/// Everything that is drawn once and kept.
pub struct Props {
    pub villages: Vec<Village>,
    pub log: Print,
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Choose(Way),
    Grab,
    Hint,
    Down(Vec2),
    Up(Vec2),
}

pub struct FairyLights {
    world: World,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Press>,
    /// Whether the mouse's button is down, once everything that waits has been answered, and
    /// as the rules know it.
    holding: bool,
    button: bool,
    pointer: Vec2,
    /// Whether the keys were used last, and not the mouse.
    keyed: bool,
    /// Where lamps are drawn. They slide to where they are.
    shown: Vec<Vec2>,
    /// How bright each lamp and each wire is, and how long ago the wire was lit.
    glows: Vec<f32>,
    wires: Vec<(f32, f32)>,
    /// A move that the glove can show, for whoever has never played.
    lesson: Option<(usize, Vec2)>,
    refused: Option<(usize, f32)>,
    /// How the last move went, and how long ago: 1 is well, and -1 is badly.
    verdict: (f32, f32),
    /// Wires that were lit before the lamp in the hand was picked up.
    before: usize,
    /// Whether this tangle came with a new village, and not with a new fuse.
    fresh: bool,
    last: Vec2,
    points: u32,
    count: u32,
    chimes: Chimes,
    effects: Effects,
    time: f32,
    pilot: RefCell<Player>,
    hopeless: RefCell<Player>,
}

impl FairyLights {
    /// A game that begins at a later village, for tests and pictures.
    pub fn at_village(level: u8, seed: u64, number: usize) -> Self {
        let mut game = Self {
            world: World::at_village(level, seed, number),
            waiting: VecDeque::new(),
            holding: false,
            button: false,
            pointer: FIELD / 2.0,
            keyed: true,
            shown: Vec::new(),
            glows: Vec::new(),
            wires: Vec::new(),
            lesson: None,
            refused: None,
            verdict: (0.0, 9.0),
            before: 0,
            fresh: true,
            last: FIELD / 2.0,
            points: 0,
            count: 0,
            chimes: Chimes::default(),
            effects: Effects::default(),
            time: 0.0,
            pilot: RefCell::new(Player::steady(level, seed)),
            hopeless: RefCell::new(Player::hopeless(seed)),
        };
        game.lay_out();
        game
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Gets ready to draw a new tangle.
    fn lay_out(&mut self) {
        let world = &self.world;
        self.shown = world.bulbs.iter().map(|bulb| bulb.at).collect();
        self.glows = vec![0.0; world.bulbs.len()];
        self.wires = vec![(0.0, 9.0); world.wires.len()];
        self.chimes.hush(self.lit_count());
        self.refused = None;
        // A hint that costs nothing gives nothing away.
        let teach = world.number == 1 && world.skill.hint_cost == 0;
        self.lesson = if teach { world.advice() } else { None };
    }

    fn lit_count(&self) -> usize {
        (0..self.world.wires.len())
            .filter(|&wire| self.world.is_lit(wire))
            .count()
    }

    fn listen(&mut self, keys: &Keys) {
        if keys.pointer != self.pointer + CORNER || keys.click {
            self.keyed = false;
        }
        self.pointer = keys.pointer - CORNER;
        let room = self.waiting.len() < QUEUE;
        if room && let Some(way) = keys.way {
            self.waiting.push_back(Press::Choose(way));
            self.keyed = true;
        }
        if room && keys.confirm {
            self.waiting.push_back(Press::Grab);
            self.keyed = true;
        }
        let asked = keys.fresh && keys.letter == Some(b'H');
        if room && (asked || keys.click && on_hint(keys.pointer)) {
            self.waiting.push_back(Press::Hint);
        } else if room && keys.click {
            self.waiting.push_back(Press::Down(self.pointer));
            self.holding = true;
        }
        // Letting go is never forgotten, or a lamp would stick to the mouse.
        if self.holding && !keys.button {
            self.waiting.push_back(Press::Up(self.pointer));
            self.holding = false;
        }
    }

    fn input(&mut self, keys: &Keys) -> Input {
        let mut input = Input {
            across: keys.across,
            upward: keys.upward,
            pointer: Some(self.pointer),
            ..Input::default()
        };
        match self.waiting.pop_front() {
            Some(Press::Choose(way)) => input.way = Some(way),
            Some(Press::Grab) => input.grab = true,
            Some(Press::Hint) => input.hint = true,
            Some(Press::Down(at)) => {
                input.pointer = Some(at);
                input.press = true;
                self.button = true;
            }
            Some(Press::Up(at)) => {
                input.pointer = Some(at);
                self.button = false;
            }
            None => {}
        }
        input.button = self.button;
        input
    }

    fn step(&mut self, keys: &Keys, audio: &mut Audio) {
        let input = self.input(keys);
        let (phase, before) = (self.world.phase, self.world.phase_time);
        self.world.step(&input, STEP);
        self.time += STEP;
        self.verdict.1 += STEP;
        self.refused = self
            .refused
            .map(|(bulb, age)| (bulb, age + STEP))
            .filter(|&(_, age)| age < REFUSES);

        for event in self.world.take_events() {
            self.count += 1;
            sound::react(&event, &self.world, self.count, audio);
            self.show(&event, phase);
        }
        if self.world.phase == phase && phase == Phase::Lit {
            let due = |at: f32| before < at && self.world.phase_time >= at;
            if due(0.95) {
                audio.play("doors", 0.5, 0.0, 1.0);
            }
            if due(1.5) {
                audio.play("cheer", 0.45, 0.0, 1.0);
            }
        }
        if phase == Phase::Spent && before < 0.9 && self.world.phase_time >= 0.9 {
            audio.play("cough", 0.5, -0.7, 1.0);
        }
        self.brighten();
        let (wires, at) = (self.wires.len(), (self.last.x / FIELD.x - 0.5) * 0.9);
        self.chimes.step(wires, at, STEP, audio);
        self.effects.step(STEP);
    }

    fn show(&mut self, event: &Event, phase: Phase) {
        let place = |bulb: usize| CORNER + self.world.bulbs[bulb].at;
        match *event {
            Event::VillageStarted => {
                self.fresh = phase != Phase::Spent;
                self.lay_out();
            }
            Event::PickedUp { .. } => self.before = self.lit_count(),
            Event::PutDown { bulb } => {
                let (now, at) = (self.lit_count(), place(bulb));
                self.verdict = (now as f32 - self.before as f32, 0.0);
                self.last = self.world.bulbs[bulb].at;
                self.effects.thud(at, PAPER);
            }
            Event::Nailed { bulb } => {
                let at = place(bulb);
                self.refused = Some((bulb, 0.0));
                self.verdict = (-1.0, 0.0);
                self.effects.thud(at, STEEL);
            }
            Event::Wires { lit, .. } => {
                if let Some(bulb) = self.world.held() {
                    self.last = self.world.bulbs[bulb].at;
                }
                if matches!(self.world.phase, Phase::Untangling | Phase::Lit) {
                    self.chimes.change(lit);
                }
            }
            Event::Lit { points } => {
                self.points = points;
                self.effects.alight();
            }
            Event::FuseSpent => self.effects.bang(BENCH - vec2(-10.0, 70.0)),
            _ => {}
        }
    }

    /// Lamps slide to their places, and light comes and goes quickly but not at once.
    fn brighten(&mut self) {
        let held = self.world.held();
        let dead = matches!(
            self.world.phase,
            Phase::Spent | Phase::Lost | Phase::Arriving
        );
        for (k, shown) in self.shown.iter_mut().enumerate() {
            let at = self.world.bulbs[k].at;
            // One in the hand is exactly where the hand is.
            *shown = if held == Some(k) {
                at
            } else {
                shown.lerp(at, 0.3)
            };
        }
        for k in 0..self.wires.len() {
            let on = !dead && self.world.is_lit(k);
            let (glow, since) = &mut self.wires[k];
            if on && *glow < 0.05 && *since > 0.35 {
                *since = 0.0;
                let (a, b) = self.world.wires[k];
                self.effects
                    .lit(CORNER + self.shown[a], CORNER + self.shown[b]);
            }
            *since += STEP;
            *glow = ease(*glow, on);
        }
        for bulb in 0..self.glows.len() {
            let on = !dead && self.humour(bulb) == Humour::Delighted;
            self.glows[bulb] = ease(self.glows[bulb], on);
        }
    }

    fn humour(&self, bulb: usize) -> Humour {
        let world = &self.world;
        if world.held() == Some(bulb) || world.phase == Phase::Spent {
            return Humour::Dizzy;
        }
        let mut wires = (0..world.wires.len()).filter(|&k| {
            let (a, b) = world.wires[k];
            a == bulb || b == bulb
        });
        let lit = wires.clone().filter(|&k| world.is_lit(k)).count();
        match lit {
            0 => Humour::Asleep,
            _ if wires.all(|k| world.is_lit(k)) => Humour::Delighted,
            _ => Humour::Cross,
        }
    }

    /// Where a lamp is drawn, in the picture. A new tangle flies out of the beetle's arms, and
    /// one whose fuse has gone falls down.
    fn place(&self, bulb: usize) -> Vec2 {
        let at = CORNER + self.shown[bulb];
        let world = &self.world;
        let order = bulb as f32 / self.shown.len() as f32;
        match world.phase {
            Phase::Arriving => {
                let start = if self.fresh { 0.34 } else { 0.1 };
                let gap = ARRIVING - THROWN - start - 0.06;
                let t = ((world.phase_time - start - gap * order) / THROWN).clamp(0.0, 1.0);
                let from = BENCH + vec2(20.0, 40.0);
                let lift = 190.0 * (t * PI).sin();
                from.lerp(at, 1.0 - (1.0 - t) * (1.0 - t)) - vec2(0.0, lift)
            }
            Phase::Spent => {
                let t = (world.phase_time - 0.9 - 0.5 * order).max(0.0);
                at + vec2(0.0, 900.0 * t * t)
            }
            Phase::Lost => at + vec2(0.0, 900.0),
            _ => at,
        }
    }

    /// How long ago the village was lit.
    fn alight(&self) -> Option<f32> {
        match self.world.phase {
            Phase::Lit => Some(self.world.phase_time),
            Phase::Won => Some(LIT + self.world.phase_time),
            _ => None,
        }
    }

    fn draw_wires(&self, ink: &mut Ink, places: &[Vec2]) {
        let world = &self.world;
        let ends = |k: usize| (places[world.wires[k].0], places[world.wires[k].1]);
        // Those that are lit go over those that are not.
        for bright in [false, true] {
            for (k, &(glow, since)) in self.wires.iter().enumerate() {
                if (glow > 0.5) == bright {
                    let (from, to) = ends(k);
                    let look = Cable {
                        from,
                        to,
                        glow,
                        since,
                    };
                    cable(ink, &look, self.time, k);
                }
            }
        }
        if world.phase != Phase::Untangling {
            return;
        }
        let dark: Vec<usize> = (0..self.wires.len())
            .filter(|&k| !world.is_lit(k))
            .collect();
        for (i, &one) in dark.iter().enumerate() {
            let (a, b) = ends(one);
            for &two in &dark[..i] {
                let (c, d) = ends(two);
                if let Some(at) = meeting(a, b, c, d) {
                    knot(ink, at, 8.0);
                }
            }
            let own = world.wires[one];
            for (k, bulb) in world.bulbs.iter().enumerate() {
                if k != own.0
                    && k != own.1
                    && from_wire(bulb.at, world.bulbs[own.0].at, world.bulbs[own.1].at) < BULB
                {
                    lamp::snag(ink, places[k], a, b);
                }
            }
        }
    }

    fn draw_lamps(&self, ink: &mut Ink, places: &[Vec2]) {
        let world = &self.world;
        let held = world.held();
        let busy = world.phase == Phase::Untangling;
        let hint = world.hint.filter(|_| busy && held.is_none());
        if let Some((bulb, to)) = hint {
            lamp::hint(ink, places[bulb], CORNER + to, self.time);
        }
        // The one in the hand goes over the rest.
        let order = (0..places.len()).filter(|&k| held != Some(k)).chain(held);
        for bulb in order {
            let (at, in_hand) = (places[bulb], held == Some(bulb));
            let shakes = self
                .refused
                .filter(|&(which, _)| which == bulb)
                .map_or(0.0, |(_, age)| {
                    0.4 * (1.0 - age / REFUSES) * (age * 26.0).sin()
                });
            let lean = if in_hand {
                0.16 * (self.time * 9.0).sin()
            } else {
                shakes
            };
            let (size, lift) = if in_hand { (1.24, 7.0) } else { (1.0, 0.0) };
            if in_hand {
                ink.ellipse(
                    at + vec2(9.0, 15.0),
                    Vec2::splat(GLOBE * 1.3),
                    fade(SOOT, 0.55),
                );
            }
            let look = Lamp {
                humour: self.humour(bulb),
                glow: self.glows[bulb],
                nailed: world.bulbs[bulb].nailed,
                kind: bulb,
                time: self.time,
                lean,
            };
            lamp(&mut pen(ink, WARM, at - vec2(0.0, lift), size), &look);
        }
        if !busy || held.is_some() {
            return;
        }
        let pointed = if self.keyed {
            Some(world.chosen)
        } else {
            world.under(self.pointer)
        };
        if let Some(bulb) = pointed.filter(|&bulb| !world.bulbs[bulb].nailed) {
            lamp::chosen(ink, places[bulb], self.time);
        }
        if let Some((bulb, to)) = self.lesson
            && world.moves == 0
            && hint.is_none()
            && world.phase_time > PATIENCE
        {
            lesson(ink, places[bulb], CORNER + to, world.phase_time - PATIENCE);
        }
    }

    fn draw_beetle(&self, ink: &mut Ink) {
        let world = &self.world;
        let (since, time) = (world.phase_time, self.time);
        let target = match world.held() {
            Some(bulb) => world.bulbs[bulb].at,
            None if self.keyed => world.bulbs[world.chosen].at,
            None => self.pointer,
        };
        let toward = (CORNER + target - BENCH + vec2(0.0, 70.0)).normalize_or_zero();
        let mut pose = Pose {
            mood: Mood::Calm,
            look: vec2(toward.x, -toward.y),
            time,
            hands: beetle::REST,
        };
        let (mut at, mut size, mut state, mut lean) = (BENCH, SMALL, State::Well, 0.0);
        let wave = (time * 11.0).sin();
        match world.phase {
            Phase::Arriving => {
                // He trips, and the whole box goes up in the air.
                let t = (since / 0.5).min(1.0);
                lean = -0.34 * (t * PI).sin();
                pose.mood = if since < 0.7 {
                    Mood::Shock
                } else {
                    Mood::Wince
                };
                pose.hands = [vec2(66.0, 124.0), vec2(-40.0, 124.0)];
            }
            Phase::Untangling => {
                let (verdict, age) = self.verdict;
                if world.held().is_some() {
                    pose.mood = Mood::Keen;
                    pose.hands[0] = vec2(56.0, 92.0) + pose.look * 14.0;
                } else if world.hint.is_some() {
                    pose.mood = Mood::Keen;
                    pose.hands[0] = vec2(62.0, 112.0 + 4.0 * wave);
                } else if age < 1.2 && verdict > 0.0 {
                    pose.mood = Mood::Glad;
                    pose.hands = [
                        vec2(56.0, 124.0 + 5.0 * wave),
                        vec2(-46.0, 118.0 - 5.0 * wave),
                    ];
                    at.y -= 12.0 * (age / 1.2 * PI * 2.0).sin().abs();
                } else if age < 1.0 && verdict < 0.0 {
                    pose.mood = Mood::Wince;
                }
            }
            Phase::Spent | Phase::Lost => {
                let age = if world.phase == Phase::Lost {
                    SPENT + since
                } else {
                    since
                };
                if age < 0.55 {
                    pose.mood = Mood::Shock;
                    pose.hands = [vec2(66.0, 116.0), vec2(-56.0, 116.0)];
                    at.x += 4.0 * (age * 55.0).sin();
                    at.y -= 22.0 * (age / 0.55 * PI).sin();
                } else {
                    state = State::Singed;
                    pose.mood = if age < 1.7 { Mood::Shock } else { Mood::Cross };
                    lean = 0.05 * (age * 5.0).sin();
                }
            }
            Phase::Lit | Phase::Won => {
                let age = self.alight().unwrap_or_default();
                let t = ((age - 0.3) / 0.9).clamp(0.0, 1.0);
                at = BENCH.lerp(STAGE, t) - vec2(0.0, 190.0 * (t * PI).sin());
                size = SMALL + 0.2 * t;
                pose.mood = if age % 2.0 > 1.3 {
                    Mood::Laugh
                } else {
                    Mood::Glad
                };
                pose.look = Vec2::ZERO;
                pose.hands = [
                    vec2(58.0, 122.0 + 9.0 * wave),
                    vec2(-46.0, 118.0 - 9.0 * wave),
                ];
                if (0.01..0.99).contains(&t) {
                    state = State::Flying;
                } else if t > 0.5 {
                    at.y -= 16.0 * (age / super::villages::BEAT * PI).sin().abs();
                }
            }
        }
        pen(ink, WARM, at, size)
            .within(Vec2::ZERO, lean, Vec2::ONE, |pen| beetle(pen, &pose, state));
    }

    /// Words over the picture: a village's name, or how things went.
    fn banner(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        let since = world.phase_time;
        let lit = format!("ALL ALIGHT!  +{}", self.points);
        let (text, colour, y, size) = match world.phase {
            Phase::Arriving if self.fresh && since > 0.2 => {
                (VILLAGE_NAMES[world.number - 1], GOLD, 236.0, 62.0)
            }
            Phase::Lit | Phase::Won if self.alight() > Some(0.7) => {
                (lit.as_str(), GOLD, 46.0, 46.0)
            }
            Phase::Spent if since > 0.5 && world.fuses > 0 => {
                ("BANG!  A NEW FUSE, A NEW TANGLE", MINT, 250.0, 36.0)
            }
            Phase::Spent | Phase::Lost if since > 0.5 || world.phase == Phase::Lost => {
                ("THAT WAS THE LAST FUSE", CORAL, 250.0, 40.0)
            }
            _ => return,
        };
        let style = Style::new(size, colour).weight(0.2).spread(0.05).centred();
        let half = letters.width(text, &style) / 2.0 + 46.0;
        let middle = vec2(WIDTH / 2.0, y + size / 2.0);
        let high = size * 0.5 + 20.0;
        for (grow, paint) in [(7.0, GOLD), (3.5, SOOT), (0.0, NIGHT)] {
            let (w, h) = (half + grow, high + grow);
            ink.convex(
                &[
                    middle + vec2(-w, 0.0),
                    middle + vec2(-w + h * 0.5, -h),
                    middle + vec2(w - h * 0.5, -h),
                    middle + vec2(w, 0.0),
                    middle + vec2(w - h * 0.5, h),
                    middle + vec2(-w + h * 0.5, h),
                ],
                paint,
            );
        }
        raised(ink, letters, text, vec2(WIDTH / 2.0, y), &style, SOOT);
    }
}

fn ease(glow: f32, on: bool) -> f32 {
    if on {
        (glow + STEP / 0.14).min(1.0)
    } else {
        (glow - STEP / 0.2).max(0.0)
    }
}

/// Where two lines meet, if they do.
fn meeting(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<Vec2> {
    let (one, two) = (b - a, d - c);
    let turn = one.perp_dot(two);
    let (t, u) = ((c - a).perp_dot(two) / turn, (c - a).perp_dot(one) / turn);
    // Those that share a lamp meet at its middle, which is no crossing.
    let inside = |share: f32| (0.001..0.999).contains(&share);
    (inside(t) && inside(u)).then(|| a + one * t)
}

/// How far a place is from the nearest part of a wire.
fn from_wire(at: Vec2, a: Vec2, b: Vec2) -> f32 {
    let wire = b - a;
    let share = (at - a).dot(wire) / wire.length_squared().max(1.0);
    at.distance(a + wire * share.clamp(0.0, 1.0))
}

/// The glove takes hold of a lamp, carries its ghost to a better place, and lets go.
fn lesson(ink: &mut Ink, from: Vec2, to: Vec2, age: f32) {
    let t = age % 3.4;
    let carried = ((t - 0.7) / 1.3).clamp(0.0, 1.0);
    let carried = carried * carried * (3.0 - 2.0 * carried);
    let shut = (0.5..2.3).contains(&t);
    if t > 3.0 {
        return;
    }
    let come = (1.0 - t / 0.5).max(0.0);
    let at = from.lerp(to, carried) + vec2(70.0, 60.0) * come;
    if shut {
        ink.line(from, at, 4.0, fade(WHITE, 0.55));
        ink.circle(at, GLOBE, fade(hex(0xfff0b4), 0.55));
    }
    ink.ring(to, GLOBE + 6.0, 3.6, fade(WHITE, 0.8));
    glove(ink, at + vec2(0.0, 10.0), shut);
}

impl Act for FairyLights {
    const FOLDER: &'static str = "fairy-lights";
    const START: &'static str = "LIGHT UP";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("MOUSE", "DRAG A LAMP"),
        ("ARROWS", "CHOOSE"),
        ("SPACE", "PICK UP"),
        ("H", "HINT"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PAPER,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: hex(0xe02048),
        lit: GOLD,
        bright: WHITE,
    };
    const MOUSE: bool = true;
    const SHEET: Option<&'static str> = Some("villages");

    type Props = Props;

    fn props(_testing: bool) -> Props {
        Props {
            villages: Village::all(),
            log: log(&Lettering::new()),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_village(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            self.step(keys, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        pressed(self.pilot.borrow_mut().decide(&self.world))
    }

    fn give_up(&self) -> Keys {
        // Lights a village or two first.
        if self.world.number < 3 {
            return self.autopilot();
        }
        pressed(self.hopeless.borrow_mut().decide(&self.world))
    }

    fn paused(&mut self) {
        self.world.let_go();
        self.waiting.clear();
        self.holding = false;
        self.button = false;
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
        let size = self.effects.shake * self.effects.shake * 9.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, props, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let village = &props.villages[world.number - 1];
        let glow = Glow {
            since: self.alight().map(|age| (CORNER + self.last, age)),
            time: self.time,
        };
        village.draw(ink, &glow);
        let places: Vec<Vec2> = (0..self.shown.len()).map(|k| self.place(k)).collect();
        self.draw_wires(ink, &places);
        self.draw_lamps(ink, &places);
        self.banner(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        Gauges {
            letters,
            world,
            time: self.time,
        }
        .draw(ink, &props.log);
        if let Some(age) = self.alight() {
            let doors = &props.villages[world.number - 1].doors;
            folk::dance(ink, world.number - 1, doors, LOG + 12.0, age);
        }
        self.draw_beetle(ink);
        self.effects.draw(ink);

        let since = world.phase_time;
        leaves(
            ink,
            match world.phase {
                Phase::Arriving if self.fresh && world.number > 1 => 1.0 - since / LEAVES,
                Phase::Lit if world.number < VILLAGES => (since - LIT + LEAVES) / LEAVES,
                Phase::Won | Phase::Lost => (since - ENDING + LEAVES) / LEAVES,
                _ => 0.0,
            },
        );
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, props, &self.world, age);
        } else {
            screens::lost(ink, letters, props, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _props: &Props) {
        screens::icon(ink);
    }

    fn draw_sheet(ink: &mut Ink, _letters: &Lettering, props: &Props, time: f32) {
        screens::sheet(ink, props, time);
    }
}

/// What somebody at the mouse would do to make these things happen.
fn pressed(input: Input) -> Keys {
    Keys {
        pointer: input.pointer.unwrap_or(FIELD / 2.0) + CORNER,
        click: input.press,
        button: input.button,
        ..Keys::default()
    }
}
