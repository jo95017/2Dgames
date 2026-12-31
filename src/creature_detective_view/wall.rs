//! The portraits on their board: where each hangs, and how one swings on its pin and flips
//! face down.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::office::{GOLD, NIGHT, RUBY};
use super::pictures::kit::{CREAM, DARK, Gaze, Temper};
use super::pictures::{Album, Portrait};
use crate::creature_detective::Skill;
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::keys::Way;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

const GLOW: Color = hex(0xffd890);

/// Seconds for one portrait to turn over, and from one to the next.
pub const FLIP: f32 = 0.42;
pub const RIPPLE: f32 = 0.055;

/// In a swapped case: how much of the picture each skill's portraits take up: across, down, and the side of
/// the picture itself.
const GRIDS: [(usize, usize, f32); 5] = [
    (6, 2, 165.0),
    (8, 2, 121.0),
    (8, 3, 98.0),
    (8, 4, 86.0),
    (10, 4, 84.0),
];

/// The same where the questions stand beside the wall.
const TALL: [(usize, usize, f32); 5] = [
    (4, 3, 165.0),
    (4, 4, 121.0),
    (6, 4, 100.0),
    (7, 5, 98.0),
    (7, 6, 90.0),
];

/// The heights of the row of a question and of its letters.
const ROWS: [(f32, f32); 5] = [
    (45.0, 22.0),
    (40.0, 20.0),
    (34.0, 19.0),
    (29.0, 17.5),
    (26.0, 17.0),
];

pub const LEFT: f32 = 6.0;
pub const TOP: f32 = 48.0;
/// How wide the board is. Where there are few portraits, their size is limited by its width,
/// and the detective moves over.
const WIDE: [f32; 5] = [1_048.0, 1_048.0, 1_006.0, 1_006.0, 1_006.0];
/// The same where the questions stand beside it, and where they begin.
const NARROW: f32 = 784.0;
const LIST: f32 = 804.0;
/// And how high it is above that desk.
const HIGH: [f32; 5] = [450.0, 437.0, 424.0, 398.0, 383.5];
/// The room at the two sides of its rows.
const SIDES: [f32; 5] = [10.0, 10.0, 26.0, 26.0, 26.0];

pub struct Wall {
    /// Whether the questions stand in one column beside it. In a swapped case the desk goes
    /// right across below it, with the detective's question and the answers.
    pub beside: bool,
    pub corner: Vec2,
    pub size: Vec2,
    across: usize,
    count: usize,
    side: f32,
    cell: Vec2,
    /// The side of a picture.
    pub art: f32,
    /// The height of the strip with the name, or nothing.
    label: f32,
    /// How many questions stand one above the other, how far apart, and how high.
    pub rows: usize,
    pub pitch: f32,
    pub letters: f32,
}

impl Wall {
    pub fn new(skill: &Skill, swapped: bool) -> Self {
        let level = usize::from(skill.level - 1);
        let (across, down, art) = if swapped { GRIDS[level] } else { TALL[level] };
        let (pitch, letters) = ROWS[level];
        let rows = skill.offered;
        let corner = vec2(LEFT, TOP);
        let size = if swapped {
            vec2(WIDE[level], HIGH[level])
        } else {
            vec2(NARROW, 712.0 - TOP)
        };
        Self {
            beside: !swapped,
            corner,
            size,
            across,
            count: skill.animals,
            side: SIDES[level] / 2.0,
            cell: (size - vec2(SIDES[level], 30.0)) / vec2(across as f32, down as f32),
            art,
            label: [27.0, 22.0, 26.0, 0.0, 0.0][level],
            rows,
            pitch,
            letters,
        }
    }

    pub fn sizes() -> Vec<f32> {
        let mut sizes: Vec<f32> = GRIDS.iter().chain(&TALL).map(|(.., art)| *art).collect();
        sizes.sort_by(f32::total_cmp);
        sizes.dedup();
        sizes
    }

