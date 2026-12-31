//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use std::collections::VecDeque;

use macroquad::math::{Vec2, vec2};

use super::cast::{Cast, SPLAT, WIG};
use super::effects::Effects;
use super::gauges::{Gauges, on_hint};
use super::palette::{CORAL, GOLD, MINT, NIGHT, PAPER, WHITE};
use super::pictures::{self, Cuts};
use super::sound::{self, WAKES};
use super::wall::{self, Look, Tiles, Wall, flight, frame, plaque, tile, tray};
use super::{room, screens};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use crate::tile_palace::autopilot::Player;
use crate::tile_palace::{Cell, Event, Input, NAMES, Phase, WALLS, Way, World};

/// More presses than this in one frame are a cat on the keyboard.
const QUEUE: usize = 8;

/// Seconds for which a stuck tile shivers.
const SHIVER: f32 = 0.35;

/// Seconds that curtains take to open or shut, and when they shut on a mended wall and on
/// the end of a game, so that they meet just as the rules move on.
const CURTAIN: f32 = 0.42;
const AFTER_MENDING: f32 = 3.4 - CURTAIN;
const AFTER_ENDING: f32 = 2.0 - CURTAIN;

/// They open faster on a new wall, to leave time to see the whole picture.
const UNVEILED: f32 = 0.3;

/// When the tiles leave a new wall, and how long they take.
const LEAVE: f32 = 0.95;
const FLIGHT: f32 = 0.6;

/// Everything that is drawn once and kept.
pub struct Props {
    pub cuts: Vec<Cuts>,
    /// Behind the walls in play, and behind the title and the endings.
    pub rooms: Vec<Print>,
    pub halls: Vec<Print>,
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Slide(Way),
    Click(Cell),
    Hint,
}

pub struct TilePalace {
    world: World,
    seed: u64,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Press>,
    tiles: Tiles,
    /// Where the tiles were when this shuffle began.
    from: Vec<Vec2>,
    /// Whether this shuffle began with a whole picture behind a curtain.
    fresh: bool,
    /// The tile that would not move, if there was one, and how long ago.
    stuck: Option<(Option<Cell>, f32)>,
    slides: u32,
    /// Points for the wall that was mended last.
    won_here: u32,
    cast: Cast,
    effects: Effects,
    time: f32,
}

fn place(cell: Cell) -> Vec2 {
    vec2(cell.0 as f32, cell.1 as f32)
}

