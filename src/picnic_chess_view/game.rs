//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

mod pictures;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use macroquad::math::{Rect, Vec2, vec2};

use super::captions;
use super::cloth::{self, foot, middle, square_at};
use super::effects::Effects;
use super::lessons;
use super::palette::{CRIMSON, GOLD, PAPER, PLUM, WHITE};
use super::panel::{self, BACK, CARDS, Caption, LEAVE, Speaker, Teaching};
use super::pieces::Cuts;
use super::screens;
use super::sound;
use super::table::{LONG, SHORT, Table};
use crate::picnic_chess::autopilot::Player;
use crate::picnic_chess::{
    Board, Ending, Event, Input, Kind, LESSONS, MOVING, Mode, NAMES, Phase, Piece, Side, Square,
    Way, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// More presses than this in one frame are a cat on the keyboard.
const QUEUE: usize = 8;
/// Seconds that a caption stays.
const SAID: f32 = 3.4;
/// Seconds that somebody who is taken waits for the other to arrive, and is in the air.
const WAITS: f32 = 0.26;
const FLIES: f32 = 0.75;
/// Seconds that the table stays lively after somebody sits down.
const LIVELY: f32 = 2.4;
/// Seconds that a move that was not allowed takes to come back.
const RETURNS: f32 = 0.34;

/// Sets the pilot off on games that it wins. At the top skill it plays no better than the
/// chief, so with the seed that captures use it must be lucky as well.
const PILOT: u64 = 11 << 8;

/// How a game begins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Start {
    Play,
    Two,
    Lesson(Kind),
    /// A position, and the squares that are clicked on before it is shown.
    Position {
        fen: &'static str,
        clicks: &'static [Square],
        two: bool,
    },
    /// A game that has been going on for a long time.
    Late,
}

/// Positions with a name, for captures.
const SCENES: [(&str, Start); 9] = [
    (
        "check",
        Start::Position {
            fen: "rnb1kbnr/pppp1ppp/8/4p3/4P2q/5P2/PPPP2PP/RNBQKBNR w KQkq - 1 3",
            clicks: &[],
            two: false,
        },
    ),
    (
        "warning",
        Start::Position {
            fen: "rnbqkb1r/ppp2ppp/3p1n2/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 4",
            clicks: &[21, 39],
            two: false,
        },
    ),
    (
        "promotion",
        Start::Position {
            fen: "3r2k1/2P2ppp/8/8/8/5N2/5PPP/6K1 w - - 0 30",
            clicks: &[50, 58],
            two: false,
        },
    ),
    (
        "hand",
        Start::Position {
            fen: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 4",
            clicks: &[26],
            two: false,
        },
    ),
    (
        "refused",
        Start::Position {
            fen: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 4",
            clicks: &[7, 23],
            two: false,
        },
    ),
    (
        "castling",
        Start::Position {
            fen: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 4",
            clicks: &[4, 6],
            two: false,
        },
    ),
    (
        "stalemate",
        Start::Position {
            fen: "7k/8/6K1/8/8/8/5Q2/8 w - - 0 1",
            clicks: &[13, 53],
            two: false,
        },
    ),
    (
        "two-won",
        Start::Position {
            fen: "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1",
            clicks: &[0, 56],
            two: true,
        },
    ),
    ("late", Start::Late),
];

/// Everything that is drawn once and kept, and what is remembered between games.
pub struct Props {
    pub cuts: Cuts,
    /// The evening, the board and the table, for a game and for a lesson.
    grounds: [Print; 2],
    pub start: Start,
    /// The lesson pointed at on the page.
    lesson: usize,
    /// Whether the page was left by its button.
    left: bool,
    pointer: Vec2,
    /// Lessons finished since the program opened.
    done: Rc<Cell<[bool; 6]>>,
}

impl Props {
    /// The lessons that have been finished.
    pub fn done(&self) -> [bool; 6] {
        self.done.get()
    }
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Go(Way),
    Confirm,
    Back,
    Digit(u8),
    Down(Vec2),
    Up(Vec2),
}

/// A piece on its way to a square where the rules already have it.
#[derive(Debug, Clone, Copy)]
struct Slide {
    to: Square,
    from: Vec2,
    age: f32,
    long: f32,
    /// Whether it goes in its own way, or is only put back.
    struts: bool,
}

