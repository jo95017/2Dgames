//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::f32::consts::PI;

use macroquad::math::{Rect, Vec2, vec2};

use super::artist::{Plan, Prop, artist, from_above};
use super::controls::{self, buttons, controls};
use super::effects::{Effects, gate};
use super::folk::{NOTING, at_ease, critic, ladybird, lettuce, stump};
use super::garden::{
    FRAME, SPEAKER, Work, backdrop, borders, easel, framed, gallery, hook, nameplate,
};
use super::page::{self, PAD, Page};
use super::palette::{CLAY, CREAM, GOLD, Nest, PAPER, PINE, RUBY, SOOT, WHITE, pen};
use super::patio::{
    self, CORNER, Line, SIDE, Stretch, chalk, once, paving, place, stretches, trail, waiting_place,
    way,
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
    ARRIVING, Edit, Event, FIELD, Input, NAMES, Order, Phase, RIGHT, SPENT, Snail, World, counts,
    write,
};

/// More presses than this waiting are a cat on the keyboard.
const QUEUE: usize = 32;
/// Seconds in which Clear must be asked for again.
const SURE: f32 = 2.5;
/// Seconds with nothing pressed before the first picture shows what to press, and before
/// somebody remarks on it.
const PATIENCE: f32 = 0.7;
/// Seconds before somebody who began it in a way of their own is taken to be stuck.
const STUCK: f32 = 6.0;
const IDLE: f32 = 15.0;
/// Least seconds that a word is lit, so that nothing flashes, however fast the snail goes.
const LIT: f32 = 0.17;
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
    waiting: VecDeque<Edit>,
    pointer: Vec2,
    /// Whether the cursor stays at the end of a line, and not at the beginning of the next.
    stays: bool,
    /// Seconds in which Clear is still believed.
    sure: f32,
    pressed: (Option<Edit>, f32),
    /// The word that is lit, and for how long it has been.
    lit: (Option<usize>, f32),
    /// Seconds since a press, since something was written, and since something was refused.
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
            stays: true,
            sure: 0.0,
            pressed: (None, 9.0),
            lit: (None, 0.0),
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

    fn ask(&mut self, edit: Edit) {
        if self.waiting.len() < QUEUE {
            self.waiting.push_back(edit);
        }
        self.pressed = (Some(edit), 0.0);
        self.idle = 0.0;
    }

    fn listen(&mut self, keys: &Keys) {
        self.pointer = keys.pointer;
        if keys.click {
            self.click(keys.pointer);
        }
        // A key that is held types its letter again, and is not a fresh press.
        if keys.fresh {
            for key in keys.text.into_iter().flatten() {
                match key {
                    'C' => self.ask(Edit::Clear),
                    '(' | ')' | '0'..='9' | 'A'..='Z' => self.ask(Edit::Type(key)),
                    _ => {}
                }
            }
        }
        let others = [
            (keys.left, Edit::Move(-1)),
            (keys.right, Edit::Move(1)),
            (keys.backspace, Edit::Rub),
            (keys.enter, Edit::Go),
        ];
        for (_, edit) in others.into_iter().filter(|(down, _)| *down) {
            self.ask(edit);
        }
    }

    fn click(&mut self, at: Vec2) {
        let button = buttons(&self.world)
            .into_iter()
            .find(|button| button.place.contains(at));
        if let Some(button) = button {
            self.ask(button.edit);
        } else if let Some((cursor, stays)) = Page::new(&self.world).under(at) {
            self.ask(Edit::Pick(cursor));
            self.stays = stays;
        }
    }

    /// The next thing for the rules to do. What makes no sense in this phase is dropped, but
    /// what is written while a wrong trail is on show waits for the pad.
    fn take_edit(&mut self, audio: &mut Audio) -> Option<Edit> {
        match self.world.phase {
            Phase::Writing => {
                let edit = self.waiting.pop_front()?;
                self.edit(edit, audio)
            }
            Phase::Drawing => {
                let go = self.waiting.contains(&Edit::Go);
                self.waiting.clear();
                go.then_some(Edit::Go)
            }
            Phase::Arriving | Phase::Wrong => {
                self.waiting.retain(|edit| *edit != Edit::Go);
                None
            }
            _ => {
                self.waiting.clear();
                None
            }
        }
    }

    /// Clear must be asked for twice.
    fn edit(&mut self, edit: Edit, audio: &mut Audio) -> Option<Edit> {
        let sure = std::mem::take(&mut self.sure) > 0.0;
        match edit {
            Edit::Clear if !sure && !self.world.code.is_empty() => {
                self.sure = SURE;
                audio.play("ui_move", 0.5, 0.3, 1.0);
                return None;
            }
            Edit::Type(_) | Edit::Rub | Edit::Clear => self.stays = true,
            Edit::Move(_) => self.stays = false,
            Edit::Pick(_) | Edit::Go => {}
        }
        Some(edit)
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
            &mut self.lit.1,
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
            self.band.react(&event, &self.world, audio);
            self.show(&event, edit);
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

        let now = self.world.running();
        if self.lit.0 != now && (now.is_none() || self.lit.0.is_none() || self.lit.1 >= LIT) {
            self.lit = (now, 0.0);
        }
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

    /// `edit` is what the player had just done.
    fn show(&mut self, event: &Event, edit: Option<Edit>) {
        let world = &self.world;
        match *event {
            Event::PictureStarted => {
                self.lines = once(&world.picture.lines);
                self.cut.clear();
                self.stays = true;
                self.idle = 0.0;
                let first = world.number == 1 && self.works.is_empty() && world.lettuces == 3;
                self.quips
                    .say(if first { Cue::Opening } else { Cue::NewPicture });
            }
            Event::Written => self.written = 0.0,
            Event::Refused => {
                self.refused = 0.0;
                let full = world.used() >= world.spaces();
                self.quips.say(match edit {
                    Some(Edit::Type(key)) if full && counts(key) => Cue::PadFull,
                    Some(Edit::Go) => Cue::Blank,
                    _ => Cue::No,
                });
            }
            Event::Senseless(_) => self.quips.say(Cue::Senseless),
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
        let waits = waiting_place(&world.picture);
        let real = world.snail();
        if world.phase == Phase::Arriving {
            let t = smoothstep(0.0, ARRIVING * 0.9, world.phase_time);
            self.shown = Snail {
                at: vec2(-3.0, waits.y).lerp(waits, t),
                facing: real.facing + 90.0 * (1.0 - smoothstep(0.7, 1.0, t)),
            };
        } else {
            // While the programme is written he waits beside the start. Then he catches up with
            // where he is.
            let (at, share) = if world.phase == Phase::Writing {
                (waits, 0.14)
            } else {
                (real.at, 0.3)
            };
            let turn = (real.facing - self.shown.facing + 540.0).rem_euclid(360.0) - 180.0;
            self.shown.at = at + (self.shown.at - at) * (1.0 - share);
            self.shown.facing = real.facing - turn * (1.0 - share);
        }

        // She points at the line of the programme that has something wrong with it.
        let to = Page::new(world).called().map_or(HOME, |word| {
            vec2(PAD.x - 24.0, word.y + word.h / 2.0 + 28.0)
        });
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

    /// The key that brings the first picture nearer, for whoever has never played. Somebody who
    /// draws it in a way of their own is left to it for a while.
    fn lesson(&self) -> Option<Edit> {
        let world = &self.world;
        let teaches = world.skill.level == 1
            && world.number == 1
            && world.phase == Phase::Writing
            && self.idle > PATIENCE;
        if !teaches {
            return None;
        }
        if world.cursor < world.code.len() {
            return Some(Edit::Move(1));
        }
        let (words, answer) = (world.words(), world.answer());
        let same = words
            .iter()
            .zip(answer)
            .take_while(|(word, order)| word.order == Ok(**order))
            .count();
        let next = answer.get(same).map(|&order| write(&[order]));
        let begun = match &words[same..] {
            [] => Some(""),
            [last] => Some(&world.code[last.at.clone()]),
            _ => None,
        };
        let key = next
            .as_deref()
            .zip(begun)
            .and_then(|(next, begun)| next.strip_prefix(begun)?.chars().next());
        if let Some(key) = key {
            return Some(Edit::Type(key));
        }

        let picture = &world.picture;
        let (mut at, mut facing) = (picture.start, f32::from(picture.facing));
        let (mut lines, mut lost) = (Vec::new(), false);
        for word in &words {
            match word.order {
                Ok(Order::Forward(long)) => {
                    let to = at + way(facing) * f32::from(long);
                    lost = !picture.holds(at, to);
                    lines.push((at, to));
                    at = to;
                }
                Ok(Order::Left(angle)) => facing -= f32::from(angle),
                Ok(Order::Right(angle)) => facing += f32::from(angle),
                _ => {}
            }
            if lost {
                break;
            }
        }
        // A turn must lead somewhere.
        let turned = !matches!(
            words.last().map(|word| &word.order),
            Some(Ok(Order::Forward(_)))
        );
        if picture.is_drawn_by(&lines) {
            Some(Edit::Go)
        } else if lost || (turned && !picture.holds(at, at + way(facing))) || self.idle > STUCK {
            Some(Edit::Rub)
        } else {
            None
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
            way(self.shown.facing) * 0.8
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
            Who::Ladybird => self.bird - vec2(20.0, 57.0),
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
        ("F5", "FORWARD 5"),
        ("L  R", "TURN"),
        ("R45", "TURN 45 DEGREES"),
        ("4(F5R)", "DO IT 4 TIMES"),
        ("ENTER", "PLAY"),
        ("BACKSPACE", "RUB OUT"),
        ("C", "CLEAR"),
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
    const TYPING: bool = true;
    const SPEAKER: Option<Rect> = Some(SPEAKER);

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
        let name = world.picture.name;
        nameplate(ink, letters, name, world.number, world.score);
        let look = page::Look {
            written: self.written,
            refused: self.refused,
            lit: self.lit.0,
            stays: self.stays,
            time: self.time,
        };
        page::pad(ink, letters, world, &Page::new(world), &look);
        let look = controls::Look {
            pointer: self.pointer,
            sure: self.sure > 0.0,
            lesson: self.lesson(),
            pressed: self.pressed,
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
    /// What somebody would press or click to make this edit.
    fn pressed_for(&self, edit: Edit) -> Keys {
        let none = Keys::default();
        let key = |key: char| Keys {
            text: [Some(key), None, None, None],
            fresh: true,
            ..none
        };
        match edit {
            Edit::Type(typed) => key(typed),
            Edit::Clear => key('C'),
            Edit::Rub => Keys {
                backspace: true,
                back: true,
                ..none
            },
            Edit::Go => Keys {
                confirm: true,
                enter: true,
                ..none
            },
            Edit::Move(by) => Keys {
                left: by < 0,
                right: by > 0,
                ..none
            },
            Edit::Pick(cursor) => Keys {
                pointer: Page::new(&self.world).spot(cursor),
                click: true,
                ..none
            },
        }
    }
}

/// The paving is all in view, with its kerb, beside the pad.
const _: () = assert!(CORNER.x + FIELD.x * SIDE < PAD.x);

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(game: &mut SnailTrail, steps: usize) {
        for _ in 0..steps {
            game.play(&Keys::default(), 1, &mut Audio::silent());
        }
    }

    fn press(game: &mut SnailTrail, edit: Edit) {
        let keys = game.pressed_for(edit);
        game.play(&keys, 1, &mut Audio::silent());
    }

    /// Does what the hand points at until the snail is sent off.
    fn follow_the_hand(game: &mut SnailTrail) {
        for _ in 0..80 {
            // Longer than it takes to be stuck.
            wait(game, 370);
            let edit = game.lesson().expect("something to press");
            press(game, edit);
            if edit == Edit::Go {
                break;
            }
        }
        while game.world.phase == Phase::Drawing {
            wait(game, 1);
        }
        assert_eq!(game.world.phase, Phase::Right);
    }

    #[test]
    fn the_hand_leads_to_the_first_picture_from_nothing_and_from_a_mistake() {
        for seed in 0..20 {
            for begun in ["", "F", "F9", "LF2", "RRF1R", "90"] {
                let mut game = SnailTrail::at_picture(1, seed, 1);
                wait(&mut game, 90);
                for key in begun.chars() {
                    press(&mut game, Edit::Type(key));
                }
                // The cursor is not at the end either.
                press(&mut game, Edit::Move(-1));
                follow_the_hand(&mut game);
                wait(&mut game, 400);
                assert_eq!(
                    game.lesson(),
                    None,
                    "the second picture is the player's own"
                );
            }
        }
    }

    #[test]
    fn nobody_points_after_skill_1() {
        for level in 2..=5 {
            let mut game = SnailTrail::at_picture(level, 1, 1);
            wait(&mut game, 300);
            assert_eq!(game.lesson(), None);
        }
    }

    /// Two words that take turns are each lit no more than three times a second.
    #[test]
    fn no_word_flashes_however_fast_the_snail_goes() {
        let mut game = SnailTrail::at_picture(5, 1, 9);
        wait(&mut game, 90);
        for key in "36(FR10)".chars() {
            press(&mut game, Edit::Type(key));
        }
        press(&mut game, Edit::Go);
        press(&mut game, Edit::Go);
        assert!(game.world.hurried);
        let (mut lit, mut since, mut changes) = (game.lit.0, 0, 0);
        while game.world.phase == Phase::Drawing {
            wait(&mut game, 1);
            since += 1;
            if game.lit.0 != lit && game.lit.0.is_some() {
                assert!(lit.is_none() || since >= 10, "{since} steps");
                (lit, since, changes) = (game.lit.0, 0, changes + 1);
            }
        }
        assert!(changes > 5, "{changes}");
    }

    #[test]
    fn he_waits_beside_the_start_and_sets_off_from_it() {
        for level in 1..=5 {
            for number in 1..=crate::snail_trail::PICTURES {
                let mut game = SnailTrail::at_picture(level, 1, number);
                wait(&mut game, 200);
                let start = game.world.picture.start;
                assert!(game.shown.at.distance(start) > 0.9, "{level}, {number}");
                press(&mut game, Edit::Type('F'));
                press(&mut game, Edit::Type('9'));
                press(&mut game, Edit::Go);
                wait(&mut game, 30);
                assert!(game.shown.at.distance(game.world.snail().at) < 0.2);
            }
        }
    }
}
