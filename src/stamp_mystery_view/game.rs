//! The Stamp Mystery as an [`Act`]: what the keys and the mouse do, and what moves.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::book::GOLD;
use super::charts::{self, MAP};
use super::country::THUMP;
use super::play;
use super::props::Props;
use super::sound::{Cue, cue};
use super::{collection, screens};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::{Keys, Way};
use crate::shared::lettering::Lettering;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use crate::stamp_mystery::autopilot::Player;
use crate::stamp_mystery::map;
use crate::stamp_mystery::{Event, Input, NAMES, Phase, World, facts};

/// Seconds that the postmaster takes to hop to another place.
pub const HOP: f32 = 0.6;
/// Seconds that a wrong answer is on his mind.
pub const SORRY: f32 = 2.0;

/// What is chosen, or pointed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A place on the page of countries.
    Choice(usize),
    /// The button for the next clue.
    More,
    /// A part of the world.
    Chart(usize),
    /// A country on a chart.
    Pin(usize),
    /// The button that goes back to the world.
    Out,
    /// The pointer is on nothing in particular.
    Nowhere,
}

/// Words that rise from the page.
#[derive(Debug, Clone)]
pub struct Pop {
    pub text: String,
    pub at: Vec2,
    pub age: f32,
    pub colour: Color,
}

/// One print of an inky foot.
#[derive(Debug, Clone, Copy)]
pub struct Track {
    pub at: Vec2,
    pub way: Vec2,
    pub size: f32,
    pub age: f32,
}

/// Where the postmaster goes: a place for his feet, and his size there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    pub at: Vec2,
    pub size: f32,
}

/// The postmaster's plane on the map.
#[derive(Debug, Clone, Copy)]
pub struct Flight {
    pub at: Vec2,
    pub goal: Vec2,
    /// 0 to the right, and more clockwise.
    pub heading: f32,
}

impl Flight {
    /// It comes in from the lower left.
    fn new() -> Self {
        let at = vec2(MAP.x + 60.0, MAP.bottom() - 60.0);
        Self {
            at,
            goal: at + vec2(90.0, -110.0),
            heading: 0.0,
        }
    }

    fn step(&mut self, dt: f32) {
        let off = self.goal - self.at;
        let far = off.length();
        if far > 1.0 {
            let pace = (far * 7.0).clamp(40.0, 1_600.0) * dt;
            self.at += off / far * pace.min(far);
        }
        // Once there, it turns its nose to the right again.
        let want = if far > 8.0 { off.y.atan2(off.x) } else { 0.0 };
        let turn = (want - self.heading + PI).rem_euclid(TAU) - PI;
        self.heading += turn * (dt * 11.0).min(1.0);
    }
}

/// Whatever moves, which the rules know nothing of.
#[derive(Debug, Clone)]
pub struct Show {
    /// Seconds since the newest clue turned up.
    pub clue: f32,
    /// Seconds since a wrong answer, and what it was.
    pub wrong: f32,
    pub mistaken: Option<usize>,
    /// Seconds since something could not be done.
    pub refused: f32,
    /// Seconds since the map opened where it is.
    pub unfolded: f32,
    /// The points of a letter just solved, and whether its stamp is new.
    pub earned: (u32, bool),
    pub pops: Vec<Pop>,
    pub tracks: Vec<Track>,
    pub from: Stand,
    pub to: Stand,
    pub hop: f32,
    pub flight: Flight,
    pub shake: f32,
}

impl Show {
    fn new(stand: Stand) -> Self {
        Self {
            clue: 9.0,
            wrong: 9.0,
            mistaken: None,
            refused: 9.0,
            unfolded: 9.0,
            earned: (0, false),
            pops: Vec::new(),
            tracks: Vec::new(),
            from: stand,
            to: stand,
            hop: HOP,
            flight: Flight::new(),
            shake: 0.0,
        }
    }