/// Somebody at the picnic, or on the way there.
#[derive(Debug, Clone, Copy)]
struct Guest {
    piece: Piece,
    from: Vec2,
    age: f32,
}

/// A piece that the mouse has hold of.
#[derive(Debug, Clone, Copy)]
struct Hold {
    from: Square,
    /// Whether it was in the hand already, so that letting go here puts it back.
    again: bool,
}

pub struct PicnicChess {
    world: World,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Press>,
    pointer: Vec2,
    /// Whether the keys were used last, and not the mouse.
    keyed: bool,
    button: bool,
    hold: Option<Hold>,
    /// Whether the mouse has just let go of a piece over another square.
    dropped: bool,
    /// Seconds that a lesson's first page has been open, until it is put away.
    intro: Option<f32>,
    stages: usize,
    /// Whether the last stage that ended was done, and need not be tried again.
    passed: bool,
    /// Which card is chosen when a pawn is to become something.
    card: usize,
    slides: Vec<Slide>,
    guests: Vec<Guest>,
    caption: Option<Caption>,
    /// A square that somebody could not go to, and how long ago.
    refused: Option<(Square, f32)>,
    /// Seconds since the last press on nothing, and since taking back was refused.
    nobody: f32,
    no_more: f32,
    /// Seconds since a side last took something.
    gloats: [f32; 2],
    effects: Effects,
    count: u32,
    time: f32,
    done: Rc<Cell<[bool; 6]>>,
    pilot: RefCell<Player>,
    hopeless: RefCell<Player>,
}

