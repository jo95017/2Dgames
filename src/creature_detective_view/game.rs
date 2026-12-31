//! The running game: from keys and mouse to the rules, and from the rules to the pictures.

use std::cell::OnceCell;
use std::collections::VecDeque;

use macroquad::math::{Vec2, vec2};

use super::badge::{Badge, plate, signing_in};
use super::cards;
use super::desk::{self, KNOW, burst, button, fit, hand, inside, note};
use super::detective::{Droop, Feel, droop, wren};
use super::mysteries::{Mystery, mystery_of};
use super::newspaper::{self, HIDDEN, LOWERED};
use super::office::{self, GOLD, JADE, NIGHT, RUBY, WALLPAPER};
use super::page::{NEXT, Page};
use super::pictures::kit::{CREAM, DARK, Temper};
use super::pictures::{Album, HELD, LARGE};
use super::screens;
use super::sound::{Cue, cue};
use super::wall::{FLIP, Flip, Hung, RIPPLE, TOP, Wall, framed, gaze, hang};
use crate::creature_detective::autopilot::Player;
use crate::creature_detective::{Event, Input, NAMES, Phase, Reply, World, facts};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::keys::{Keys, Way};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::raised;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// More presses than this in one frame are a cat on the keyboard.
const QUEUE: usize = 8;

/// Seconds that a large YES or NO stays, and an animal that is not the one.
const ANSWER: f32 = 1.0;
const PROTEST: f32 = 1.9;

/// When the portraits start to turn over after an answer.
const TURNING: f32 = 0.8;

/// How long the night's mystery is held up to be read, unless a key is pressed.
const READING: f32 = 3.4;

/// Half the width and height that it hides meanwhile.
const NOTE: Vec2 = vec2(265.0, 115.0);

/// How far down the YES or NO lands, and half its width and height.
const BURST: f32 = 262.0;
const BURST_SIZE: Vec2 = vec2(280.0, 168.0);

/// The middle of what is beside the detective when the questions are below him, and the size
/// of the plate with the player's name there.
const BESIDE: f32 = 1_146.0;
const PLATE: Vec2 = vec2(228.0, 28.0);

/// Everything that is drawn once and kept.
pub struct Props {
    pub album: Album,
    pub badge: Badge,
    /// The office, for each skill, and then as it is in a swapped case. Its board and desk
    /// differ in size.
    rooms: [OnceCell<Print>; 10],
    pub nights: OnceCell<Print>,
    /// The paper that a culprit hides behind.
    paper: OnceCell<Print>,
}

/// What is chosen now, in a case or a swapped one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    Card(usize),
    Question(usize),
    /// The button that says "I know".
    Know,
    /// A button under a question of the detective's: yes, no, or not sure.
    Reply(usize),
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Way(Way),
    Choose,
    Click(Vec2),
    Know,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Moment {
    Answer { question: usize, yes: bool },
    Protest { card: usize },
}

pub struct CreatureDetective {
    world: World,
    wall: Wall,
    seed: u64,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Press>,
    flips: Vec<Flip>,
    spot: Spot,
    /// Whether the next portrait to be chosen is a guess.
    guessing: bool,
    /// The card that the player is about to name.
    suspect: Option<usize>,
    moment: Option<(Moment, f32)>,
    /// Whether the player has been answered, and has yet to turn a portrait over.
    to_turn: bool,
    pointer: Vec2,
    /// Whether everybody watches the mouse, and not the chosen thing.
    by_mouse: bool,
    watched: Vec2,
    /// From 0 to 1, how far the detective has ducked to make room for a portrait.
    ducked: f32,
    points: u32,
    time: f32,
    /// Walls put up before this one, and seconds since this one was.
    walls: usize,
    opened: f32,
    /// Seconds that the page of this case has been up.
    page_time: f32,
    /// Portraits that have turned over since the last answer.
    rising: usize,
}