    fn step(&mut self, dt: f32) {
        for clock in [
            &mut self.clue,
            &mut self.wrong,
            &mut self.refused,
            &mut self.unfolded,
            &mut self.hop,
        ] {
            *clock += dt;
        }
        self.flight.step(dt);
        self.shake = (self.shake - dt * 2.6).max(0.0);
        for pop in &mut self.pops {
            pop.age += dt;
        }
        self.pops.retain(|pop| pop.age < 1.8);
        for track in &mut self.tracks {
            track.age += dt;
        }
        self.tracks.retain(|track| track.age < 5.0);
    }

    fn go(&mut self, to: Stand) {
        if to == self.to {
            return;
        }
        (self.from, self.to, self.hop) = (self.to, to, 0.0);
        let way = to.at - self.from.at;
        let steps = (way.length() / 26.0) as usize;
        for k in 1..steps {
            let side = if k % 2 == 0 { 7.0 } else { -7.0 };
            let at = self.from.at + way * k as f32 / steps as f32;
            self.tracks.push(Track {
                at: at + way.normalize_or_zero().perp() * side,
                way,
                size: to.size,
                // Dry first where he trod first.
                age: -HOP * k as f32 / steps as f32,
            });
        }
    }

    fn pop(&mut self, text: String, at: Vec2, colour: Color) {
        self.pops.push(Pop {
            text,
            at,
            age: 0.0,
            colour,
        });
    }
}

/// Seconds after a map opens before a country on it can be the answer.
const OPENING: f32 = 0.5;

pub struct StampMystery {
    pub(super) world: World,
    pub(super) spot: Spot,
    /// Which chart the map shows. 0 is the world.
    pub(super) chart: usize,
    pub(super) pointer: Vec2,
    pub(super) show: Show,
    /// What was asked for and has not been answered yet, because no step has run.
    pending: Input,
    kept: std::rc::Rc<super::props::Kept>,
    player: Player,
}

impl StampMystery {
    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn spot(&self) -> Spot {
        self.spot
    }

    /// Which chart the map shows. 0 is the world.
    pub fn chart(&self) -> usize {
        self.chart
    }

    /// A game that begins at a later letter, for tests and pictures.
    pub fn at_letter(level: u8, seed: u64, number: usize, props: &Props) -> Self {
        let world = World::with_album(level, seed, number, props.kept.album());
        let mut game = Self {
            spot: Spot::Nowhere,
            chart: 0,
            pointer: Vec2::ZERO,
            show: Show::new(play::stand(&world)),
            pending: Input::default(),
            kept: props.kept.clone(),
            player: Player::steady(level, seed),
            world,
        };
        game.arrive();
        game
    }

    /// Any letter to any country, for tests and pictures.
    pub fn with_letter(
        level: u8,
        number: usize,
        secret: usize,
        page: Vec<usize>,
        props: &Props,
    ) -> Self {
        let mut game = Self::at_letter(level, 1, number, props);
        game.world.secret = secret;
        if !game.world.is_swapped() {
            game.world.page = page;
        }
        game
    }

    /// Shows so many clues at once, for tests and pictures.
    pub fn reveal(&mut self, clues: usize) {
        self.world.shown = clues.min(self.world.clues.len());
        self.show = Show::new(play::stand(&self.world));
    }

    /// Opens a chart, for tests and pictures.
    pub fn look_at(&mut self, chart: usize) {
        self.chart = chart;
        self.spot = self.first();
        self.show.unfolded = 9.0;
        self.steer();
        self.show.flight.at = self.show.flight.goal;
    }

    /// Lets the letter arrive and some time go by, for tests and pictures.
    pub fn wait(&mut self, seconds: f32) {
        self.world.phase = Phase::Reading;
        self.world.phase_time = 9.0;
        self.world.time += seconds;
    }

    /// Answers with these countries, one after another, and lets some time go by, for pictures.
    pub(super) fn answer(&mut self, codes: &[&str], seconds: f32) {
        let mut audio = Audio::silent();
        for code in codes {
            self.pending.answer = facts::by_code(code);
            self.step(&mut audio);
        }
        for _ in 0..(seconds / STEP) as usize {
            self.step(&mut audio);
        }
    }

    /// Whether the letter names its country, and the map is open.
    pub fn is_map(&self) -> bool {
        self.world.is_swapped()
    }