impl PicnicChess {
    fn from_start(level: u8, seed: u64, start: Start, done: Rc<Cell<[bool; 6]>>) -> Self {
        let world = match start {
            Start::Play | Start::Late => World::new(level, seed),
            Start::Two => World::two(),
            Start::Lesson(kind) => World::lesson(kind, seed),
            Start::Position { fen, two, .. } => {
                let board = Board::from_fen(fen).expect("the scenes are written properly");
                if two {
                    World::two_from_board(board)
                } else {
                    World::from_board(level, seed, board)
                }
            }
        };
        let mut game = Self {
            stages: stages(&world),
            passed: false,
            world,
            waiting: VecDeque::new(),
            pointer: Vec2::ZERO,
            keyed: true,
            button: false,
            hold: None,
            dropped: false,
            intro: matches!(start, Start::Lesson(_)).then_some(0.0),
            card: 0,
            slides: Vec::new(),
            guests: Vec::new(),
            caption: None,
            refused: None,
            nobody: 9.0,
            no_more: 9.0,
            gloats: [9.0; 2],
            effects: Effects::new(),
            count: seed as u32 % 7,
            time: 0.0,
            done,
            pilot: RefCell::new(Player::steady(level, seed ^ PILOT)),
            hopeless: RefCell::new(Player::hopeless(seed)),
        };
        let mut silence = Audio::silent();
        match start {
            Start::Position { clicks, .. } => {
                while game.world.phase == Phase::Ready {
                    game.play(&Keys::default(), 1, &mut silence);
                }
                for &at in clicks {
                    // The press, and then letting go.
                    game.play(&click(middle(at)), 2, &mut silence);
                }
            }
            Start::Late => {
                while game.guests.len() < 15 && game.world.phase != Phase::Over {
                    let keys = game.autopilot();
                    game.play(&keys, 1, &mut silence);
                }
                while !matches!(game.world.phase, Phase::Turn | Phase::Over) {
                    game.play(&Keys::default(), 1, &mut silence);
                }
            }
            _ => {}
        }
        game
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Whether a lesson's first page is still open.
    pub fn is_introduced(&self) -> bool {
        self.intro.is_none()
    }

    fn lesson(&self) -> Option<Kind> {
        match self.world.mode {
            Mode::Lesson(kind) => Some(kind),
            _ => None,
        }
    }

    fn table(&self) -> Table {
        if self.lesson().is_some() { SHORT } else { LONG }
    }

    // --- at the keyboard -----------------------------------------------------------------

    fn listen(&mut self, keys: &Keys) {
        if keys.pointer != self.pointer || keys.click {
            self.keyed = false;
            self.card = card_at(keys.pointer).unwrap_or(self.card);
        }
        self.pointer = keys.pointer;
        let mut press = |press: Press| {
            if self.waiting.len() < QUEUE {
                self.waiting.push_back(press);
                true
            } else {
                false
            }
        };
        if let Some(way) = keys.way {
            self.keyed |= press(Press::Go(way));
        }
        if keys.confirm {
            self.keyed |= press(Press::Confirm);
        }
        if keys.backspace {
            press(Press::Back);
        }
        if let Some(digit) = keys.digit.filter(|_| keys.fresh) {
            press(Press::Digit(digit));
        }
        if keys.click {
            self.button |= press(Press::Down(keys.pointer));
        }
        // Letting go is never forgotten, or a piece would stick to the mouse.
        if self.button && !keys.button {
            self.waiting.push_back(Press::Up(keys.pointer));
            self.button = false;
        }
    }

    fn input(&mut self) -> Input {
        let none = Input::default();
        // Whoever is quicker than the pieces is answered as soon as they have arrived.
        if matches!(self.world.phase, Phase::Ready | Phase::Moving) {
            return none;
        }
        let Some(press) = self.waiting.pop_front() else {
            return none;
        };
        if self.world.phase == Phase::Promoting {
            return self.promote(press);
        }
        match press {
            Press::Go(way) => Input {
                way: Some(way),
                ..none
            },
            Press::Confirm => Input {
                confirm: true,
                ..none
            },
            // Puts down what is in the hand first.
            Press::Back => Input {
                cancel: self.world.picked.is_some(),
                back: self.world.picked.is_none(),
                ..none
            },
            Press::Digit(_) => none,
            Press::Down(at) if BACK.contains(at) => Input { back: true, ..none },
            Press::Down(at) => {
                let Some(square) = square_at(at) else {
                    return none;
                };
                let again = self.world.picked == Some(square);
                let board = &self.world.board;
                let own = board.at(square).is_some_and(|p| p.side == board.turn);
                if own && self.world.phase == Phase::Turn {
                    self.hold = Some(Hold {
                        from: square,
                        again,
                    });
                }
                Input {
                    click: (!again).then_some(square),
                    ..none
                }
            }
            Press::Up(at) => {
                let Some(hold) = self.hold.take() else {
                    return none;
                };
                match square_at(at) {
                    // A click and not a drag. The first picks it up, and the next puts it back.
                    Some(square) if square == hold.from => Input {
                        click: hold.again.then_some(square),
                        ..none
                    },
                    Some(square) => {
                        self.dropped = true;
                        Input {
                            click: Some(square),
                            ..none
                        }
                    }
                    None => Input {
                        cancel: true,
                        ..none
                    },
                }
            }
        }
    }

    fn promote(&mut self, press: Press) -> Input {
        let mut input = Input::default();
        let count = CARDS.len();
        match press {
            Press::Go(Way::Left | Way::Up) => self.card = (self.card + count - 1) % count,
            Press::Go(Way::Right | Way::Down) => self.card = (self.card + 1) % count,
            Press::Confirm => input.promote = Some(CARDS[self.card].0),
            Press::Back => input.cancel = true,
            Press::Digit(digit) => {
                let chosen = usize::from(digit).wrapping_sub(1);
                input.promote = CARDS.get(chosen).map(|card| card.0);
            }
            Press::Down(at) if LEAVE.contains(at) => input.cancel = true,
            Press::Down(at) => {
                input.promote = card_at(at).map(|k| CARDS[k].0);
            }
            Press::Up(_) => self.hold = None,
        }
        input
    }

    // --- each step -----------------------------------------------------------------------

    fn step(&mut self, audio: &mut Audio) {
        self.time += STEP;
        if let Some(age) = &mut self.intro {
            *age += STEP;
            let begun = self
                .waiting
                .drain(..)
                .any(|press| matches!(press, Press::Confirm | Press::Down(_)));
            if begun {
                self.intro = None;
                audio.play("ui_select", 0.6, 0.0, 1.0);
            }
            return;
        }

        self.dropped = false;
        let input = self.input();
        let before = self.world.board.clone();
        self.world.step(&input, STEP);
        self.grow_older(audio);
        for event in self.world.take_events() {
            self.count += 1;
            sound::react(&event, &self.world, self.count, audio);
            self.show(&event, &before);
        }
        self.effects.step(STEP);
    }

    fn grow_older(&mut self, audio: &mut Audio) {
        for slide in &mut self.slides {
            slide.age += STEP;
            let lands = slide.age >= slide.long && slide.age - STEP < slide.long;
            let kind = self.world.board.at(slide.to).map(|piece| piece.kind);
            if lands && slide.struts && matches!(kind, Some(Kind::Rook | Kind::Knight)) {
                self.effects.dust(foot(slide.to) - vec2(0.0, 8.0));
            }
        }
        self.slides.retain(|slide| slide.age < slide.long);
        for guest in &mut self.guests {
            let (before, sits) = (guest.age, WAITS + FLIES);
            guest.age += STEP;
            if before < WAITS && guest.age >= WAITS {
                self.effects.crumbs(guest.from - vec2(0.0, 34.0));
            }
            if before < sits && guest.age >= sits {
                sound::sit(guest.piece.kind, self.count, audio);
            }
        }
        if let Some(said) = &mut self.caption {
            said.age += STEP;
        }
        // A warning stays for as long as it holds.
        if self.world.warning.is_none() {
            self.caption.take_if(|said| said.age > SAID);
        }
        let stuck = self.world.phase == Phase::Turn && self.world.board.is_in_check(Side::Romans);
        if stuck && self.caption.is_none() && self.world.mode == Mode::Play {
            self.say(Speaker::Chief, captions::check(Side::Romans, self.count));
        }
        if let Some((_, age)) = &mut self.refused {
            *age += STEP;
        }
        self.refused.take_if(|(_, age)| *age > 0.9);
        self.nobody += STEP;
        self.no_more += STEP;
        for gloat in &mut self.gloats {
            *gloat += STEP;
        }
    }

    fn say(&mut self, speaker: Speaker, text: impl Into<String>) {
        self.caption = Some(Caption {
            text: text.into(),
            speaker,
            age: 0.0,
        });
    }

    fn slide(&mut self, to: Square, from: Vec2, long: f32, struts: bool) {
        self.slides.retain(|slide| slide.to != to);
        self.slides.push(Slide {
            to,
            from,
            age: 0.0,
            long,
            struts,
        });
    }

    /// Starts the pictures of something that has just happened. `before` is the board as it was.
    fn show(&mut self, event: &Event, before: &Board) {
        let chatty = self.world.mode == Mode::Play;
        match *event {
            Event::Started => {
                self.guests.clear();
                self.slides.clear();
                if chatty && self.world.board == Board::start() {
                    self.say(Speaker::Chief, captions::opener(self.count));
                }
            }
            Event::NotYours { .. } => self.nobody = 0.0,
            Event::NotAllowed { next, why } => {
                self.refused = Some((next.to, 0.0));
                self.slide(next.from, self.origin(next.to), RETURNS, false);
                if let Some(piece) = self.world.board.at(next.from) {
                    self.say(Speaker::One(piece), captions::why(why, piece.kind));
                }
            }
            Event::Warned { next, .. } => {
                self.slide(next.from, self.origin(next.to), RETURNS, false);
                let lost = self.at_risk().and_then(|at| self.world.board.at(at));
                if let Some(piece) = lost {
                    self.say(Speaker::One(piece), captions::warning(piece.kind));
                }
            }
            Event::Moved { next, .. } => {
                // One that was dragged is almost there.
                let long = if self.dropped { 0.1 } else { MOVING };
                self.slide(next.to, self.origin(next.from), long, !self.dropped);
                self.caption = None;
            }
            Event::Taken { at, piece } => {
                self.guests.push(Guest {
                    piece,
                    from: foot(at),
                    age: 0.0,
                });
                self.gloats[piece.side.other() as usize] = 0.0;
                if chatty {
                    self.say(Speaker::Chief, captions::taken(piece.side, self.count));
                }
            }
            Event::Castled { from, to } => {
                self.slide(to, foot(from), MOVING, true);
                if chatty {
                    self.say(Speaker::Chief, "MOVING HOUSE? AT DINNER TIME?");
                }
            }
            Event::Choosing => self.card = 0,
            Event::Promoted { at, .. } => {
                self.effects.stars(middle(at));
                if chatty {
                    self.say(Speaker::Chief, "WHERE DID THAT HAT COME FROM?");
                }
            }
            Event::Check { side } => {
                if chatty {
                    self.say(Speaker::Chief, captions::check(side, self.count));
                } else if self.world.mode == Mode::Two {
                    let king = Piece {
                        side,
                        kind: Kind::King,
                    };
                    self.say(Speaker::One(king), "CHECK! I AM IN DANGER.");
                }
            }
            Event::TookBack => self.rewind(before),
            Event::CannotTakeBack => self.no_more = 0.0,
            Event::StageAgain => self.passed = false,
            Event::StageDone => {
                self.passed = true;
                if let Some(last) = self.world.last {
                    self.effects.stars(middle(last.to));
                }
            }
            Event::Over { ending } => {
                if ending == Ending::LessonDone
                    && let Some(kind) = self.lesson()
                {
                    let mut done = self.done.get();
                    for (k, _) in LESSONS.iter().enumerate().filter(|(_, one)| **one == kind) {
                        done[k] = true;
                    }
                    self.done.set(done);
                }
                self.caption = None;
            }
            Event::Pointed { .. } | Event::PickedUp { .. } | Event::PutBack { .. } => {}
        }
    }

    /// Where the piece is now that a move would lose, if that was warned of.
    fn at_risk(&self) -> Option<Square> {
        let (next, lost) = self.world.warning?;
        // It may be the one that moves.
        Some(if lost == next.to { next.from } else { lost })
    }

    /// Where a piece begins its way to or from a square: the mouse, if that let go of it.
    fn origin(&self, at: Square) -> Vec2 {
        if self.dropped {
            self.pointer + vec2(0.0, 30.0)
        } else {
            foot(at)
        }
    }

    /// Everybody goes back to where they were, and from the table too.
    fn rewind(&mut self, before: &Board) {
        let now = self.world.board.clone();
        let table = self.table();
        let count = self.world.taken(Side::Romans).len() + self.world.taken(Side::Barbarians).len();
        let seats = self.seats();
        let mut left: Vec<(Piece, Vec2)> = self.guests[count..]
            .iter()
            .zip(&seats[count..])
            .map(|(guest, &seat)| (guest.piece, table.place(guest.piece.side, seat)))
            .collect();
        self.guests.truncate(count);
        left.extend(
            before
                .pieces()
                .filter(|&(at, piece)| now.at(at) != Some(piece))
                .map(|(at, piece)| (piece, foot(at))),
        );
        self.slides.clear();
        for (at, piece) in now.pieces() {
            if before.at(at) == Some(piece) {
                continue;
            }
            // A pawn that had become something else comes back as a pawn.
            let found = left
                .iter()
                .position(|&(other, _)| other == piece)
                .or_else(|| left.iter().position(|(other, _)| other.side == piece.side));
            if let Some(k) = found {
                let (_, from) = left.swap_remove(k);
                self.slide(at, from, MOVING, false);
            }
        }
        self.caption = None;
    }
}

fn stages(world: &World) -> usize {
    let mut probe = world.clone();
    let has = |probe: &mut World, k: usize| {
        probe.stage = k;
        probe.lesson_stage().is_some()
    };
    (0..9).take_while(|&k| has(&mut probe, k)).count()
}

fn card_at(at: Vec2) -> Option<usize> {
    CARDS.iter().position(|(_, card)| card.contains(at))
}

fn click(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        click: true,
        ..Keys::default()
    }
}