    /// The middle of the board, where whatever is large is shown.
    pub fn centre(&self) -> f32 {
        if self.beside {
            self.corner.x + self.size.x / 2.0
        } else {
            510.0
        }
    }

    /// The board's right edge, and the middle of what is left beside it, for the detective.
    pub fn edge(&self) -> f32 {
        self.corner.x + self.size.x
    }

    pub fn aside(&self) -> f32 {
        if self.beside {
            916.0
        } else {
            (self.edge() + 4.0 + 1_280.0) / 2.0
        }
    }

    /// A question's strip of paper.
    pub fn strip(&self, place: usize) -> (Vec2, Vec2) {
        (
            vec2(LIST, self.desk() + 24.0 + self.pitch * place as f32),
            vec2(1_270.0 - LIST, self.pitch - 4.0),
        )
    }

    /// Where the desk begins.
    pub fn desk(&self) -> f32 {
        if self.beside {
            720.0 - 30.0 - self.rows as f32 * self.pitch
        } else {
            self.corner.y + self.size.y + 14.0
        }
    }

    /// The middle of a portrait's picture.
    pub fn middle(&self, card: usize) -> Vec2 {
        let place = vec2((card % self.across) as f32, (card / self.across) as f32);
        let slack = self.cell.y - self.art - self.label - 8.0;
        let stagger = if self.cell.y > 180.0 && card % 2 == 1 {
            slack * 0.42
        } else {
            0.0
        };
        self.corner
            + vec2(self.side, 20.0)
            + place * self.cell
            + vec2(
                self.cell.x / 2.0,
                slack * 0.3 + self.art / 2.0 + 4.0 + stagger,
            )
    }

    pub fn under(&self, at: Vec2) -> Option<usize> {
        let off = (at - self.corner - vec2(self.side, 20.0)) / self.cell;
        let inside = off.x >= 0.0 && off.y >= 0.0 && off.x < self.across as f32;
        let card = off.y as usize * self.across + off.x.max(0.0) as usize;
        (inside && card < self.count).then_some(card)
    }

    /// The portrait next to this one. None past the edge of the board.
    pub fn next(&self, card: usize, way: Way) -> Option<usize> {
        let column = card % self.across;
        match way {
            Way::Left => (column > 0).then(|| card - 1),
            Way::Right => (column + 1 < self.across).then_some(card + 1),
            Way::Up => card.checked_sub(self.across),
            Way::Down => Some(card + self.across),
        }
        .filter(|&card| card < self.count)
    }

    /// The portrait in the bottom row, or in the top one, that is nearest to a place across.
    pub fn nearest(&self, x: f32, bottom: bool) -> usize {
        let column = ((x - self.corner.x - self.side) / self.cell.x).max(0.0) as usize;
        let row = if bottom {
            self.count / self.across - 1
        } else {
            0
        };
        row * self.across + column.min(self.across - 1)
    }

    /// The last portrait of the row that is nearest to a height.
    pub fn last_beside(&self, y: f32) -> usize {
        let row = ((y - self.corner.y - 20.0) / self.cell.y).max(0.0) as usize;
        ((row + 1) * self.across).min(self.count) - 1
    }

    /// Red thread from pin to pin, along each row, between those who are still suspected.
    pub fn thread(&self, ink: &mut Ink, up: impl Fn(usize) -> bool) {
        let paint = hex(0xf03058);
        let mut before: Option<usize> = None;
        for card in (0..self.count).filter(|&card| up(card)) {
            if let Some(last) = before.filter(|last| last / self.across == card / self.across) {
                let (a, b) = (self.pin(last), self.pin(card));
                let middle = (a + b) / 2.0 + vec2(0.0, 5.0);
                if self.across < 10 {
                    ink.stroke(&[a, middle, b], 1.7, paint, false);
                } else {
                    ink.line(a, b, 1.7, paint);
                }
            }
            before = Some(card);
        }
    }