    /// Everything that can be chosen now, and where to point for it.
    pub fn targets(&self) -> Vec<(Spot, Vec2)> {
        let mut targets = Vec::new();
        if !self.is_map() {
            let count = self.world.page.len();
            for k in 0..count {
                let middle = super::book::middle(play::choice(k, count));
                targets.push((Spot::Choice(k), middle));
            }
        } else if self.chart == 0 {
            for chart in 1..map::charts().len() {
                targets.push((Spot::Chart(chart), charts::chart_spot(chart)));
            }
        } else {
            for pin in &map::charts()[self.chart].pins {
                // One or two lie beyond the edge of the picture.
                let at = charts::in_picture(pin.at);
                if MAP.contains(at) {
                    targets.push((Spot::Pin(pin.country), at));
                }
            }
            targets.push((Spot::Out, super::book::middle(play::OUT)));
        }
        targets.push((Spot::More, super::book::middle(self.more_place())));
        targets
    }

    pub(super) fn more_place(&self) -> Rect {
        if self.is_map() {
            play::MORE_BY_MAP
        } else {
            play::MORE
        }
    }

    /// What is under the pointer.
    fn under(&self, at: Vec2) -> Option<Spot> {
        if self.more_place().contains(at) {
            return Some(Spot::More);
        }
        if !self.is_map() {
            let count = self.world.page.len();
            return (0..count)
                .find(|&k| play::choice(k, count).contains(at))
                .map(Spot::Choice);
        }
        if self.chart > 0 && play::OUT.contains(at) {
            return Some(Spot::Out);
        }
        if !MAP.contains(at) {
            return None;
        }
        if self.chart == 0 {
            charts::chart_at(at).map(Spot::Chart)
        } else {
            map::pick(self.chart, charts::on_map(at)).map(Spot::Pin)
        }
    }

