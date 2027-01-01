//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::artist::{Plan, Prop, artist, from_above};
use super::controls::{self, Press, buttons, controls};
use super::dial;
use super::effects::{Effects, gate};
use super::folk::{NOTING, at_ease, critic, ladybird, lettuce, stump};
use super::garden::{FRAME, Work, backdrop, borders, easel, framed, gallery, hook, nameplate};
use super::list::{self, BEGIN, MOVES, PAD};
use super::palette::{CLAY, CREAM, GOLD, Nest, PAPER, PINE, RUBY, SOOT, WHITE, pen};
use super::patio::{
    self, CORNER, Line, SIDE, Stretch, chalk, once, paving, place, stretches, trail,
};
use super::quips::{Cue, Quips, Who, bubble};
use super::screens;
use super::sound::Band;
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, Print, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::raised;
use crate::shared::random::smoothstep;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use crate::snail_trail::autopilot::Player;
use crate::snail_trail::{
    ARRIVING, Edit, Event, FIELD, Input, NAMES, Order, Phase, RIGHT, SPENT, Snail, World, end_of,
};

/// More presses than this waiting are a cat on the keyboard.
const QUEUE: usize = 8;
/// How many times a Repeat may go round.
const TIMES: std::ops::RangeInclusive<u16> = 2..=36;
/// Seconds in which Clear must be asked for again.
const SURE: f32 = 2.5;
/// Seconds with nothing pressed before the first picture shows what to press, and before
/// somebody remarks on it.
const PATIENCE: f32 = 1.4;
const IDLE: f32 = 15.0;
/// The rules show the last scene for this long before an ending.
const ENDING: f32 = 2.0;

/// When the trail is framed, and when the frame flies to the wall.
const FRAMED: f32 = 0.55;
const FLIES: f32 = 2.25;
/// When the artist bites, and when he has to excuse himself.
const BITES: [f32; 3] = [0.65, 1.05, 1.45];
const BURP: f32 = 1.95;

/// The line that everybody in the vegetable bed stands on.
const GROUND: f32 = 711.0;
const HOME: Vec2 = vec2(624.0, GROUND);

fn lettuce_x(which: usize) -> f32 {
    46.0 + 73.0 * which as f32
}

/// Everything that is drawn once and kept.
pub struct Props {
    pub hedge: Print,
    pub borders: Print,
}

pub struct SnailTrail {
    world: World,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Press>,
    pointer: Vec2,
    /// The angle last asked for by a hand that is still on the dial.
    turning: Option<i32>,
    /// Digits typed one after another, as the rules keep them, and whether they are only the
    /// beginning of a number.
    typed: u16,
    pending: Option<u16>,
    /// How many times the next Repeat goes round.
    times: u8,
    sure: f32,
    /// The first order in view on the pad.
    top: usize,
    pressed: (Option<Press>, f32),
    /// Seconds since a press, since an order was written, and since something was refused.
    idle: f32,
    written: f32,
    refused: f32,
    /// The trail, cut into what is right and what is astray. Each line is looked into once.
    cut: Vec<(Line, Vec<Stretch>)>,
    /// The lines to copy, each of them once.
    lines: Vec<Line>,
    works: Vec<Work>,
    points: u32,
    /// Where the snail and the ladybird are drawn.
    shown: Snail,
    bird: Vec2,
    effects: Effects,
    quips: Quips,
    band: Band,
    time: f32,
    pilot: RefCell<Player>,
    hopeless: RefCell<Player>,
}