impl TilePalace {
    /// A game that begins at a later wall, for tests and pictures.
    pub fn at_wall(level: u8, seed: u64, number: usize) -> Self {
        let world = World::at_wall(level, seed, number);
        let tiles = Tiles::mended(world.board.side());
        Self {
            from: tiles.at.clone(),
            tiles,
            world,
            seed,
            waiting: VecDeque::new(),
            fresh: true,
            stuck: None,
            slides: 0,
            won_here: 0,
            cast: Cast::default(),
            effects: Effects::default(),
            time: 0.0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn wall(&self) -> Wall {
        Wall::in_play(self.world.board.side())
    }

    fn press_for(&self, keys: &Keys) -> Option<Press> {
        if let Some(way) = keys.way {
            return Some(Press::Slide(way));
        }
        if keys.click {
            if on_hint(keys.pointer) {
                return Some(Press::Hint);
            }
            return self.wall().under(keys.pointer).map(Press::Click);
        }
        (keys.fresh && keys.letter == Some(b'H')).then_some(Press::Hint)
    }

    fn step(&mut self, press: Option<Press>, audio: &mut Audio) {
        let mut input = Input::default();
        match press {
            Some(Press::Slide(way)) => input.slide = Some(way),
            Some(Press::Click(cell)) => input.click = Some(cell),
            Some(Press::Hint) => input.hint = true,
            None => {}
        }
        let (before, phase) = (self.world.phase_time, self.world.phase);
        self.world.step(&input, STEP);
        self.time += STEP;
        self.stuck = self
            .stuck
            .map(|(cell, age)| (cell, age + STEP))
            .filter(|&(_, age)| age < SHIVER);

        let wall = self.wall();
        for event in self.world.take_events() {
            sound::react(&event, &self.world, self.slides, audio);
            match event {
                Event::WallStarted => {
                    self.fresh = phase != Phase::Spent;
                    self.from.clone_from(&self.tiles.at);
                }
                Event::Slid { way, gap, .. } => {
                    self.slides += 1;
                    let (x, y) = match way {
                        Way::Up => (0.0, -1.0),
                        Way::Down => (0.0, 1.0),
                        Way::Left => (-1.0, 0.0),
                        Way::Right => (1.0, 0.0),
                    };
                    let tile = place(gap) + vec2(x, y);
                    self.cast.slid = 0.0;
                    self.cast.watched = wall.middle(tile);
                    self.effects.slid(&wall, tile, way);
                    self.stuck = None;
                }
                Event::Stuck => {
                    self.cast.stuck = 0.0;
                    self.stuck = Some((input.click, 0.0));
                    self.effects.stuck();
                }
                Event::Hinted { at } => self.cast.watched = wall.middle(place(at)),
                Event::Mended { points } => {
                    self.cast.watched = wall.corner + wall.wide / 2.0;
                    self.effects.mended(&wall);
                    self.won_here = points;
                }
                Event::TrowelSpent => self.cast.watched = vec2(640.0, 120.0),
                Event::Won | Event::Lost => {}
            }
        }
        if self.world.phase == phase {
            sound::follow(&self.world, before, self.leave(), audio);
            let landed = before < SPLAT && self.world.phase_time >= SPLAT;
            if phase == Phase::Spent && landed {
                self.effects.splat(WIG);
            }
        }

        let board = &self.world.board;
        if self.world.phase == Phase::Arriving {
            let share = (self.world.phase_time - self.leave()) / FLIGHT;
            self.tiles.fly(&self.from, board, share);
        } else {
            self.tiles.slide(board, STEP);
        }
        self.cast.step(&self.world, STEP);
        self.effects.step(STEP);
    }

    /// When the tiles of this shuffle set off.
    fn leave(&self) -> f32 {
        if self.fresh { LEAVE } else { 0.1 }
    }

    /// The tiles or the living picture, in their frame.
    fn draw_wall(&self, ink: &mut Ink, letters: &Lettering, cuts: &Cuts) {
        let world = &self.world;
        let wall = self.wall();
        let last = self.tiles.at.len() - 1;
        let gone = match world.phase {
            Phase::Mended => world.phase_time - WAKES,
            Phase::Won => 3.4 - WAKES + world.phase_time,
            _ => -1.0,
        };
        if gone >= 0.0 {
            cuts.alive(ink, world.picture(), wall.corner, wall.wide, gone);
            frame(ink, wall.corner, wall.wide, wall::FRAME);
            return;
        }

        tray(ink, &wall, &self.tiles);
        let whole = match world.phase {
            Phase::Mended => (world.phase_time - 0.28) / 0.2,
            Phase::Arriving if self.fresh => 1.0 - (world.phase_time - LEAVE + 0.2) / 0.2,
            _ => 0.0,
        }
        .clamp(0.0, 1.0);
        let gap = world.board.gap();
        let shiver = |cell: Vec2| {
            let Some((which, age)) = self.stuck else {
                return 0.0;
            };
            let tried = which.filter(|&cell| world.board.at(cell) != 0);
            let shakes = match tried {
                Some(tried) => place(tried) == cell,
                None => (cell - place(gap)).length() < 1.1,
            };
            let fall = 1.0 - age / SHIVER;
            f32::from(u8::from(shakes)) * 0.045 * fall * (age * 62.0).sin()
        };
        let hinted = world
            .hint
            .filter(|_| world.phase == Phase::Sliding)
            .map(place);
        let arriving = world.phase == Phase::Arriving;
        let share = (world.phase_time - self.leave()) / FLIGHT;
        // Those that are lifted go over the rest, and over the frame.
        for airborne in [false, true] {
            if airborne {
                frame(ink, wall.corner, wall.wide, wall::FRAME);
            }
            for (home, &at) in self.tiles.at.iter().enumerate().take(last) {
                let t = flight(home, last + 1, share);
                let lift = if arriving {
                    (t * std::f32::consts::PI).sin()
                } else if hinted == Some(at) {
                    1.0
                } else {
                    0.0
                };
                if (lift > 0.01) != airborne {
                    continue;
                }
                let look = Look {
                    number: world.skill.numbers.then_some(home + 1),
                    lift,
                    whole,
                };
                let at = wall.at(at + vec2(shiver(at), 0.0));
                tile(ink, letters, cuts, &wall, home, at, &look);
            }
        }
        if let Some(at) = hinted {
            wall::hint(ink, &wall, at, place(gap), self.time);
        }
        let home = wall.at(wall::home(wall.side, last));
        let mut loose = |at: Vec2, lift: f32| {
            let look = Look {
                number: world.skill.numbers.then_some(last + 1),
                lift,
                whole,
            };
            tile(ink, letters, cuts, &wall, last, at, &look);
        };
        if world.phase == Phase::Mended {
            // The last tile drops into the gap.
            let up = (1.0 - world.phase_time / 0.24).max(0.0);
            loose(home - vec2(0.0, 150.0 * up * up), up * 1.6);
        } else if arriving && self.fresh {
            // The first to go does not come back until the wall is mended.
            let t = (world.phase_time - LEAVE).max(0.0);
            if t < 0.6 {
                loose(
                    home + vec2(500.0, 1_100.0 * t - 420.0) * t * 2.0,
                    (t * 5.0).min(1.0),
                );
            }
        }
    }
}

impl Act for TilePalace {
    const FOLDER: &'static str = "tile-palace";
    const START: &'static str = "MEND IT";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "SLIDE A TILE"),
        ("MOUSE", "CLICK A TILE"),
        ("H", "HINT"),
        ("P", "PAUSE"),
        ("W A S D", "SLIDE TOO"),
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

    type Props = Props;

    fn props(_testing: bool) -> Props {
        Props {
            cuts: Cuts::all(),
            rooms: room::all(true),
            halls: room::all(false),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_wall(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        if let Some(press) = self.press_for(keys)
            && self.waiting.len() < QUEUE
        {
            self.waiting.push_back(press);
        }
        for _ in 0..steps {
            let press = self.waiting.pop_front();
            self.step(press, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let player = Player::steady(self.world.skill.level, self.seed);
        Keys {
            way: player.decide(&self.world).slide,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Mends a wall or two first.
        if self.world.number < 3 {
            return self.autopilot();
        }
        Keys {
            way: Player::hopeless(self.seed).decide(&self.world).slide,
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
        let size = self.effects.shake * self.effects.shake * 9.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, props, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let picture = world.picture();
        let wall = self.wall();
        ink.print(&props.rooms[picture]);
        self.draw_wall(ink, letters, &props.cuts[picture]);
        let mended = matches!(world.phase, Phase::Mended | Phase::Won);
        let points = format!("MENDED! +{}", self.won_here);
        let (text, colour) = match world.phase {
            Phase::Mended | Phase::Won => (points.as_str(), GOLD),
            Phase::Spent | Phase::Lost if world.trowels == 0 => ("THAT WAS THE LAST TROWEL", CORAL),
            Phase::Spent => ("SPLAT! TRY A FRESH TROWEL", MINT),
            _ => (pictures::name(picture), PAPER),
        };
        let foot = wall.corner + vec2(wall.wide / 2.0, wall.wide + 14.0);
        let size = if mended { 26.0 } else { 16.0 };
        plaque(ink, letters, foot, text, colour, size);
        self.cast.draw(ink, world, &wall);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        Gauges {
            letters,
            world,
            time: self.time,
        }
        .draw(ink, &props.cuts[world.picture()]);
        self.effects.draw(ink);
        let shut = match world.phase {
            Phase::Arriving if self.fresh && world.number > 1 => 1.0 - world.phase_time / UNVEILED,
            Phase::Mended if world.number < WALLS => (world.phase_time - AFTER_MENDING) / CURTAIN,
            Phase::Won | Phase::Lost => (world.phase_time - AFTER_ENDING) / CURTAIN,
            _ => 0.0,
        };
        room::curtains(ink, shut.min(1.0), self.time);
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
}