    /// The nearest thing that way. What lies more to one side than ahead comes last. From a
    /// country whose pin is beyond the edge of the picture, it is where the keys begin.
    fn beyond(&self, way: Way) -> Option<Spot> {
        let targets = self.targets();
        let Some(&(_, from)) = targets.iter().find(|(spot, _)| *spot == self.spot) else {
            return Some(self.first());
        };
        let ahead = match way {
            Way::Up => vec2(0.0, -1.0),
            Way::Down => vec2(0.0, 1.0),
            Way::Left => vec2(-1.0, 0.0),
            Way::Right => vec2(1.0, 0.0),
        };
        let cost = |at: Vec2| {
            let off = at - from;
            let (along, aside) = (off.dot(ahead), off.perp_dot(ahead).abs());
            let last = if aside > along { 1e4 } else { 0.0 };
            (along > 0.5).then_some(along + 2.0 * aside + last)
        };
        targets
            .iter()
            .filter(|(spot, _)| *spot != self.spot)
            .filter_map(|&(spot, at)| cost(at).map(|cost| (spot, cost)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(spot, _)| spot)
    }

    /// Where the keys begin.
    fn first(&self) -> Spot {
        if !self.is_map() {
            return Spot::Choice(0);
        }
        if self.chart == 0 {
            return Spot::Chart(1);
        }
        let middle = vec2(map::WIDE, map::HIGH) / 2.0;
        let pins = map::charts()[self.chart].pins.iter();
        let near = pins.min_by(|a, b| a.at.distance(middle).total_cmp(&b.at.distance(middle)));
        near.map_or(Spot::Out, |pin| Spot::Pin(pin.country))
    }

    fn choose(&mut self, spot: Spot, audio: &mut Audio) {
        if spot != self.spot {
            self.spot = spot;
            self.steer();
            if spot != Spot::Nowhere {
                cue(audio, Cue::Point);
            }
        }
    }

    /// Sends the plane to whatever is chosen on the map.
    fn steer(&mut self) {
        let goal = match self.spot {
            Spot::Pin(country) => charts::beside(self.chart, country),
            Spot::Chart(chart) => Some(charts::beside_frame(chart)),
            _ => None,
        };
        if let Some(goal) = goal {
            self.show.flight.goal = goal;
        }
    }

    fn open(&mut self, chart: usize, audio: &mut Audio) {
        let left = std::mem::replace(&mut self.chart, chart);
        self.show.unfolded = 0.0;
        self.spot = if chart == 0 {
            Spot::Chart(left.max(1))
        } else {
            self.first()
        };
        self.steer();
        cue(audio, if chart == 0 { Cue::Fold } else { Cue::Unfold });
    }

    /// Does what the chosen thing is for.
    fn act(&mut self, audio: &mut Audio) {
        match self.spot {
            Spot::Choice(k) => self.pending.answer = self.world.page.get(k).copied(),
            // A second press on the world must not answer on the chart that it opened.
            Spot::Pin(country) if self.show.unfolded > OPENING => {
                self.pending.answer = Some(country);
            }
            Spot::Pin(_) => {}
            Spot::More => self.pending.more = true,
            Spot::Chart(chart) => self.open(chart, audio),
            Spot::Out => self.open(0, audio),
            Spot::Nowhere => {}
        }
    }

    /// Answers the player. What the rules have to do waits for the next step.
    fn read(&mut self, keys: &Keys, audio: &mut Audio) {
        let pointed = keys.pointer != self.pointer || keys.click;
        self.pointer = keys.pointer;
        match self.world.phase {
            Phase::Solved | Phase::Missed => {
                self.pending.next |= keys.confirm || keys.click;
                return;
            }
            Phase::Won | Phase::Lost => return,
            Phase::Arriving | Phase::Reading => {}
        }

        if pointed {
            let under = self.under(keys.pointer).unwrap_or(Spot::Nowhere);
            self.choose(under, audio);
        }
        if let Some(next) = keys.way.and_then(|way| self.beyond(way)) {
            self.choose(next, audio);
        }
        let typed = |letter: u8| keys.fresh && keys.letter == Some(letter);
        if self.chart > 0 && (keys.backspace || typed(b'B')) {
            self.open(0, audio);
        } else if self.world.phase == Phase::Reading {
            if typed(b'C') {
                self.pending.more = true;
            } else if keys.confirm || keys.click {
                self.act(audio);
            }
        }
    }

    fn arrive(&mut self) {
        self.chart = 0;
        self.spot = self.first();
        // On a new page, with no footprints from the last.
        self.show = Show::new(play::stand(&self.world));
        self.show.clue = -0.75;
        self.show.unfolded = 0.0;
        self.steer();
    }

    fn step(&mut self, audio: &mut Audio) {
        let input = std::mem::take(&mut self.pending);
        let before = self.world.phase_time;
        let phase = self.world.phase;
        self.world.step(&input, STEP);
        self.show.step(STEP);

        let now = self.world.phase_time;
        if phase == Phase::Solved && before < THUMP && now >= THUMP {
            cue(audio, Cue::Thump);
            if self.show.earned.1 {
                cue(audio, Cue::New);
            }
            self.show.shake = 1.0;
        }
        for event in self.world.take_events() {
            self.react(event, audio);
        }
        if !self.is_map() {
            self.show.go(play::stand(&self.world));
        }
    }

    fn react(&mut self, event: Event, audio: &mut Audio) {
        match event {
            Event::LetterArrived => {
                cue(audio, Cue::Letter);
                self.arrive();
            }
            Event::ClueShown { .. } => {
                cue(audio, Cue::Clue(self.world.shown));
                self.show.clue = 0.0;
            }
            Event::Wrong { country } => {
                cue(audio, Cue::Wrong);
                cue(audio, Cue::Pad);
                self.show.wrong = 0.0;
                self.show.mistaken = Some(country);
                self.show.shake = 0.55;
                // Beside the pads, so as to cover no words.
                let at = play::pad(2) + vec2(62.0, -13.0);
                self.show.pops.clear();
                self.show.pop("-1".to_owned(), at, GOLD);
            }
            Event::Refused => {
                cue(audio, Cue::Refused);
                self.show.refused = 0.0;
            }
            Event::Solved { points, new } => {
                cue(audio, Cue::Solved);
                self.show.earned = (points, new);
                self.kept.add(self.world.secret);
            }
            Event::Missed => cue(audio, Cue::Missed),
            Event::Won | Event::Lost => {}
        }
    }

    /// The clicks that do what the rules are asked for.
    fn point(&self, input: &Input) -> Keys {
        let click = |at: Vec2| Keys {
            pointer: at,
            click: true,
            ..Keys::default()
        };
        let at = |spot: Spot| {
            let targets = self.targets();
            targets.into_iter().find(|it| it.0 == spot).map(|it| it.1)
        };
        let spot = match *input {
            Input {
                answer: Some(country),
                ..
            } => {
                if !self.is_map() {
                    let place = self.world.page.iter().position(|&it| it == country);
                    place.map(Spot::Choice)
                } else if self.chart == 0 {
                    Some(Spot::Chart(map::best_chart(country)))
                } else if map::pin(self.chart, country).is_some() {
                    Some(Spot::Pin(country))
                } else {
                    Some(Spot::Out)
                }
            }
            Input { more: true, .. } => Some(Spot::More),
            Input { next: true, .. } => {
                return click(super::book::middle(super::country::NEXT));
            }
            _ => None,
        };
        spot.and_then(at).map_or(
            Keys {
                pointer: self.pointer,
                ..Keys::default()
            },
            click,
        )
    }

    /// True for one step in so many seconds.
    fn beat(&self, seconds: f32) -> bool {
        let time = self.world.time;
        (time / seconds) as i64 != ((time - STEP) / seconds) as i64
    }
}

impl Act for StampMystery {
    const FOLDER: &'static str = "stamp-mystery";
    const START: &'static str = "OPEN THE POST";
    const EXTRA: Option<&'static str> = Some("ALBUM");
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "LOOK AROUND"),
        ("ENTER", "ANSWER"),
        ("C", "NEXT CLUE"),
        ("P", "PAUSE"),
        ("MOUSE", "POINT, CLICK"),
        ("B", "BACK, ON A MAP"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: hex(0x241058),
        paper: hex(0xfff0d0),
        shade: hex(0xe0c090),
        accent: hex(0xd8203c),
        lit: hex(0xffc030),
        bright: hex(0xfffaf0),
    };
    const NOBODY: &'static str = "NO POSTMASTER YET";
    const MOUSE: bool = true;
    const SHEET: Option<&'static str> = Some("stamps");