impl CreatureDetective {
    /// A game that begins at a later case, for tests and pictures.
    pub fn at_case(level: u8, seed: u64, number: usize) -> Self {
        let world = World::at_case(level, seed, number);
        let wall = Wall::new(&world.skill, world.is_swapped());
        Self {
            flips: deal(world.wall.len()),
            spot: first_spot(&world),
            world,
            wall,
            seed,
            waiting: VecDeque::new(),
            guessing: false,
            suspect: None,
            moment: None,
            to_turn: false,
            pointer: Vec2::ZERO,
            by_mouse: false,
            watched: vec2(500.0, 300.0),
            ducked: 0.0,
            points: 0,
            time: 0.0,
            walls: number.saturating_sub(1),
            opened: 0.0,
            page_time: 0.0,
            rising: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn mystery(&self) -> &'static Mystery {
        mystery_of(self.seed, self.walls)
    }

    pub fn spot(&self) -> Spot {
        self.spot
    }

    /// The card that somebody is asking about, if a yes or a no is waited for.
    pub fn suspect(&self) -> Option<usize> {
        let named = self
            .world
            .named
            .filter(|_| self.world.phase == Phase::Naming);
        self.suspect.or(named)
    }

    pub fn is_guessing(&self) -> bool {
        self.guessing
    }

    /// The middle of a portrait, of a question's strip and of a button, for tests.
    pub fn card_at(&self, card: usize) -> Vec2 {
        self.wall.middle(card)
    }

    pub fn question_at(&self, question: usize) -> Option<Vec2> {
        let place = self.world.offered.iter().position(|&q| q == question)?;
        let (corner, size) = self.wall.strip(place);
        Some(corner + size / 2.0)
    }

    pub fn reply_at(&self, reply: Reply) -> Vec2 {
        let (corner, size) = self.reply_button(reply as usize);
        corner + size / 2.0
    }

    pub fn know_at() -> Vec2 {
        KNOW.0 + KNOW.1 / 2.0
    }

    pub fn next_at(&self) -> Vec2 {
        let (corner, size) = self.next_button();
        corner + size / 2.0
    }

    /// Whether the case is over, and its page is up.
    fn paged(&self) -> bool {
        let over = matches!(
            self.world.phase,
            Phase::Solved | Phase::Missed | Phase::Told
        );
        over && !matches!(self.moment, Some((Moment::Protest { .. }, _)))
    }

    fn next_button(&self) -> (Vec2, Vec2) {
        if self.world.phase == Phase::Choosing {
            (vec2(330.0, self.wall.desk() + 112.0), vec2(360.0, 64.0))
        } else {
            NEXT
        }
    }

    fn reply_button(&self, k: usize) -> (Vec2, Vec2) {
        if self.suspect().is_some() {
            let left = self.wall.centre() + [-240.0, 20.0, 20.0][k];
            return (vec2(left, 602.0), vec2(220.0, 62.0));
        }
        let size = vec2([250.0, 250.0, 290.0][k], 64.0);
        (
            vec2([80.0, 350.0, 620.0][k], self.wall.desk() + 112.0),
            size,
        )
    }

    /// How many answers there are to choose from.
    fn replies(&self) -> usize {
        match self.world.phase {
            _ if self.suspect().is_some() => 2,
            Phase::Quizzing if self.world.quiz.is_some() => 3,
            _ => 0,
        }
    }

    /// Whatever is under a place in the picture, if it can be chosen now.
    fn spot_at(&self, at: Vec2) -> Option<Spot> {
        let replies = self.replies();
        if replies > 0 {
            if let Some(k) = (0..replies).find(|&k| inside(at, self.reply_button(k))) {
                return Some(Spot::Reply(k));
            }
            if self.suspect().is_some() {
                return None;
            }
        }
        let card = self.wall.under(at).map(Spot::Card);
        match self.world.phase {
            Phase::Arriving => None,
            Phase::Asking => {
                if inside(at, KNOW) {
                    return Some(Spot::Know);
                }
                let asked = (0..self.world.offered.len()).find(|&k| inside(at, self.wall.strip(k)));
                asked.map(Spot::Question).or(card)
            }
            Phase::Choosing | Phase::Quizzing | Phase::Showing => card,
            _ => None,
        }
    }

    fn step(&mut self, press: Option<Press>, audio: &mut Audio) {
        let (spot, suspect, paged) = (self.spot, self.suspect, self.paged());
        let was_thinking = self.is_thinking();
        let input = press.map(|press| self.answer(press)).unwrap_or_default();
        if self.suspect.is_some() && suspect.is_none() {
            cue(audio, Cue::Suspect);
        } else if self.spot != spot && matches!(press, Some(Press::Way(_) | Press::Know)) {
            cue(audio, Cue::Point);
        }
        self.world.step(&input, STEP);
        self.time += STEP;
        self.opened += STEP;
        self.moment = self
            .moment
            .map(|(moment, age)| (moment, age + STEP))
            .filter(|&(moment, age)| {
                age < match moment {
                    Moment::Answer { .. } => ANSWER,
                    Moment::Protest { .. } => PROTEST,
                }
            });
        let mut turned = 0;
        // What turns by itself waits for the answer to land. The player's own hand does not.
        let mut wait = 0.0;
        for event in self.world.take_events() {
            self.sound(&event, audio);
            match event {
                Event::CaseStarted => {
                    // The first wall was up before there was anything to hear.
                    if self.time > STEP * 1.5 {
                        self.walls += 1;
                        self.opened = 0.0;
                    }
                    self.wall = Wall::new(&self.world.skill, self.world.is_swapped());
                    self.flips = deal(self.world.wall.len());
                    self.spot = first_spot(&self.world);
                    self.guessing = false;
                    self.to_turn = false;
                }
                Event::Asked { question, yes } => {
                    self.moment = Some((Moment::Answer { question, yes }, 0.0));
                    self.to_turn = !self.world.skill.turns_over;
                    wait = TURNING;
                }
                Event::WrongGuess { card } => {
                    self.moment = Some((Moment::Protest { card }, 0.0));
                    wait = PROTEST - FLIP;
                }
                Event::Turned { card, down } => {
                    self.flips[card] = Flip {
                        down,
                        since: -wait - RIPPLE * turned as f32,
                    };
                    turned += 1;
                    self.to_turn &= wait > 0.0;
                }
                Event::Quizzed { .. } | Event::Named { .. } => self.spot = Spot::Reply(0),
                Event::Stumped => {
                    self.spot = Spot::Card(0);
                    // They all come back, for the player to point at one.
                    for (k, flip) in self
                        .flips
                        .iter_mut()
                        .enumerate()
                        .filter(|(_, flip)| flip.down)
                    {
                        *flip = Flip {
                            down: false,
                            since: -RIPPLE * k as f32 * 0.5,
                        };
                    }
                }
                Event::Solved { points } | Event::Told { points, .. } => self.points = points,
                Event::Refused | Event::Missed | Event::Won | Event::Lost => {}
            }
        }
        for flip in &mut self.flips {
            let waited = flip.since < 0.0;
            flip.since += STEP;
            if waited && flip.since >= 0.0 {
                cue(audio, Cue::Turn(self.rising));
                self.rising += 1;
            }
        }
        if self.is_thinking() && !was_thinking {
            cue(audio, Cue::Think);
        }
        if self.paged() {
            let before = self.page_time;
            self.page_time = if paged { before + STEP } else { 0.0 };
            let missed = self.world.phase == Phase::Missed;
            if !paged {
                cue(
                    audio,
                    match self.world.phase {
                        Phase::Missed => Cue::Missed,
                        Phase::Told => Cue::Told,
                        _ => Cue::Solved,
                    },
                );
            } else if missed && before <= HIDDEN && self.page_time > HIDDEN {
                cue(audio, Cue::Glass);
            }
        }

        let near = 1.0 - (-STEP * 14.0_f32).exp();
        let target = f32::from(u8::from(self.held().is_some()));
        self.ducked += (target - self.ducked) * near;
        let chosen = match self.spot {
            _ if self.by_mouse => self.pointer,
            Spot::Card(card) => self.wall.middle(card),
            Spot::Question(place) => self.wall.strip(place).0 + vec2(200.0, 0.0),
            Spot::Know => Self::know_at(),
            Spot::Reply(k) => self.reply_button(k).0,
        };
        self.watched += (chosen - self.watched) * near * 0.7;
    }

    fn answer(&mut self, press: Press) -> Input {
        let mut input = Input::default();
        if self.opened < READING {
            // Whatever is behind the large note cannot be meant.
            self.opened = READING;
            if matches!(press, Press::Click(at) if (at - self.burst()).abs().cmplt(NOTE).all()) {
                return input;
            }
        }
        if matches!(self.moment, Some((Moment::Protest { .. }, _))) {
            // There is only that to look at, until it has had its say.
            if !matches!(press, Press::Way(_)) {
                self.moment = self.moment.map(|(moment, _)| (moment, PROTEST));
                let turning = self.flips.iter_mut().filter(|flip| flip.since < 0.0);
                turning.for_each(|flip| flip.since = -STEP / 2.0);
            }
            return input;
        }
        if self.paged() && self.world.phase == Phase::Missed && self.page_time < LOWERED {
            // Nobody has seen yet who it was.
            if !matches!(press, Press::Way(_)) {
                self.page_time = self.page_time.max(HIDDEN);
            }
            return input;
        }
        if self.paged() || self.world.phase == Phase::Choosing {
            let clicked = matches!(press, Press::Click(at) if inside(at, self.next_button()));
            input.next = clicked || matches!(press, Press::Choose);
            if input.next || self.paged() {
                return input;
            }
        }
        match press {
            Press::Way(way) => self.go(way),
            Press::Know if self.world.phase == Phase::Asking && self.suspect.is_none() => {
                self.guessing = !self.guessing;
                self.toward_the_wall();
            }
            Press::Back => {
                if let Some(card) = self.suspect {
                    self.spot = Spot::Card(card);
                }
                self.suspect = None;
                self.guessing = false;
            }
            Press::Click(at) => {
                if let Some(spot) = self.spot_at(at) {
                    self.spot = spot;
                    self.choose(&mut input);
                }
            }
            Press::Choose => self.choose(&mut input),
            Press::Know => {}
        }
        input
    }

    /// Whether the detective is making up his mind in a swapped case.
    fn is_thinking(&self) -> bool {
        self.world.phase == Phase::Quizzing && self.world.quiz.is_none()
    }

    fn sound(&mut self, event: &Event, audio: &mut Audio) {
        let heard = match event {
            Event::CaseStarted if self.world.is_swapped() => Cue::Swap,
            Event::CaseStarted => Cue::Mystery,
            Event::Asked { yes: true, .. } => Cue::Yes,
            Event::Asked { .. } => Cue::No,
            Event::WrongGuess { .. } => Cue::Wrong,
            // What the rules turn is heard as it turns.
            Event::Turned { .. } if !self.world.skill.turns_over && !self.world.is_swapped() => {
                Cue::Hand
            }
            Event::Refused => Cue::Refused,
            Event::Quizzed { .. } => Cue::Ask,
            Event::Named { .. } => Cue::Named,
            Event::Stumped => Cue::Stumped,
            _ => return,
        };
        if !matches!(event, Event::Refused | Event::Quizzed { .. }) {
            self.rising = 0;
        }
        if matches!(event, Event::Asked { .. }) {
            cue(audio, Cue::Ask);
        }
        cue(audio, heard);
    }

    /// From a question to the portraits, to point at one.
    fn toward_the_wall(&mut self) {
        if self.guessing && !matches!(self.spot, Spot::Card(_)) {
            let up = self.world.wall.iter().position(|card| !card.down);
            self.spot = Spot::Card(up.unwrap_or(0));
        }
    }

    fn choose(&mut self, input: &mut Input) {
        if let Some(card) = self.suspect {
            let yes = self.spot == Spot::Reply(0);
            input.guess = yes.then_some(card);
            self.suspect = None;
            self.guessing &= !yes;
            self.spot = Spot::Card(card);
            return;
        }
        match (self.spot, self.world.phase) {
            (Spot::Reply(k), Phase::Quizzing | Phase::Naming) if k < self.replies() => {
                input.reply = Some([Reply::Yes, Reply::No, Reply::NotSure][k]);
            }
            (Spot::Card(card), Phase::Showing) => input.show = Some(card),
            (Spot::Card(card), Phase::Asking) => {
                if !self.guessing && !self.world.skill.turns_over {
                    input.turn = Some(card);
                } else if !self.world.wall[card].down {
                    self.suspect = Some(card);
                    self.spot = Spot::Reply(0);
                }
            }
            (Spot::Question(place), Phase::Asking) => {
                self.guessing = false;
                input.ask = self.world.offered.get(place).copied();
            }
            (Spot::Know, Phase::Asking) => {
                self.guessing = !self.guessing;
                self.toward_the_wall();
            }
            _ => {}
        }
    }

    fn go(&mut self, way: Way) {
        self.by_mouse = false;
        let replies = self.replies();
        if let (Spot::Reply(k), true) = (self.spot, replies > 0) {
            let step = match way {
                Way::Left => k.saturating_sub(1),
                Way::Right => (k + 1).min(replies - 1),
                Way::Up if self.suspect().is_none() => {
                    self.spot =
                        Spot::Card(self.wall.nearest(self.reply_button(k).0.x + 100.0, true));
                    return;
                }
                _ => k,
            };
            self.spot = Spot::Reply(step);
            return;
        }
        let asking = self.world.phase == Phase::Asking;
        let offered = self.world.offered.len();
        self.spot = match self.spot {
            Spot::Card(card) => match (self.wall.next(card, way), way) {
                (Some(card), _) => Spot::Card(card),
                (None, Way::Down) if replies > 0 => Spot::Reply(0),
                (None, Way::Right) if asking => {
                    // The question at the same height, or the nearest.
                    let down = self.wall.middle(card).y - self.wall.strip(0).0.y;
                    let place = (down / self.wall.pitch).max(0.0) as usize;
                    Spot::Question(place.min(offered - 1))
                }
                (None, Way::Up) if asking => Spot::Know,
                _ => Spot::Card(card),
            },
            Spot::Know => match way {
                Way::Down => Spot::Question(0),
                Way::Left => Spot::Card(self.wall.nearest(1_000.0, false)),
                _ => Spot::Know,
            },
            Spot::Question(place) => {
                let y = self.wall.strip(place).0.y;
                match way {
                    Way::Up if place == 0 => Spot::Know,
                    Way::Up => Spot::Question(place - 1),
                    Way::Down => Spot::Question((place + 1).min(offered - 1)),
                    Way::Left => Spot::Card(self.wall.last_beside(y)),
                    Way::Right => Spot::Question(place),
                }
            }
            // The question that this answered is gone.
            Spot::Reply(_) => Spot::Card(0),
        };
    }

    /// Where a YES or a NO lands, and the large note is read.
    fn burst(&self) -> Vec2 {
        vec2(self.wall.centre(), BURST)
    }

    /// The animal to show large beside the wall.
    fn held(&self) -> Option<usize> {
        if self.moment.is_some() {
            return None;
        }
        match (self.spot, self.world.phase) {
            (
                Spot::Card(card),
                Phase::Asking | Phase::Choosing | Phase::Quizzing | Phase::Showing,
            ) => Some(card),
            _ => None,
        }
    }

    fn feel(&self) -> Feel {
        match (self.moment, self.world.phase) {
            (Some((Moment::Answer { yes: true, .. }, _)), _) => Feel::Yes,
            (Some((Moment::Answer { yes: false, .. }, _)), _) => Feel::No,
            (Some((Moment::Protest { .. }, _)), _) => Feel::Oops,
            _ if self.is_thinking() => Feel::Think,
            (_, Phase::Naming) => Feel::Sure,
            (_, Phase::Showing) => Feel::Stumped,
            _ if self.suspect.is_some() || self.guessing => Feel::Think,
            _ => Feel::Calm,
        }
    }

    /// Whether the whole of a portrait is behind a large YES or NO.
    fn covered(&self, card: usize) -> bool {
        let landed = matches!(self.moment, Some((Moment::Answer { .. }, age)) if (0.13..0.84).contains(&age));
        let far = (self.wall.middle(card) - self.burst()).abs() + self.wall.art / 2.0 + 14.0;
        landed && (far / (BURST_SIZE * 0.72)).length() < 1.0
    }

    fn draw_wall(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let chosen = match self.spot {
            Spot::Card(card) if self.held().is_some() => Some(card),
            _ => None,
        };
        let order = (0..world.wall.len())
            .filter(|&card| Some(card) != chosen && !self.covered(card))
            .map(Some);
        for card in order.chain([None]).chain(chosen.map(Some)) {
            let Some(card) = card else {
                // The thread goes over all of them but the chosen one, which is in front.
                self.wall.thread(ink, |card| !self.flips[card].shows().0);
                continue;
            };
            let animal = world.wall[card].animal;
            let is_chosen = Some(card) == chosen;
            let temper = if is_chosen {
                Temper::Keen
            } else {
                Temper::Itself
            };
            let hung = Hung {
                portrait: props.album.at(animal, self.wall.art),
                name: (world.skill.level <= 3).then(|| world.name(animal)),
                flip: self.flips[card],
                gaze: gaze(temper, self.watched, self.time),
                chosen: f32::from(u8::from(is_chosen)),
            };
            hang(ink, letters, &self.wall, card, &hung);
        }
    }

    /// The detective, his colleague, and the portrait that they are looking at.
    fn draw_agency(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let desk = self.wall.desk();
        let feel = self.feel();
        let room = desk - TOP;
        let (middle, wide) = (self.wall.aside(), 1_280.0 - self.wall.edge());
        let (size, stand) = ((room / 385.0).min(wide / 224.0), 1.0 - self.ducked);
        let named = self.held().map(|card| world.name(world.wall[card].animal));
        let style = hand(20.0, NIGHT).weight(0.19);
        let lines = named.map_or(Vec::new(), |name| letters.lines(name, &style, wide - 42.0));
        // Down far enough to see the portrait, with his eyes just under its name.
        let eyes = desk - 183.0 * size;
        let sunk = if self.wall.beside {
            0.0
        } else {
            self.ducked * (252.0 + 33.0 * lines.len() as f32 - eyes).max(0.0)
        };
        let dog = Droop {
            feel,
            hat: !world.is_swapped(),
            towards: self.watched,
            time: self.time,
        };
        // He sinks behind the desk, which is drawn after him.
        droop(ink, vec2(middle, desk + sunk), size, &dog);
        // Beside the wall there is room for both of them, and for the player's own plate.
        let beside = self.wall.beside;
        let held = if beside {
            (room - 88.0).min(HELD)
        } else {
            HELD
        };
        let at = if beside {
            vec2(BESIDE, TOP + 12.0 + held / 2.0)
        } else {
            vec2(middle, 138.0)
        };
        if let Some(card) = self.held() {
            let animal = world.wall[card].animal;
            let drop = vec2(0.0, -230.0 * stand);
            framed(
                ink,
                &props.album,
                animal,
                at + drop,
                held,
                0.02,
                &gaze(Temper::Keen, self.pointer_or(vec2(500.0, 700.0)), self.time),
            );
            for (k, line) in lines.iter().enumerate() {
                note(
                    ink,
                    letters,
                    line,
                    at + drop + vec2(0.0, held / 2.0 + 20.0 + 33.0 * k as f32),
                    if beside { 17.0 } else { 20.0 },
                    GOLD,
                    NIGHT,
                );
            }
        }
        wren(
            ink,
            vec2(middle - 92.0 * size.min(1.0), desk - 4.0),
            0.95 * if beside { (size * 1.3).min(1.0) } else { 1.0 },
            feel,
            self.watched,
            self.time,
        );
    }

    /// The night's mystery: large when a case opens, then on a pin above the detective.
    fn draw_mystery(&self, ink: &mut Ink, letters: &Lettering) {
        let away = ((self.opened - READING) / 0.4).clamp(0.0, 1.0);
        let away = away * away * (3.0 - 2.0 * away);
        // It makes room for a portrait.
        let lift = if away < 1.0 { 0.0 } else { self.ducked };
        // On a busy wall it is read once, and put away.
        let busy = away >= 1.0 && self.world.skill.level > 2;
        if busy || lift > 0.9 || matches!(self.moment, Some((Moment::Answer { .. }, _))) {
            return;
        }
        let landing = 1.0 + 0.7 * (1.0 - self.opened / 0.16).max(0.0);
        let size = (2.5 + (1.0 - 2.5) * away) * landing;
        let small = vec2(BESIDE, 104.0 - 134.0 * lift);
        let middle = self.burst() + (small - self.burst()) * away;
        let style = hand(17.0 * size, NIGHT).weight(0.19).lightest().centred();
        let lines = letters.lines(self.mystery().question, &style, 190.0 * size);
        let tall = 31.0 + 21.0 * lines.len() as f32;
        let tilt = 0.03 - 0.05 * away;
        let place =
            |x: f32, y: f32| middle + Vec2::from_angle(tilt).rotate(vec2(x, y - tall / 2.0)) * size;
        let sheet = [
            place(-107.0, 0.0),
            place(107.0, 0.0),
            place(107.0, tall),
            place(-107.0, tall),
        ];
        ink.convex(
            &sheet.map(|at| at + vec2(4.0, 6.0) * size),
            fade(DARK, 0.45),
        );
        ink.convex(&sheet, hex(0xffe49c));
        let head = format!("CASE {}", self.world.number);
        let red = hand(12.0 * size, RUBY)
            .weight(0.2)
            .spread(0.08)
            .lightest()
            .centred();
        letters.write(ink, &head, place(0.0, 9.0), &red);
        for (k, line) in lines.iter().enumerate() {
            letters.write(ink, line, place(0.0, 26.0 + 21.0 * k as f32), &style);
        }
        ink.circle(place(0.0, 1.0), 4.5 * size, RUBY);
    }

    fn pointer_or(&self, other: Vec2) -> Vec2 {
        if self.by_mouse { self.pointer } else { other }
    }

    /// The detective's side of a swapped case, on the desk.
    fn draw_interview(&self, ink: &mut Ink, letters: &Lettering, badge: &Badge) {
        let world = &self.world;
        let desk = self.wall.desk();
        let corner = vec2(40.0, desk + 22.0);
        let words = match (world.phase, world.quiz) {
            (Phase::Choosing | Phase::Arriving, _) => {
                "Think of an animal on the wall. Do not tell me which!"
            }
            (Phase::Quizzing, Some(question)) => facts::questions()[question].text,
            (Phase::Quizzing, None) => "Hmm. Let me think...",
            (Phase::Showing, _) => "I give up! Show me on the wall. Which one was it?",
            _ => "",
        };
        // His words, on a sheet with a corner that points at him.
        let sheet = [
            corner,
            corner + vec2(856.0, 0.0),
            corner + vec2(856.0, 72.0),
            corner + vec2(0.0, 72.0),
        ];
        ink.convex(&sheet.map(|at| at + vec2(6.0, 7.0)), fade(DARK, 0.45));
        ink.convex(
            &[
                corner + vec2(850.0, 8.0),
                corner + vec2(1_000.0, -8.0),
                corner + vec2(850.0, 44.0),
            ],
            CREAM,
        );
        ink.convex(&sheet, CREAM);
        let style = Style::new(28.0, NIGHT).weight(0.18).narrow(0.9);
        fit(
            ink,
            letters,
            words,
            corner + vec2(24.0, 22.0),
            &style,
            808.0,
        );
        if world.phase == Phase::Choosing {
            button(
                ink,
                letters,
                self.next_button(),
                "I HAVE ONE!",
                JADE,
                self.held().is_none() || !self.by_mouse,
            );
        }
        if world.phase == Phase::Quizzing && world.quiz.is_some() {
            for (k, (word, colour)) in [("YES", JADE), ("NO", RUBY), ("NOT SURE", hex(0x5c50b0))]
                .into_iter()
                .enumerate()
            {
                button(
                    ink,
                    letters,
                    self.reply_button(k),
                    word,
                    colour,
                    self.spot == Spot::Reply(k),
                );
            }
        }
        office::lamp(ink, vec2(968.0, desk + 192.0), 0.86);
        // Whose desk is it now?
        let at = vec2(1_146.0, desk + 176.0);
        plate(ink, letters, badge, at, vec2(236.0, 54.0));
        if let Some(&(question, yes)) = world.asked.last() {
            let said = format!(
                "YOU SAID {}:  {}",
                if yes { "YES" } else { "NO" },
                facts::questions()[question].text
            );
            fit(
                ink,
                letters,
                &said,
                vec2(60.0, desk + 186.0),
                &hand(15.0, mix(CREAM, JADE, 0.3)).light(),
                800.0,
            );
        }
    }

    /// One animal under a hard light, and the question of the night.
    fn draw_suspect(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let protest = match self.moment {
            Some((Moment::Protest { card }, age)) => Some((card, age)),
            _ => None,
        };
        let Some(card) = protest.map(|(card, _)| card).or(self.suspect()) else {
            return;
        };
        let world = &self.world;
        let centre = self.wall.centre();
        let animal = world.wall[card].animal;
        let (dark, desk) = (hex(0x0c0830), self.wall.desk());
        let wide = self.wall.edge() + 26.0;
        if self.wall.beside {
            ink.rect(-20.0, 46.0, wide, 700.0, fade(dark, 0.8));
        } else {
            ink.rect(-20.0, 46.0, wide, desk - 46.0, fade(dark, 0.8));
            ink.rect(-20.0, desk, 1_340.0, 400.0, fade(dark, 0.8));
        }
        // The lamp swings a little.
        let sway = 26.0 * (self.time * 1.7).sin();
        let top = vec2(centre + sway * 0.4, 44.0);
        for (wide, strong) in [(330.0, 0.12), (250.0, 0.16)] {
            ink.convex(
                &[
                    top - vec2(26.0, 0.0),
                    top + vec2(26.0, 0.0),
                    vec2(centre + sway + wide, 596.0),
                    vec2(centre + sway - wide, 596.0),
                ],
                fade(hex(0xffe890), strong),
            );
        }
        ink.convex(
            &[
                top + vec2(-22.0, 0.0),
                top + vec2(22.0, 0.0),
                top + vec2(44.0, 24.0),
                top + vec2(-44.0, 24.0),
            ],
            hex(0x10a468),
        );
        ink.convex(
            &[
                top + vec2(-34.0, 24.0),
                top + vec2(34.0, 24.0),
                top + vec2(26.0, 32.0),
                top + vec2(-26.0, 32.0),
            ],
            hex(0xfff4c0),
        );

        let (temper, tilt) = match protest {
            Some((_, age)) => (
                Temper::Offended,
                0.05 * (age * 30.0).sin() * (1.0 - age).max(0.0),
            ),
            _ => (Temper::Shifty, 0.012 * (self.time * 3.0).sin()),
        };
        framed(
            ink,
            &props.album,
            animal,
            vec2(centre, 274.0),
            348.0,
            tilt,
            &gaze(temper, vec2(centre, 900.0), self.time),
        );

        let name = world.name(animal);
        let the = |before: &str, after: &str| format!("{before} the {name}{after}");
        let (words, colour) = match protest {
            Some(_) => (format!("Not me! said the {name}"), hex(0xff9cac)),
            None if world.phase == Phase::Naming => (the("You are thinking of", "!"), GOLD),
            None => (the("Is it", "?"), GOLD),
        };
        let style = Style::new(36.0, colour).weight(0.2).narrow(0.92).centred();
        let wide = letters.width(&words, &style);
        let style = style.narrow(0.92 * ((self.wall.edge() - 40.0) / wide).min(1.0));
        raised(ink, letters, &words, vec2(centre, 496.0), &style, DARK);
        if protest.is_some() {
            let laugh = match self.world.phase {
                Phase::Missed => "and that was the last question",
                _ => "It cost a question. Nobody is cross. Well, one of us",
            };
            letters.write(
                ink,
                laugh,
                vec2(centre, 556.0),
                &hand(20.0, CREAM).centred(),
            );
            return;
        }
        button(
            ink,
            letters,
            self.reply_button(0),
            "YES",
            JADE,
            self.spot == Spot::Reply(0),
        );
        button(
            ink,
            letters,
            self.reply_button(1),
            "NO",
            RUBY,
            self.spot == Spot::Reply(1),
        );
    }

    /// YES or NO, larger than anything else in the room.
    fn draw_answer(&self, ink: &mut Ink, letters: &Lettering) {
        let Some((Moment::Answer { question, yes }, age)) = self.moment else {
            return;
        };
        let landing = 1.0 + 1.3 * (1.0 - age / 0.13).max(0.0);
        let leaving = ((ANSWER - age) / 0.14).min(1.0);
        let size = landing * leaving.max(0.02);
        let at = self.burst();
        let (word, colour) = if yes { ("YES!", JADE) } else { ("NO!", RUBY) };
        burst(ink, at, BURST_SIZE * size, colour, 0.06 * (age * 3.0).sin());
        let style = Style::new(112.0 * size, CREAM).weight(0.22).centred();
        raised(
            ink,
            letters,
            word,
            at - vec2(0.0, 68.0 * size),
            &style,
            mix(colour, DARK, 0.6),
        );
        if age > 0.12 && leaving >= 1.0 {
            note(
                ink,
                letters,
                facts::questions()[question].text,
                at + vec2(0.0, 98.0),
                21.0,
                CREAM,
                NIGHT,
            );
        }
    }
}

/// A new wall of portraits, still face down, each about to turn.
fn deal(count: usize) -> Vec<Flip> {
    (0..count)
        .map(|k| Flip {
            down: false,
            since: -0.15 - 0.75 * k as f32 / count as f32,
        })
        .collect()
}

fn first_spot(world: &World) -> Spot {
    if world.is_swapped() {
        Spot::Reply(0)
    } else {
        Spot::Question(0)
    }
}

impl Act for CreatureDetective {
    const FOLDER: &'static str = "creature-detective";
    const START: &'static str = "OPEN THE CASE";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "LOOK ROUND"),
        ("ENTER", "CHOOSE"),
        ("MOUSE", "POINT, CLICK"),
        ("G", "GUESS"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: CREAM,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: RUBY,
        lit: GOLD,
        bright: CREAM,
    };
    const MOUSE: bool = true;
    const SHEET: Option<&'static str> = Some("cards");
    const EXTRA: Option<&'static str> = Some("YOUR NAME");