impl Act for PicnicChess {
    const FOLDER: &'static str = "picnic-chess";
    const MODES: &'static [&'static str] = &["LEARN", "TWO PLAYERS"];
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "POINT"),
        ("SPACE", "PICK UP, PUT DOWN"),
        ("MOUSE", "CLICK OR DRAG"),
        ("BACKSPACE", "TAKE BACK"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PLUM,
        paper: PAPER,
        shade: GOLD,
        accent: CRIMSON,
        lit: GOLD,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NO WINNERS YET. PLENTY OF PIE.";
    const MOUSE: bool = true;
    type Props = Props;

    fn choose_mode(props: &mut Props, mode: Option<usize>) {
        props.start = match mode {
            Some(0) => Start::Lesson(LESSONS[props.lesson]),
            Some(_) => Start::Two,
            None => Start::Play,
        };
    }

    fn set_up(props: &mut Props, name: &str) -> bool {
        let lesson = LESSONS
            .iter()
            .find(|&&kind| captions::name(kind).eq_ignore_ascii_case(name));
        let scene = SCENES.iter().find(|scene| scene.0 == name);
        props.start = match (lesson, scene) {
            (Some(&kind), _) => Start::Lesson(kind),
            (_, Some(scene)) => scene.1,
            _ if name == "two" => Start::Two,
            _ => return false,
        };
        true
    }

    fn props(_testing: bool) -> Props {
        let letters = Lettering::new();
        let grounds = [LONG, SHORT].map(|table| {
            Print::new(1.5, |ink| {
                cloth::evening(ink, vec2(1_172.0, 120.0));
                cloth::board(ink, &letters);
                table.draw(ink);
            })
        });
        Props {
            cuts: Cuts::new(),
            grounds,
            start: Start::Play,
            lesson: 0,
            left: false,
            pointer: Vec2::ZERO,
            done: Rc::default(),
        }
    }

    fn new(level: u8, seed: u64, props: &Props) -> Self {
        Self::from_start(level, seed, props.start, Rc::clone(&props.done))
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            self.step(audio);
        }
    }

    fn paused(&mut self) {
        self.waiting.clear();
        self.hold = None;
        self.button = false;
    }

    fn autopilot(&self) -> Keys {
        self.press(&self.pilot)
    }

    fn give_up(&self) -> Keys {
        self.press(&self.hopeless)
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.is_won()
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    /// A draw has its own tune, which is neither glad nor sorry.
    fn jingle(&self) -> Option<&'static str> {
        match self.world.ending {
            Some(Ending::Checkmate(_) | Ending::LessonDone) | None => Some(if self.is_won() {
                "jingle_win"
            } else {
                "jingle_lose"
            }),
            Some(_) => None,
        }
    }

    fn is_scored(&self) -> bool {
        self.world.mode == Mode::Play
    }

    fn asks_first(props: &Props) -> bool {
        matches!(props.start, Start::Lesson(_))
    }

    fn left_extra(props: &Props) -> bool {
        props.left
    }

    fn update_extra(props: &mut Props, keys: &Keys, audio: &mut Audio) -> bool {
        let count = LESSONS.len();
        let before = props.lesson;
        let moved = keys.pointer != props.pointer || keys.click;
        props.pointer = keys.pointer;
        let under = lessons::card_at(keys.pointer).filter(|_| moved);
        props.lesson = match keys.way {
            Some(Way::Left) => (before + count - 1) % count,
            Some(Way::Right) => (before + 1) % count,
            Some(Way::Up | Way::Down) => (before + 3) % count,
            None => under.unwrap_or(before),
        };
        if props.lesson != before {
            audio.play("ui_move", 0.7, 0.0, 1.0);
        }
        let digit = keys.digit.filter(|_| keys.fresh);
        let typed = digit.and_then(|digit| usize::from(digit).checked_sub(1));
        let typed = typed.filter(|&k| k < count);
        if let Some(k) = typed {
            props.lesson = k;
        }
        props.start = Start::Lesson(LESSONS[props.lesson]);
        props.left = keys.click && lessons::BACK.contains(keys.pointer);
        let begins = keys.confirm || typed.is_some() || keys.click && under.is_some();
        if begins || props.left {
            audio.play("ui_select", 0.7, 0.0, 1.0);
        }
        !begins && !props.left && !keys.escape
    }

    fn draw_extra(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        lessons::page(
            ink,
            letters,
            &props.cuts,
            props.lesson,
            props.done(),
            props.pointer,
            time,
        );
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, &props.cuts, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        ink.print(&props.grounds[usize::from(self.lesson().is_some())]);
        cloth::turn(ink, self.world.board.turn == Side::Romans);
        if let Some(kind) = self.lesson() {
            let text = match self.world.lesson_stage() {
                Some(stage) => captions::goal(stage.goal).to_owned(),
                None => String::new(),
            };
            // A reason for putting something back is more use than what the lesson is.
            let said = self.caption.as_ref().map(|said| said.text.clone());
            let done = self.world.phase == Phase::Between;
            let lesson = Teaching {
                kind,
                stage: self.world.stage,
                stages: self.stages,
                text: said.unwrap_or(text),
                verdict: done.then_some(self.passed),
            };
            panel::teach(ink, letters, &props.cuts, &lesson, self.time);
        }
        self.draw_hosts(ink);
        self.draw_table(ink, props);
        self.draw_marks(ink);
        self.draw_pieces(ink, props);
        self.draw_signs(ink);
        self.draw_flights(ink, props);
        self.effects.draw(ink);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        if let Some(age) = self.intro {
            if let Some(kind) = self.lesson() {
                panel::introduce(ink, letters, &props.cuts, kind, age);
            }
            return;
        }
        let two = world.mode == Mode::Two;
        let space = if two {
            Rect::new(856.0, 20.0, 256.0, 92.0)
        } else {
            Rect::new(716.0, 18.0, 344.0, 92.0)
        };
        if let Some(ending) = world.ending {
            let (heading, _) = self.ending_words(ending);
            let said = Caption {
                text: heading,
                speaker: Speaker::Chief,
                age: world.phase_time,
            };
            if self.lesson().is_none() {
                panel::bubble(ink, letters, &props.cuts, space, &said, self.time);
            }
        } else if let Some(said) = self.caption.as_ref().filter(|_| self.lesson().is_none()) {
            panel::bubble(ink, letters, &props.cuts, space, said, self.time);
        } else if world.phase == Phase::Thinking && world.mode == Mode::Play {
            panel::thought(ink, &props.cuts, space, world.phase_time);
        }
        panel::turn(ink, letters, self.turn_text(), world.board.turn);
        let shakes = if self.no_more < 0.4 {
            6.0 * (self.no_more * 38.0).sin() * (1.0 - self.no_more / 0.4)
        } else {
            0.0
        };
        let hot = !self.keyed && BACK.contains(self.pointer);
        panel::back(ink, letters, world.take_backs, hot, shakes);
        if world.phase == Phase::Promoting {
            panel::chooser(
                ink,
                letters,
                &props.cuts,
                self.card,
                world.board.turn,
                self.time,
            );
        }
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        let Some(ending) = self.world.ending else {
            return;
        };
        let (heading, meaning) = self.ending_words(ending);
        let last = screens::Last {
            ending,
            two: self.world.mode == Mode::Two,
            heading,
            meaning,
            score: self.is_scored().then_some(self.world.score),
            lesson: self.lesson(),
            guests: self.guests.iter().map(|guest| guest.piece).collect(),
        };
        screens::end(ink, letters, &props.cuts, &last, age);
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, props: &Props) {
        screens::icon(ink, &props.cuts);
    }

    const SHEET: Option<&'static str> = Some("cast");

    fn draw_sheet(ink: &mut Ink, _letters: &Lettering, props: &Props, time: f32) {
        screens::cast(ink, &props.cuts, time);
    }
}

impl PicnicChess {
    fn ending_words(&self, ending: Ending) -> (String, String) {
        let two = self.world.mode == Mode::Two;
        let kind = self.lesson().unwrap_or(Kind::Pawn);
        captions::ending(ending, self.world.board.turn, two, kind)
    }

    /// What a player made of code would press now, with the mouse.
    fn press(&self, player: &RefCell<Player>) -> Keys {
        let idle = Keys {
            pointer: self.pointer,
            ..Keys::default()
        };
        if self.intro.is_some_and(|age| age > 1.0) {
            return Keys {
                confirm: true,
                ..idle
            };
        }
        let input = player.borrow_mut().decide(&self.world);
        if let Some(at) = input.click {
            return click(middle(at));
        }
        let card = CARDS.iter().find(|(kind, _)| input.promote == Some(*kind));
        card.map_or(idle, |(_, card)| click(card.center()))
    }
}