    fn pin(&self, card: usize) -> Vec2 {
        self.middle(card) - vec2(0.0, self.art / 2.0 + 1.0)
    }
}

/// How far a portrait has turned over. `since` starts below nothing for one that waits its turn.
#[derive(Debug, Clone, Copy)]
pub struct Flip {
    pub down: bool,
    pub since: f32,
}

impl Flip {
    /// Whether its back shows, and how much of its width.
    pub fn shows(&self) -> (bool, f32) {
        let t = (self.since / FLIP).clamp(0.0, 1.0);
        let down = if t < 0.5 { !self.down } else { self.down };
        (down, (t * PI).cos().abs())
    }

    fn swing(&self, card: usize) -> f32 {
        let rest = (hash(40, card as i64) - 0.5) * 0.05;
        let t = self.since.max(0.0);
        rest + 0.3 * (t * 11.0).sin() * (-t * 4.4).exp()
    }
}

/// A portrait as it hangs just now.
pub struct Hung<'a> {
    pub portrait: &'a Portrait,
    pub name: Option<&'a str>,
    pub flip: Flip,
    pub gaze: Gaze,
    /// From 0 to 1, how much it stands out as the one that is chosen now.
    pub chosen: f32,
}

pub fn hang(ink: &mut Ink, letters: &Lettering, wall: &Wall, card: usize, hung: &Hung) {
    let (down, open) = hung.flip.shows();
    let grown = (1.0 + 0.1 * hung.chosen) * wall.art / hung.portrait.wide;
    let swing = hung.flip.swing(card) * (1.0 - hung.chosen);
    let pin = wall.pin(card);
    let hang = Vec2::from_angle(-swing).rotate(vec2(0.0, wall.art / 2.0 + 1.0)) * vec2(1.0, 1.0);
    let place = Place {
        at: pin + hang,
        angle: swing,
        scale: vec2(grown * open.max(0.03), grown),
    };
    let half = hung.portrait.wide / 2.0;
    let label = wall.label * hung.portrait.wide / wall.art;
    let square = |edge: f32, foot: f32| {
        [
            vec2(-half - edge, half + edge),
            vec2(half + edge, half + edge),
            vec2(half + edge, -half - foot),
            vec2(-half - edge, -half - foot),
        ]
        .map(|at| place.apply(at))
    };
    let edge = 4.0;
    let shadow = square(edge, edge + label).map(|at| at + vec2(4.0, 6.0) * (1.0 + hung.chosen));
    ink.hard = true;
    ink.convex(&shadow, fade(DARK, 0.45));
    ink.hard = false;
    if !down {
        // Lamplight comes back off a face, and not off a back.
        ink.hard = true;
        ink.convex(&square(edge + 7.0, edge + label + 7.0), fade(GLOW, 0.2));
        ink.hard = false;
    }
    if hung.chosen > 0.01 {
        ink.convex(
            &square(edge + 5.0, edge + label + 5.0),
            fade(GOLD, hung.chosen),
        );
    }
    if down {
        back(ink, &place, &square(edge, edge + label), half);
    } else {
        ink.convex(&square(edge, edge + label), CREAM);
        hung.portrait.show(
            ink,
            &place,
            (open > 0.3).then_some(&hung.gaze),
            hash(41, card as i64),
        );
        if let Some(name) = hung.name.filter(|_| open > 0.5 && swing.abs() < 0.05) {
            caption(
                ink,
                letters,
                wall,
                name,
                place.apply(vec2(0.0, -half - 3.0)),
            );
        }
    }
    let head = [RUBY, GOLD, hex(0x28a8e0), hex(0x20b070)][card % 4];
    let head = if down { mix(head, DARK, 0.4) } else { head };
    let round = |r: f32| -> [Vec2; 7] {
        std::array::from_fn(|k| pin + Vec2::from_angle(k as f32 / 7.0 * std::f32::consts::TAU) * r)
    };
    ink.hard = wall.across > 6;
    ink.convex(&round(5.0), head);
    ink.hard = true;
    ink.convex(
        &round(2.0).map(|at| at - vec2(1.4, 1.6)),
        mix(head, CREAM, 0.8),
    );
    ink.hard = false;
}