    type Props = Props;

    fn props(testing: bool) -> Props {
        Props::load(testing, Self::FOLDER)
    }

    fn new(level: u8, seed: u64, props: &Props) -> Self {
        Self::at_letter(level, seed, 1, props)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.read(keys, audio);
        for _ in 0..steps {
            self.step(audio);
        }
    }

    fn autopilot(&self) -> Keys {
        self.point(&self.player.decide(&self.world))
    }

    fn give_up(&self) -> Keys {
        let wrong =
            |country: &usize| *country != self.world.secret && !self.world.tried.contains(country);
        let input = match self.world.phase {
            Phase::Reading if self.is_map() => Input {
                answer: (0..facts::countries().len()).find(wrong),
                ..Input::default()
            },
            Phase::Reading => Input {
                answer: self.world.page.iter().copied().find(wrong),
                ..Input::default()
            },
            _ => Input {
                next: true,
                ..Input::default()
            },
        };
        if self.beat(0.7) {
            self.point(&input)
        } else {
            self.point(&Input::default())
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
        let time = self.world.time;
        vec2((time * 71.0).sin() * 5.0, (time * 83.0).cos() * 8.0) * self.show.shake.powi(2)
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, props, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        self.scene(ink, letters, props);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _: &Props) {
        self.front(ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, props, &self.world, age);
        } else {
            screens::lost(ink, letters, props, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, letters: &Lettering, props: &Props) {
        screens::icon(ink, letters, props);
    }

    fn update_extra(props: &mut Props, keys: &Keys, audio: &mut Audio) -> bool {
        let album = props.kept.album();
        props.browse.update(&album, keys, audio)
    }

    fn draw_extra(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        collection::draw(ink, letters, props, time);
    }

    fn draw_sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::sheet(ink, letters, props, time);
    }
}