impl SnailTrail {
    /// A game that begins at a later picture, for tests.
    pub fn at_picture(level: u8, seed: u64, number: usize) -> Self {
        let world = World::at_picture(level, seed, number);
        Self {
            waiting: VecDeque::new(),
            pointer: Vec2::ZERO,
            turning: None,
            typed: 0,
            pending: None,
            times: 4,
            sure: 0.0,
            top: 0,
            pressed: (None, 9.0),
            idle: 0.0,
            written: 9.0,
            refused: 9.0,
            cut: Vec::new(),
            lines: once(&world.picture.lines),
            works: Vec::new(),
            points: 0,
            shown: world.snail(),
            bird: HOME,
            effects: Effects::default(),
            quips: Quips::default(),
            band: Band::default(),
            time: 0.0,
            pilot: RefCell::new(Player::steady(level, seed)),
            hopeless: RefCell::new(Player::hopeless(seed)),
            world,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn ask(&mut self, press: Press) {
        if self.waiting.len() < QUEUE {
            self.waiting.push_back(press);
        }
        self.pressed = (Some(press), 0.0);
        self.idle = 0.0;
    }

    fn listen(&mut self, keys: &Keys) {
        self.pointer = keys.pointer;
        if keys.click {
            self.click(keys.pointer);
        }
        self.turn_dial(keys);

        let arrows = [
            (keys.up, Edit::Forward),
            (keys.left, Edit::Left),
            (keys.right, Edit::Right),
            (keys.backspace, Edit::Rub),
            (keys.confirm, Edit::Go),
        ];
        for (_, edit) in arrows.into_iter().filter(|(down, _)| *down) {
            self.ask(Press::Do(edit));
        }
        // A key that is held types its letter again, and is not a fresh press.
        if !keys.fresh {
            return;
        }
        let asked = keys.letter.and_then(|letter| match letter {
            b'W' => Some(Press::Do(Edit::Move(-1))),
            b'S' => Some(Press::Do(Edit::Move(1))),
            b'A' => Some(Press::Do(Edit::Nudge(-1))),
            b'D' => Some(Press::Do(Edit::Nudge(1))),
            b'R' => Some(Press::Repeat),
            b'C' => Some(Press::Clear),
            _ => None,
        });
        for press in asked.into_iter().chain(keys.digit.map(Press::Digit)) {
            self.ask(press);
        }
    }

    fn click(&mut self, at: Vec2) {
        let button = buttons(&self.world)
            .into_iter()
            .find(|button| button.place.contains(at));
        if let Some(button) = button {
            self.ask(button.press);
        } else if let Some((_, by, _)) = MOVES.iter().find(|(place, ..)| place.contains(at)) {
            self.ask(Press::Do(Edit::Move(*by)));
        } else if let Some(cursor) = list::cursor_at(&self.world, self.top, at) {
            self.ask(Press::Do(Edit::Pick(cursor)));
        }
    }

    /// A hand on the dial turns it until it lets go.
    fn turn_dial(&mut self, keys: &Keys) {
        if !keys.click && !keys.button {
            self.turning = None;
            return;
        }
        let under = dial::under(&self.world, keys.pointer);
        if (keys.click || self.turning.is_some())
            && let Some(turn) = under
            && self.turning != Some(turn)
        {
            self.turning = Some(turn);
            self.ask(Press::Do(Edit::Angle(turn.unsigned_abs() as u16)));
        }
    }

    /// The Repeat that the cursor is just after, or inside.
    fn around(&self) -> Option<u8> {
        let (list, cursor) = (&self.world.list, self.world.cursor);
        (0..cursor).rev().find_map(|at| match list[at] {
            Order::Repeat(times) if end_of(list, at) >= cursor => Some(times),
            _ => None,
        })
    }

    /// The next thing for the rules to do. What makes no sense in this phase is dropped, but
    /// what is written while a wrong trail is on show waits for the pad.
    fn take_edit(&mut self, audio: &mut Audio) -> Option<Edit> {
        match self.world.phase {
            Phase::Writing => {
                let press = self.waiting.pop_front()?;
                self.edit(press, audio)
            }
            Phase::Drawing => {
                let go = self.waiting.contains(&Press::Do(Edit::Go));
                self.waiting.clear();
                go.then_some(Edit::Go)
            }
            Phase::Arriving | Phase::Wrong => {
                self.waiting.retain(|press| *press != Press::Do(Edit::Go));
                None
            }
            _ => {
                self.waiting.clear();
                None
            }
        }
    }

    fn edit(&mut self, press: Press, audio: &mut Audio) -> Option<Edit> {
        self.pending = None;
        if !matches!(press, Press::Digit(_)) {
            self.typed = 0;
        }
        if press != Press::Clear {
            self.sure = 0.0;
        }
        match press {
            Press::Do(edit) => Some(edit),
            Press::Digit(digit) => Some(self.digit(digit)),
            Press::Repeat => Some(Edit::Loop(self.times)),
            Press::Times(by) => {
                let next = i32::from(self.around().unwrap_or(self.times)) + by;
                let next = next.clamp(2, 36) as u8;
                self.times = next;
                if self.around().is_some() {
                    return Some(Edit::Times(next));
                }
                audio.play("write", 0.4, 0.3, 1.0);
                None
            }
            Press::Clear if self.sure > 0.0 || self.world.list.is_empty() => {
                self.sure = 0.0;
                Some(Edit::Clear)
            }
            Press::Clear => {
                self.sure = SURE;
                audio.play("ui_move", 0.5, 0.3, 1.0);
                None
            }
        }
    }

    /// A digit is for the order before the cursor, or else for how far to go next.
    fn digit(&mut self, digit: u8) -> Edit {
        let world = &self.world;
        let last = world.list[..world.cursor].last().copied();
        let fits = |number: u16| match last {
            Some(Order::Left(_) | Order::Right(_)) => world.skill.allows_turn(number),
            Some(Order::Repeat(_)) => TIMES.contains(&number),
            _ => (1..=9).contains(&number),
        };
        let counts = matches!(last, Some(Order::End) | None) || world.skill.at_once;
        if counts && digit > 0 {
            return Edit::Length(digit);
        }
        // The rules keep digits in the same way.
        let digits = u16::from(digit);
        let together = (self.typed * 10 + digits) % 1_000;
        if fits(together) {
            self.typed = together;
        } else {
            let longer = self.typed > 0 && together < 360;
            self.typed = if longer { together } else { digits };
            let begun = self.typed;
            let goes_on = begun > 0
                && (begun * 10..begun * 10 + 10)
                    .chain(begun * 100..begun * 100 + 100)
                    .any(fits);
            self.pending = (!fits(digits) && goes_on).then_some(begun);
        }
        Edit::Digit(digit)
    }

    fn step(&mut self, audio: &mut Audio) {
        let edit = self.take_edit(audio);
        let (phase, before) = (self.world.phase, self.world.phase_time);
        self.world.step(&Input { edit }, STEP);
        for timer in [
            &mut self.time,
            &mut self.idle,
            &mut self.written,
            &mut self.refused,
            &mut self.pressed.1,
        ] {
            *timer += STEP;
        }
        self.sure = (self.sure - STEP).max(0.0);
        self.band.step(STEP);
        self.quips.step(STEP);
        self.effects.step(STEP);

        if phase == Phase::Drawing && edit == Some(Edit::Go) && self.quips.talk.is_none() {
            self.quips.say(Cue::Hurried);
        }
        for event in self.world.take_events() {
            // The first digits of a number are not a mistake.
            if event == Event::Refused && self.pending.is_some() {
                audio.play("write", 0.4, 0.3, 1.0);
                continue;
            }
            self.band.react(&event, &self.world, audio);
            self.show(&event);
        }
        if let Some(times) = self.around() {
            self.times = times;
        }
        if self.world.phase == phase {
            self.moments(before, audio);
        }
        if phase == Phase::Writing && self.idle > IDLE {
            self.idle = 0.0;
            self.quips.say(Cue::Idle);
        }
        self.look_into_trail();
        self.move_about();

        let world = &self.world;
        let focus = world
            .running()
            .or(world.marked.filter(|_| world.phase == Phase::Wrong))
            .unwrap_or(world.cursor);
        self.top = list::follow(world, self.top, focus);
    }

    /// What happens part of the way through a phase.
    fn moments(&mut self, before: f32, audio: &mut Audio) {
        let now = self.world.phase_time;
        let due = |at: f32| before < at && now >= at;
        match self.world.phase {
            Phase::Right => {
                if due(FRAMED) {
                    self.effects.bouquet();
                    self.effects.sparkle(EXHIBIT, 9, 190.0);
                    audio.play("cheer", 0.5, 0.0, 1.0);
                }
                if due(RIGHT - 0.1) {
                    let at = hook(self.works.len().saturating_sub(1));
                    self.effects.sparkle(at, 4, 34.0);
                    audio.play("hang", 0.6, -0.3, 1.0);
                }
            }
            Phase::Spent => {
                let plate = vec2(lettuce_x(self.world.lettuces as usize), GROUND - 52.0);
                for (k, at) in BITES.into_iter().enumerate() {
                    if due(at) {
                        self.effects.crumbs(plate);
                        audio.play("munch", 0.6, -0.5, 1.0 + 0.07 * k as f32);
                    }
                }
                if due(BURP) {
                    audio.play("burp", 0.55, -0.5, 1.0);
                }
            }
            _ => {}
        }
    }

    fn show(&mut self, event: &Event) {
        let world = &self.world;
        match *event {
            Event::PictureStarted => {
                self.lines = once(&world.picture.lines);
                self.cut.clear();
                self.top = 0;
                self.idle = 0.0;
                let first = world.number == 1 && self.works.is_empty() && world.lettuces == 3;
                self.quips
                    .say(if first { Cue::Opening } else { Cue::NewPicture });
            }
            Event::Written => self.written = 0.0,
            Event::Refused => {
                self.refused = 0.0;
                let full = world.list.len() >= world.spaces();
                self.quips.say(if full { Cue::PadFull } else { Cue::No });
            }
            Event::SetOff => self.quips.say(Cue::SetOff),
            Event::Strayed => {
                let at = place(world.snail().at);
                self.effects.burst(at, 9, [CLAY, CREAM], 120.0);
                self.quips.say(Cue::Strayed);
            }
            Event::WentWrong { strayed } => self.quips.say(match world.tries_left() {
                Some(1) => Cue::LastTry,
                Some(2) => Cue::FewTries,
                _ if strayed => Cue::WrongOrder,
                _ => Cue::NotFinished,
            }),
            Event::Right { points } => {
                self.points = points;
                self.works.push(Work {
                    name: world.picture.name,
                    lines: self.lines.clone(),
                });
                self.quips.say(Cue::Right);
            }
            Event::LettuceSpent => self.quips.say(Cue::Spent),
            Event::Lost => self.quips.say(Cue::LastLettuce),
            Event::Rubbed | Event::Began { .. } | Event::Won => {}
        }
    }

    fn look_into_trail(&mut self) {
        let lines = self.world.trail();
        self.cut.truncate(lines.len());
        for (k, &line) in lines.iter().enumerate() {
            match self.cut.get_mut(k) {
                Some((known, _)) if *known == line => {}
                Some(known) => *known = (line, stretches(&self.world.picture, line)),
                None => self.cut.push((line, stretches(&self.world.picture, line))),
            }
        }
    }

    /// Everybody goes smoothly to where they should be.
    fn move_about(&mut self) {
        let world = &self.world;
        let real = world.snail();
        let start = Snail {
            at: world.picture.start,
            facing: f32::from(world.picture.facing),
        };
        // Once a try is over he goes back to where the next one begins.
        let back = world.phase == Phase::Writing && !world.skill.at_once;
        let aim = if back { start } else { real };
        let gap = self.shown.at.distance(aim.at);
        let turn = (aim.facing - self.shown.facing + 540.0).rem_euclid(360.0) - 180.0;
        if world.phase == Phase::Arriving {
            let t = smoothstep(0.0, ARRIVING * 0.9, world.phase_time);
            self.shown = Snail {
                at: vec2(-3.0, start.at.y).lerp(start.at, t),
                facing: start.facing + 90.0 * (1.0 - smoothstep(0.7, 1.0, t)),
            };
        } else if gap > 0.5 || (back && (gap > 0.01 || turn.abs() > 0.5)) {
            self.shown.at = self.shown.at.lerp(aim.at, 0.14);
            self.shown.facing += turn * 0.14;
        } else {
            self.shown = aim;
        }

        let called = match world.phase {
            Phase::Wrong => Some(world.marked.unwrap_or(world.list.len())),
            Phase::Writing => world.marked,
            _ => None,
        };
        let to = called
            .and_then(|index| {
                let last = world.spaces() - 1;
                list::row(world, self.top, index.min(last))
            })
            .map_or(HOME, |row| vec2(PAD.x - 24.0, row.y + row.h / 2.0 + 28.0));
        self.bird = self.bird.lerp(to, 0.09);
    }

    fn mood(&self) -> Mood {
        let world = &self.world;
        match world.phase {
            Phase::Arriving => Mood::Calm,
            Phase::Writing if self.refused < 0.7 => Mood::Wince,
            Phase::Writing if self.written < 0.8 => Mood::Keen,
            Phase::Writing => Mood::Calm,
            Phase::Drawing if self.cut.iter().any(|(_, cut)| cut.iter().any(|s| s.astray)) => {
                Mood::Shock
            }
            Phase::Drawing if world.hurried => Mood::Shock,
            Phase::Drawing => Mood::Keen,
            Phase::Wrong => Mood::Cross,
            Phase::Right | Phase::Spent => Mood::Glad,
            Phase::Won => Mood::Laugh,
            Phase::Lost => Mood::Wince,
        }
    }

    /// The press that brings the first picture nearer, for whoever has never played.
    fn lesson(&self) -> Option<Edit> {
        let world = &self.world;
        let teaches = world.skill.at_once
            && world.number == 1
            && world.phase == Phase::Writing
            && self.idle > PATIENCE
            && world.cursor == world.list.len();
        if !teaches {
            return None;
        }
        let answer = world.answer();
        let same = world
            .list
            .iter()
            .zip(answer)
            .take_while(|(a, b)| a == b)
            .count();
        if same == world.list.len() {
            return Some(match answer.get(same)? {
                Order::Forward(_) => Edit::Forward,
                Order::Left(_) => Edit::Left,
                Order::Right(_) => Edit::Right,
                Order::Repeat(_) | Order::End => return None,
            });
        }
        match (world.list[same], answer.get(same)) {
            (Order::Forward(_), Some(&Order::Forward(long))) if same + 1 == world.list.len() => {
                Some(Edit::Length(long))
            }
            _ => Some(Edit::Rub),
        }
    }

    // --- drawing -------------------------------------------------------------------------

    fn draw_patio(&self, ink: &mut Ink) {
        let world = &self.world;
        let since = world.phase_time;
        paving(ink, world.picture.start);
        let share = if world.phase == Phase::Arriving {
            (since / ARRIVING * 1.1).min(1.0)
        } else {
            1.0
        };
        let unfinished = world.phase == Phase::Wrong && world.marked.is_none();
        let missing = if unfinished {
            0.5 - 0.5 * (since * 8.0).cos()
        } else {
            0.0
        };
        // Once he is right silver covers the chalk, until all of it is lifted into the frame.
        let finished = matches!(world.phase, Phase::Right | Phase::Won);
        let lifted = world.phase == Phase::Won || (finished && since > FRAMED + 0.2);
        if !finished {
            chalk(ink, &self.lines, share, missing);
        }
        let glint = (world.phase == Phase::Right && since < FRAMED).then_some(since / FRAMED);
        let cut: Vec<Stretch> = self.cut.iter().flat_map(|(_, cut)| cut).copied().collect();
        if !lifted {
            trail(ink, &cut, glint);
            patio::start(ink, &world.picture);
        }

        let gone = match world.phase {
            Phase::Right => since > FRAMED,
            Phase::Spent | Phase::Lost | Phase::Won => true,
            _ => false,
        };
        if gone {
            return;
        }
        let going = world.running().is_some() || world.phase == Phase::Arriving;
        // He looks where he is going, and at the pad while it is being written on.
        let look = if going {
            patio::way(self.shown.facing) * 0.8
        } else {
            vec2(0.9, 0.0)
        };
        let plan = Plan {
            facing: self.shown.facing,
            mood: self.mood(),
            look,
            time: self.time,
            rush: if going { 1.0 } else { 0.0 },
        };
        from_above(ink, place(self.shown.at), 1.0, &plan);
    }

    fn draw_bed(&self, ink: &mut Ink) {
        let world = &self.world;
        let (since, time) = (world.phase_time, self.time);
        let left = world.lettuces as usize;
        let few = world.tries_left().is_some_and(|tries| tries <= 2);
        for k in 0..3 {
            let eaten = match world.phase {
                Phase::Spent if k == left => (since - 0.5) / 1.2,
                _ if k >= left => 1.0,
                _ => 0.0,
            };
            let at = vec2(lettuce_x(k), GROUND);
            let eating = world.phase == Phase::Spent;
            if eaten >= 1.0 {
                stump(&mut pen(ink, at, 0.8));
                continue;
            }
            let (mood, look) = match world.phase {
                _ if eating && k == left => (Mood::Shock, vec2(0.9, 0.3)),
                // The others have never seen him before in their lives.
                Phase::Spent | Phase::Lost => (Mood::Calm, vec2(-0.8, 0.9)),
                Phase::Right | Phase::Won => (Mood::Glad, Vec2::ZERO),
                Phase::Wrong => (Mood::Shock, vec2(0.3, 0.9)),
                _ if self.quips.speaks(Who::Lettuce) && k == 1 => (Mood::Shock, vec2(0.6, 0.4)),
                _ if few => (Mood::Keen, vec2(0.5, 0.9)),
                _ => (Mood::Calm, vec2(0.6 * (time * 0.4 + k as f32).sin(), 0.5)),
            };
            let hop = if mood == Mood::Glad {
                9.0 * (time * 8.0 + k as f32).sin().abs()
            } else {
                0.0
            };
            let pose = at_ease(mood, look, time + k as f32);
            lettuce(
                &mut pen(ink, at - vec2(0.0, hop), 0.8),
                k,
                &pose,
                eaten.max(0.0),
            );
        }

        let glad = matches!(world.phase, Phase::Right | Phase::Won);
        let clap = 7.0 * (time * 15.0).sin();
        let popped = if world.phase == Phase::Wrong {
            smoothstep(0.0, 0.2, since)
        } else {
            0.0
        };
        let pose = Pose {
            mood: match world.phase {
                _ if glad => Mood::Glad,
                Phase::Wrong => Mood::Shock,
                Phase::Drawing => Mood::Keen,
                _ => Mood::Calm,
            },
            look: vec2(0.5, 0.8),
            time,
            hands: if glad {
                [vec2(20.0 + clap, 66.0), vec2(10.0 - clap, 64.0)]
            } else {
                NOTING
            },
        };
        critic(&mut pen(ink, vec2(278.0, GROUND), 0.78), &pose, popped);
        easel(ink, &self.lines, vec2(718.0, GROUND), vec2(108.0, 72.0));
    }

    fn draw_bird(&self, ink: &mut Ink) {
        let world = &self.world;
        let away = ((self.bird - HOME).length() / 130.0).min(1.0);
        let still = |to: f32| (self.bird.y - to).abs() < 6.0;
        let flying = away > 0.05 && !(away == 1.0 && self.bird.x > PAD.x - 30.0 && !still(HOME.y));
        let point = 3.0 * (self.time * 7.0).sin();
        let (mood, hand) = match world.phase {
            _ if away > 0.5 => (Mood::Shock, vec2(40.0 + point, 46.0)),
            Phase::Right | Phase::Won => (Mood::Glad, vec2(30.0, 76.0 + point)),
            Phase::Wrong => (Mood::Shock, vec2(34.0, 60.0)),
            Phase::Drawing => (Mood::Keen, vec2(34.0, 44.0)),
            _ => (Mood::Keen, vec2(36.0, 42.0 + 0.5 * point)),
        };
        let pose = Pose {
            mood,
            look: vec2(if away > 0.5 { 0.9 } else { 0.2 }, 0.6),
            time: self.time,
            hands: [
                hand,
                vec2(-22.0, if mood == Mood::Glad { 72.0 } else { 26.0 }),
            ],
        };
        let size = 0.86 - 0.24 * away;
        ladybird(&mut pen(ink, self.bird, size), &pose, flying);
    }

    /// The finished picture is framed, admired, and flies to its hook on the wall.
    fn draw_reward(&self, ink: &mut Ink, letters: &Lettering) {
        let since = self.world.phase_time;
        let Some(work) = self.works.last().filter(|_| since > FRAMED) else {
            return;
        };
        let age = since - FRAMED;
        let grow = {
            let t = (age / 0.3).min(1.0);
            t * (1.0 + 0.35 * (t * PI).sin())
        };
        let fly = smoothstep(FLIES, RIGHT - 0.1, since);
        if fly >= 1.0 {
            return;
        }
        // He bows, and is gone before the nail goes in.
        let rise = smoothstep(0.0, 0.3, age) * (1.0 - smoothstep(FLIES, FLIES + 0.45, since));
        let bow = (((age - 0.75) / 0.75).clamp(0.0, 1.0) * PI).sin();
        let pose = Pose {
            mood: if bow > 0.2 { Mood::Calm } else { Mood::Glad },
            look: vec2(-0.3, 0.1),
            time: self.time,
            hands: [
                vec2(112.0, 84.0 + 44.0 * (1.0 - bow)),
                vec2(20.0 + 24.0 * bow, 100.0 - 30.0 * bow),
            ],
        };
        let at = hook(self.works.len() - 1);
        let middle = EXHIBIT.lerp(at, fly) - vec2(0.0, 60.0 * (fly * PI).sin());
        let size = vec2(400.0, 300.0).lerp(FRAME, fly) * grow.max(0.05);
        framed(ink, &work.lines, middle, size);

        let foot = vec2(584.0, 622.0 + 320.0 * (1.0 - rise));
        pen(ink, foot, 1.34).within(Vec2::ZERO, 0.2 * bow, vec2(-1.0, 1.0), |pen| {
            artist(pen, &pose, Prop::Brush(0.5));
        });
        if age > 0.25 && fly == 0.0 {
            let style = Style::new(38.0, GOLD).weight(0.21).spread(0.03).centred();
            let text = format!("{}  +{}", work.name, self.points);
            let y = EXHIBIT.y + 176.0;
            let wide = letters.width(&text, &style) + 46.0;
            let corner = vec2(EXHIBIT.x - wide / 2.0, y);
            ink.convex(&super::tokens::plate(corner, vec2(wide, 62.0), 10.0), PINE);
            raised(ink, letters, &text, vec2(EXHIBIT.x, y + 12.0), &style, SOOT);
        }
    }

    /// He eats a lettuce, with a napkin, and enjoys it very much.
    fn draw_supper(&self, ink: &mut Ink) {
        let since = match self.world.phase {
            Phase::Spent => self.world.phase_time,
            // The last one is eaten while the gate shuts.
            _ => self.world.phase_time * SPENT / ENDING,
        };
        let plate = lettuce_x(self.world.lettuces as usize);
        let come = smoothstep(0.0, 0.5, since);
        let go = smoothstep(SPENT - 0.3, SPENT, since);
        // Up from behind the vegetables, and down again.
        let foot = vec2(plate + 138.0, GROUND + 4.0 + 270.0 * (1.0 - come + go));
        let bite = BITES
            .iter()
            .map(|at| 1.0 - ((since - at).abs() / 0.17).min(1.0))
            .fold(0.0, f32::max);
        let full = if since < BITES[0] {
            0.0
        } else if since < BURP {
            0.6 + 0.35 * (since * 22.0).sin()
        } else {
            0.0
        };
        let burps = (BURP..BURP + 0.3).contains(&since);
        let pose = Pose {
            mood: match () {
                () if burps => Mood::Shock,
                () if since > BURP => Mood::Glad,
                () if since > BITES[0] => Mood::Glad,
                () => Mood::Keen,
            },
            look: vec2(0.8, -0.7),
            time: self.time,
            hands: [
                vec2(112.0, 60.0 + 46.0 * bite),
                vec2(18.0, if burps { 120.0 } else { 78.0 }),
            ],
        };
        let lean = -0.2 * bite;
        pen(ink, foot, 1.12).within(Vec2::ZERO, lean, vec2(-1.0, 1.0), |pen| {
            artist(pen, &pose, Prop::Fork(full))
        });
    }

    fn draw_talk(&self, ink: &mut Ink, letters: &Lettering) {
        let Some(talk) = &self.quips.talk else {
            return;
        };
        bubble(ink, letters, talk, |who| match who {
            Who::Artist => vec2(450.0, 622.0),
            Who::Critic => vec2(308.0, 648.0),
            Who::Ladybird => vec2(604.0, 654.0),
            Who::Lettuce => vec2(214.0, 690.0),
        });
    }
}

/// The middle of a finished picture while it is admired.
const EXHIBIT: Vec2 = vec2(262.0, 290.0);

impl Act for SnailTrail {
    const FOLDER: &'static str = "snail-trail";
    const START: &'static str = "MAKE ART";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "WRITE ORDERS"),
        ("0 - 9", "HOW FAR"),
        ("A D", "LESS, MORE"),
        ("ENTER", "GO!"),
        ("W S", "UP, DOWN THE LIST"),
        ("BACKSPACE", "RUB OUT"),
        ("MOUSE", "ALL OF IT"),
        ("ESC", "PAUSE, LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PAPER,
        paper: PINE,
        shade: hex(0x1f6a68),
        accent: RUBY,
        lit: GOLD,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NO ARTISTS YET";
    const MOUSE: bool = true;

    type Props = Props;

    fn props(_testing: bool) -> Props {
        Props {
            hedge: backdrop(),
            borders: borders(),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_picture(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            self.step(audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let edit = self.pilot.borrow_mut().decide(&self.world).edit;
        edit.map_or_else(Keys::default, |edit| self.pressed_for(edit))
    }

    fn give_up(&self) -> Keys {
        // Something hangs on the wall first.
        if self.world.number < 4 {
            return self.autopilot();
        }
        let edit = self.hopeless.borrow_mut().decide(&self.world).edit;
        edit.map_or_else(Keys::default, |edit| self.pressed_for(edit))
    }

    fn paused(&mut self) {
        self.waiting.clear();
        self.turning = None;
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

    fn draw_title(ink: &mut Ink, letters: &Lettering, _props: &Props, time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        ink.print(&props.hedge);
        self.draw_patio(ink);
        ink.print(&props.borders);
        // The last one is on its way until the nail goes in.
        let flying = world.phase == Phase::Right && world.phase_time < RIGHT - 0.1;
        let hung = self.works.len() - usize::from(flying);
        gallery(ink, letters, &self.works, hung, world.number, self.time);
        self.draw_bed(ink);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _props: &Props) {
        let world = &self.world;
        nameplate(ink, letters, world.picture.name, world.number);
        let look = list::Look {
            top: self.top,
            written: self.written,
            refused: self.refused,
            writing: world.phase == Phase::Writing,
            unfinished: world.phase == Phase::Wrong && world.marked.is_none(),
            time: self.time,
        };
        list::pad(ink, letters, world, &look);
        list::moves(ink, letters, self.pointer);
        let look = controls::Look {
            pointer: self.pointer,
            times: self.times,
            pending: self.pending,
            sure: self.sure > 0.0,
            lesson: self.lesson(),
            pressed: self.pressed,
            mood: self.mood(),
            gaze: vec2(-0.7, 0.0),
            time: self.time,
        };
        controls(ink, letters, world, &look);
        self.draw_bird(ink);
        match world.phase {
            Phase::Right => self.draw_reward(ink, letters),
            Phase::Spent | Phase::Lost => self.draw_supper(ink),
            _ => {}
        }
        self.effects.draw(ink);
        self.draw_talk(ink, letters);
        if matches!(world.phase, Phase::Won | Phase::Lost) {
            gate(ink, (world.phase_time - ENDING + 0.45) / 0.45);
        }
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, _props: &Props, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.works, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.works, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _props: &Props) {
        screens::icon(ink);
    }
}

impl SnailTrail {
    /// What somebody would press or click to make this edit, or to come nearer to it.
    fn pressed_for(&self, edit: Edit) -> Keys {
        let world = &self.world;
        let click = |pointer: Vec2| Keys {
            pointer,
            click: true,
            ..Keys::default()
        };
        let letter = |letter: u8| Keys {
            letter: Some(letter),
            fresh: true,
            ..Keys::default()
        };
        let digit = |digit: u8| Keys {
            digit: Some(digit),
            fresh: true,
            ..Keys::default()
        };
        match edit {
            Edit::Forward => Keys {
                up: true,
                ..Keys::default()
            },
            Edit::Left => Keys {
                left: true,
                ..Keys::default()
            },
            Edit::Right => Keys {
                right: true,
                ..Keys::default()
            },
            Edit::Go => Keys {
                confirm: true,
                enter: true,
                ..Keys::default()
            },
            Edit::Rub => Keys {
                backspace: true,
                back: true,
                ..Keys::default()
            },
            Edit::Loop(_) => letter(b'R'),
            Edit::Clear => letter(b'C'),
            Edit::Digit(number) => digit(number),
            Edit::Times(times) => {
                let (tens, ones) = (times / 10, times % 10);
                let begun = tens > 0 && self.typed == u16::from(tens);
                digit(if tens == 0 || begun { ones } else { tens })
            }
            Edit::Nudge(by) => letter(if by < 0 { b'A' } else { b'D' }),
            Edit::Move(by) => letter(if by < 0 { b'W' } else { b'S' }),
            Edit::Pick(0) => click(BEGIN.center()),
            Edit::Pick(cursor) => match list::row(world, self.top, cursor - 1) {
                Some(row) => click(row.center()),
                None => letter(if cursor < world.cursor { b'W' } else { b'S' }),
            },
            Edit::Length(_) => buttons(world)
                .iter()
                .find(|button| button.press == Press::Do(edit))
                .map_or_else(Keys::default, |button| click(button.place.center())),
            Edit::Angle(angle) => click(dial::spot(world, i32::from(angle))),
        }
    }
}

/// The paving is all in view, with its kerb, beside the pad.
const _: () = assert!(CORNER.x + FIELD.x * SIDE < PAD.x);