/// Its back: brown card, a strip of tape each way, and nobody's business.
fn back(ink: &mut Ink, place: &Place, paper: &[Vec2; 4], half: f32) {
    let card: Color = hex(0x54304c);
    ink.convex(paper, card);
    let part = |points: [(f32, f32); 4]| points.map(|(x, y)| place.apply(vec2(x, y) * half));
    ink.convex(
        &part([(-0.9, 0.9), (0.9, 0.9), (0.9, -0.9), (-0.9, -0.9)]),
        mix(card, NIGHT, 0.4),
    );
    let mark = mix(card, CREAM, 0.17);
    ink.convex(
        &part([(-0.5, 0.36), (-0.36, 0.5), (0.5, -0.36), (0.36, -0.5)]),
        mark,
    );
    ink.convex(
        &part([(-0.5, -0.36), (-0.36, -0.5), (0.5, 0.36), (0.36, 0.5)]),
        mark,
    );
}

fn caption(ink: &mut Ink, letters: &Lettering, wall: &Wall, name: &str, at: Vec2) {
    let most = wall.art + 4.0;
    let style = |size: f32| {
        Style::new(size, NIGHT)
            .weight(0.19)
            .narrow(0.84)
            .lightest()
            .centred()
    };
    let tall = wall.label;
    let one = style(tall * if wall.cell.y < 180.0 { 0.54 } else { 0.7 });
    let wide = letters.width(name, &one);
    if wide <= most * 1.18 {
        let one = one.narrow((0.84 * most / wide).min(0.84));
        letters.write(
            ink,
            name,
            at + vec2(0.0, (tall + 4.0 - one.size) / 2.0),
            &one,
        );
        return;
    }
    let two = style(tall * 0.38);
    let lines = letters.lines(name, &two.narrow(0.78), most);
    let top = if lines.len() == 1 { tall * 0.28 } else { 0.5 };
    for (k, line) in lines.iter().take(2).enumerate() {
        let wide = letters.width(line, &two);
        let two = two.narrow((0.84 * most / wide).min(0.84));
        letters.write(
            ink,
            line,
            at + vec2(0.0, top + k as f32 * (two.size + 3.4)),
            &two,
        );
    }
}

/// The large picture in a frame, with a lamp on it, for a suspect or a culprit.
pub fn framed(
    ink: &mut Ink,
    album: &Album,
    animal: usize,
    at: Vec2,
    wide: f32,
    tilt: f32,
    gaze: &Gaze,
) {
    let portrait = album.at(animal, wide);
    let size = wide / portrait.wide;
    let place = Place::new(at).turned(tilt).scaled(size, size);
    let half = portrait.wide / 2.0;
    let square = |edge: f32| {
        let far = half + edge / size;
        [
            vec2(-far, far),
            vec2(far, far),
            vec2(far, -far),
            vec2(-far, -far),
        ]
        .map(|at| place.apply(at))
    };
    let edge = 6.0 + wide * 0.018;
    ink.convex(
        &square(edge + 2.0).map(|at| at + vec2(7.0, 10.0)),
        fade(DARK, 0.5),
    );
    ink.convex(&square(edge + 2.0), DARK);
    ink.convex(&square(edge), GOLD);
    ink.crescent(&square(edge), vec2(-0.6, -0.8), 1.0, 3.0, CREAM);
    ink.convex(&square(edge * 0.45), mix(GOLD, DARK, 0.5));
    portrait.show(ink, &place, Some(gaze), hash(42, animal as i64));
}

pub fn gaze(temper: Temper, towards: Vec2, time: f32) -> Gaze {
    Gaze {
        temper,
        towards,
        time,
    }
}