    type Props = Props;

    fn props(testing: bool) -> Props {
        let mut sizes = Wall::sizes();
        sizes.extend([HELD, LARGE]);
        Props {
            album: Album::new(&sizes),
            badge: Badge::load(testing, Self::FOLDER),
            rooms: Default::default(),
            nights: OnceCell::new(),
            paper: OnceCell::new(),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_case(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        if keys.pointer != self.pointer || keys.click {
            self.by_mouse = true;
            self.pointer = keys.pointer;
            if let Some(spot) = self.spot_at(keys.pointer) {
                if spot != self.spot {
                    cue(audio, Cue::Point);
                }
                self.spot = spot;
            }
        }
        let typed = keys.letter.filter(|_| keys.fresh);
        let press = match () {
            () if keys.click => Some(Press::Click(keys.pointer)),
            () if keys.confirm => Some(Press::Choose),
            () if keys.backspace => Some(Press::Back),
            () if typed == Some(b'G') => Some(Press::Know),
            () => keys.way.map(Press::Way),
        };
        if let Some(press) = press.filter(|_| self.waiting.len() < QUEUE) {
            self.waiting.push_back(press);
        }
        for _ in 0..steps {
            let press = self.waiting.pop_front();
            self.step(press, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let player = Player::steady(self.world.skill.level, self.seed);
        self.point(&player.decide(&self.world))
    }

    fn give_up(&self) -> Keys {
        // One case goes well. After that, everybody is accused but the one who did it.
        let world = &self.world;
        if world.number == 1 || world.is_swapped() || world.phase != Phase::Asking {
            return self.autopilot();
        }
        let soon = (world.time * 2.0) as i64 != ((world.time - STEP) * 2.0) as i64;
        let wrong = |&card: &usize| card != world.secret && !world.wall[card].down;
        let guess = (0..world.wall.len()).find(wrong).filter(|_| soon);
        self.point(&Input {
            guess,
            ..Input::default()
        })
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
        match self.moment {
            Some((Moment::Answer { .. }, age)) if (0.12..0.4).contains(&age) => {
                vec2((age * 90.0).sin(), (age * 71.0).cos()) * 7.0 * (0.4 - age) / 0.28
            }
            _ => Vec2::ZERO,
        }
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, props, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let which = usize::from(self.world.skill.level - 1) + 5 * usize::from(!self.wall.beside);
        ink.print(props.rooms[which].get_or_init(|| Print::new(1.5, |ink| room(ink, &self.wall))));
        if self.paged() || matches!(self.world.phase, Phase::Won | Phase::Lost) {
            ink.rect(-20.0, -20.0, 1_320.0, 760.0, fade(hex(0x100a3c), 0.82));
            return;
        }
        self.draw_wall(ink, letters, props);
        self.draw_agency(ink, letters, props);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        if self.paged() || matches!(world.phase, Phase::Won | Phase::Lost) {
            Page {
                world,
                album: &props.album,
                badge: &props.badge,
                points: self.points,
                age: self.page_time,
                mystery: self.mystery(),
                paper: props.paper.get_or_init(|| newspaper::front_page(letters)),
                time: self.time,
                pointer: self.pointer_or(vec2(700.0, 640.0)),
            }
            .draw(ink, letters);
            return;
        }
        let left = if self.wall.beside {
            self.wall.edge() + 6.0
        } else {
            -20.0
        };
        office::desk(ink, left, self.wall.desk());
        // Whatever lies on the desk is put away while a suspect is looked at.
        let busy =
            self.suspect().is_some() || matches!(self.moment, Some((Moment::Protest { .. }, _)));
        if world.is_swapped() {
            brim(ink);
            if !busy {
                self.draw_interview(ink, letters, &props.badge);
            }
        } else {
            ink.rect(-4.0, -4.0, 1_290.0, 48.0, NIGHT);
            ink.rect(-4.0, 43.0, 1_290.0, 2.4, GOLD);
            let chosen = match self.spot {
                Spot::Question(place) => Some(place),
                _ => None,
            };
            let live = world.questions_left > 0;
            plate(
                ink,
                letters,
                &props.badge,
                vec2(BESIDE, self.wall.desk() + 2.0),
                PLATE,
            );
            if !busy {
                desk::questions(ink, letters, world, &self.wall, chosen, live, self.time);
                self.advise(ink, letters);
            }
        }
        desk::brass(ink, letters, world, self.guessing, self.spot == Spot::Know);
        if !busy {
            self.draw_mystery(ink, letters);
        }
        self.draw_suspect(ink, letters, props);
        self.draw_answer(ink, letters);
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

    /// A new detective says who they are before the first case.
    fn asks_first(props: &Props) -> bool {
        props.badge.name().is_none()
    }

    fn update_extra(props: &mut Props, keys: &Keys, audio: &mut Audio) -> bool {
        props.badge.write(keys, audio)
    }

    fn draw_extra(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        signing_in(ink, letters, props, time);
    }

    fn draw_sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        cards::sheet(ink, letters, &props.album, time);
    }
}

impl CreatureDetective {
    /// The clicks and keys that do what the rules are asked for.
    fn point(&self, input: &Input) -> Keys {
        let click = |at: Vec2| Keys {
            pointer: at,
            click: true,
            ..Keys::default()
        };
        let idle = Keys {
            pointer: self.pointer,
            ..Keys::default()
        };
        if self.suspect.is_some() {
            // Long enough to look it in the eye.
            let slow = (self.world.time * 1.4) as i64 != ((self.world.time - STEP) * 1.4) as i64;
            return if slow {
                click(self.reply_at(Reply::Yes))
            } else {
                idle
            };
        }
        let world = &self.world;
        match *input {
            Input {
                guess: Some(card), ..
            } => {
                if world.skill.turns_over || self.guessing {
                    click(self.card_at(card))
                } else {
                    Keys {
                        letter: Some(b'G'),
                        fresh: true,
                        ..idle
                    }
                }
            }
            Input {
                ask: Some(question),
                ..
            } => self.question_at(question).map_or(idle, click),
            Input {
                turn: Some(card), ..
            }
            | Input {
                show: Some(card), ..
            } => click(self.card_at(card)),
            Input {
                reply: Some(reply), ..
            } => click(self.reply_at(reply)),
            Input { next: true, .. } => Keys {
                confirm: true,
                enter: true,
                ..idle
            },
            _ => idle,
        }
    }

    /// A slip of paper over the foot of the board, when there is something to say.
    fn advise(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        if world.phase != Phase::Asking || self.moment.is_some() {
            return;
        }
        let words = if self.guessing {
            "WHO DID IT? CHOOSE AN ANIMAL"
        } else if world.questions_left == 0 {
            "NO QUESTIONS LEFT. CHOOSE AN ANIMAL AND HOPE"
        } else if self.to_turn {
            "NOW TURN OVER EVERY ONE THAT DOES NOT FIT"
        } else {
            return;
        };
        let bob = 2.5 * (self.time * 5.0).sin();
        note(
            ink,
            letters,
            words,
            vec2(self.wall.centre(), 696.0 + bob),
            19.0,
            GOLD,
            NIGHT,
        );
    }
}

/// The office at night, without anybody in it.
fn room(ink: &mut Ink, wall: &Wall) {
    ink.rect(-20.0, -20.0, 1_320.0, 760.0, WALLPAPER);
    let corner = vec2(wall.edge() + 18.0, 60.0);
    let size = vec2(1_266.0 - corner.x, wall.desk() - 60.0);
    office::night(ink, corner, size, vec2(wall.aside() + 26.0, 178.0), 74.0);
    office::window(ink, corner, size, (2, 2));
    office::board(ink, wall.corner, wall.size);
}

/// In a swapped case the player wears the hat, and sees its brim.
fn brim(ink: &mut Ink) {
    let edge = |deep: f32| -> Vec<Vec2> {
        let mut points: Vec<Vec2> = (0..=24)
            .map(|k| {
                let t = k as f32 / 12.0 - 1.0;
                vec2(640.0 + 720.0 * t, deep - 34.0 * t * t)
            })
            .collect();
        points.extend([vec2(1_360.0, -30.0), vec2(-80.0, -30.0)]);
        points
    };
    ink.convex(&edge(72.0), fade(DARK, 0.45));
    ink.convex(&edge(62.0), hex(0x3c3478));
    ink.convex(&edge(56.0), hex(0x2c2460));
}
