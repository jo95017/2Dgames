//! The programme, in large letters on the artist's own sketch pad.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    CREAM, EMERALD, GOLD, KERB, PAPER, PINE, PINK, PLUM, RUBY, SAPPHIRE, SILVER, SLATE, SOOT, TEAL,
    VIOLET, WHITE,
};
use super::tokens::{colour, plate};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::snail_trail::{Fault, Order, Phase, Why, Word, World, write};

pub const PAD: Rect = Rect::new(806.0, 74.0, 466.0, 308.0);
/// Where the programme is written.
const TEXT: Rect = Rect::new(828.0, 132.0, 428.0, 244.0);

/// How tall the letters may be. The tallest that leaves room for the picture is used, so that
/// they keep their size while somebody types.
const SIZES: [f32; 12] = [
    62.0, 54.0, 48.0, 43.0, 39.0, 36.0, 33.0, 30.0, 27.0, 24.0, 21.0, 18.0,
];
/// From the top of one line to the next, and the room between two words, as shares of that.
const PITCH: f32 = 1.46;
const APART: f32 = 0.3;
/// The room that a note makes for itself under a line.
const NOTE: f32 = 29.0;

/// How wide a character is, as a share of its height. They do not depend on their neighbours,
/// so that nothing shifts while a word is typed.
fn wide(key: char) -> f32 {
    if matches!(key, '(' | ')') { 0.44 } else { 0.74 }
}

/// Puts words in lines, never breaking one. Gives the line and the left edge of each, and the
/// number of lines.
fn set(words: &[f32], size: f32) -> (Vec<(usize, f32)>, usize) {
    let (mut line, mut x) = (0, 0.0);
    let places = words
        .iter()
        .map(|word| {
            if x > 0.0 && x + word * size > TEXT.w {
                line += 1;
                x = 0.0;
            }
            let left = x;
            x += (word + APART) * size;
            (line, left)
        })
        .collect();
    (places, line + 1)
}

fn length(word: &str) -> f32 {
    word.chars().map(wide).sum()
}

/// One character of the programme, where it stands.
#[derive(Debug, Clone, Copy)]
struct Key {
    line: usize,
    left: f32,
    right: f32,
}

/// Where everything in the programme stands just now.
pub struct Page {
    size: f32,
    words: Vec<Word>,
    keys: Vec<Key>,
    /// The word that has a note under it.
    noted: Option<usize>,
    /// The line with the note.
    parted: Option<usize>,
}

/// Which word a cursor is in, or just after.
pub fn beside(words: &[Word], cursor: usize) -> Option<usize> {
    words
        .iter()
        .position(|word| word.at.start < cursor && cursor <= word.at.end)
}

/// The word with something to be said about it: one that makes no sense, the one that went
/// astray, or the last if the picture is not finished.
fn noted(world: &World, words: &[Word]) -> Option<usize> {
    if let Some(fault) = &world.fault {
        return words.iter().position(|word| word.at == fault.at);
    }
    let last = || (world.phase == Phase::Wrong).then(|| words.len().saturating_sub(1));
    world.marked.or_else(last)
}

impl Page {
    pub fn new(world: &World) -> Self {
        let words = world.words();
        let now: Vec<f32> = words
            .iter()
            .map(|word| length(&world.code[word.at.clone()]))
            .collect();
        // What the picture needs, and some numbers for the spaces to spare.
        let mut needed: Vec<f32> = world
            .answer()
            .iter()
            .map(|&order| length(&write(&[order])))
            .collect();
        needed.resize(world.spaces(), length("F5"));
        let noted = noted(world, &words);
        let room = |size: f32, note: f32| ((TEXT.h - note) / (PITCH * size)) as usize;
        let note = if noted.is_some() { NOTE } else { 0.0 };
        let fits = |size: &f32| {
            set(&needed, *size).1 <= room(*size, NOTE) && set(&now, *size).1 <= room(*size, note)
        };
        let size = SIZES.into_iter().find(fits).unwrap_or(SIZES[11]);

        let (places, _) = set(&now, size);
        let mut keys = Vec::new();
        for (word, &(line, mut left)) in words.iter().zip(&places) {
            for key in world.code[word.at.clone()].chars() {
                let right = left + wide(key) * size;
                keys.push(Key { line, left, right });
                left = right;
            }
        }
        Self {
            size,
            keys,
            noted,
            parted: noted.and_then(|word| places.get(word)).map(|place| place.0),
            words,
        }
    }

    /// The top of a line's letters.
    fn top(&self, line: usize) -> f32 {
        let note = self.parted.is_some_and(|parted| line > parted);
        TEXT.y + PITCH * self.size * line as f32 + if note { NOTE } else { 0.0 }
    }

    /// The letters of a word.
    fn word(&self, index: usize) -> Option<Rect> {
        let at = &self.words.get(index)?.at;
        let (first, last) = (self.keys[at.start], self.keys[at.end - 1]);
        Some(Rect::new(
            TEXT.x + first.left,
            self.top(first.line),
            last.right - first.left,
            self.size,
        ))
    }

    /// The word that somebody should look at.
    pub fn called(&self) -> Option<Rect> {
        self.word(self.noted?)
    }

    /// Where a click puts the cursor, and whether it stays with what is before it. That
    /// matters between the end of one line and the beginning of the next.
    pub fn under(&self, at: Vec2) -> Option<(usize, bool)> {
        if !PAD.contains(at) || at.y < TEXT.y - 8.0 {
            return None;
        }
        let Some(last) = self.keys.last() else {
            return Some((0, true));
        };
        let edge = |line: usize| self.top(line) - (PITCH - 1.0) * self.size / 2.0;
        let line = (1..=last.line).rev().find(|&line| at.y >= edge(line));
        let line = line.unwrap_or(0);
        let first = self.keys.iter().position(|key| key.line == line)?;
        let passed = self.keys[first..]
            .iter()
            .take_while(|key| key.line == line && TEXT.x + (key.left + key.right) / 2.0 < at.x)
            .count();
        Some((first + passed, passed > 0))
    }

    /// Where to click to put the cursor after so many characters.
    pub fn spot(&self, cursor: usize) -> Vec2 {
        self.caret(cursor, false) + vec2(0.0, self.size / 2.0)
    }

    /// The top of the cursor. `stays` is whether it is at the end of a line, and not at the
    /// beginning of the next.
    fn caret(&self, cursor: usize, stays: bool) -> Vec2 {
        let before = cursor.checked_sub(1).and_then(|at| self.keys.get(at));
        let after = self.keys.get(cursor);
        let (x, line) = match (before, after) {
            (None, None) => (0.0, 0),
            (None, Some(next)) => (next.left - 0.06 * self.size, next.line),
            (Some(last), Some(next)) if next.line > last.line && !stays => {
                (next.left - 0.06 * self.size, next.line)
            }
            (Some(last), _) => (last.right, last.line),
        };
        vec2(TEXT.x + x, self.top(line))
    }

    /// Each bracket with its partner, and how many others they are inside.
    fn pairs(&self) -> Vec<(usize, usize, usize)> {
        let (mut open, mut pairs) = (Vec::new(), Vec::new());
        for (index, word) in self.words.iter().enumerate() {
            match word.order {
                // One with a wrong number still has a partner.
                Ok(Order::Repeat(_)) | Err(Why::Times | Why::NoTimes) => open.push(index),
                Ok(Order::End) => {
                    if let Some(from) = open.pop() {
                        pairs.push((from, index, open.len()));
                    }
                }
                _ => {}
            }
        }
        pairs
    }
}

/// What is special about the programme just now.
pub struct Look {
    /// How long ago something was written, and refused.
    pub written: f32,
    pub refused: f32,
    /// The word that the snail is doing.
    pub lit: Option<usize>,
    /// Whether the cursor stays with what is before it.
    pub stays: bool,
    pub time: f32,
}

pub fn pad(ink: &mut Ink, letters: &Lettering, world: &World, page: &Page, look: &Look) {
    // It shakes its head.
    let no = if look.refused < 0.35 {
        5.0 * (1.0 - look.refused / 0.35) * (look.refused * 18.0).sin()
    } else {
        0.0
    };
    let corner = vec2(PAD.x + no, PAD.y);
    let under = corner + vec2(7.0, 8.0);
    ink.rect(under.x, under.y, PAD.w, PAD.h, fade(SOOT, 0.5));
    let edge = mix(PAPER, KERB, 0.4);
    ink.rect(corner.x + 3.0, corner.y + 3.0, PAD.w, PAD.h, edge);
    ink.rect(corner.x, corner.y, PAD.w, PAD.h, CREAM);
    ink.rect(corner.x, corner.y, PAD.w, 11.0, RUBY);
    for k in 0..12 {
        let x = corner.x + 24.0 + 37.6 * k as f32;
        ink.rect(x, corner.y - 5.0, 6.0, 14.0, mix(SLATE, WHITE, 0.55));
    }
    tallies(ink, letters, world);

    let pairs = page.pairs();
    bands(ink, page, &pairs);
    for (index, word) in page.words.iter().enumerate() {
        let paint = match word.order {
            Ok(Order::Repeat(_) | Order::End) => pairs
                .iter()
                .find(|pair| pair.0 == index || pair.1 == index)
                .map_or(KERB, |pair| deep(pair.2)),
            Ok(order) => mix(colour(order), SOOT, 0.16),
            Err(_) => KERB,
        };
        write_word(ink, letters, world, page, index, paint, look);
    }
    note(ink, letters, world, page);

    // Less than twice a second, and steady while somebody types.
    let shows = look.written < 0.5 || (look.time * 1.1).fract() < 0.62;
    if world.phase == Phase::Writing && shows {
        let at = page.caret(world.cursor, look.stays);
        let (tall, wide) = (page.size * 1.26, (page.size * 0.1).max(3.0));
        let corner = at - vec2(wide / 2.0, page.size * 0.13);
        ink.rect(corner.x, corner.y, wide, tall, SOOT);
    }
}

/// The spaces left, and a drop of silver for each try.
fn tallies(ink: &mut Ink, letters: &Lettering, world: &World) {
    let y = PAD.y + 29.0;
    let left = world.spaces().saturating_sub(world.used());
    let label = Style::new(13.0, KERB).weight(0.2).spread(0.03).light();
    let paint = if left == 0 { RUBY } else { PINE };
    let number = Style::new(20.0, paint).weight(0.2).light();
    let wide = letters.write(ink, &left.to_string(), vec2(TEXT.x, y - 10.0), &number);
    let text = if left == 1 {
        "SPACE LEFT"
    } else {
        "SPACES LEFT"
    };
    letters.write(ink, text, vec2(TEXT.x + wide + 9.0, y - 6.5), &label);

    let Some(tries) = world.tries_left() else {
        return;
    };
    let all = world.skill.tries.unwrap_or(0);
    let first = TEXT.x + TEXT.w - 8.0 - 21.0 * all.saturating_sub(1) as f32;
    letters.write(ink, "TRIES", vec2(first - 20.0, y - 6.5), &label.right());
    for k in 0..all {
        let at = vec2(first + 21.0 * k as f32, y + 2.0);
        let drop = |grow: f32| {
            [
                (0.0, -13.0),
                (6.0, -2.0),
                (6.0, 4.0),
                (0.0, 8.0),
                (-6.0, 4.0),
                (-6.0, -2.0),
            ]
            .map(|(x, y)| at + vec2(x, y) * grow)
        };
        if k < tries {
            ink.convex(&drop(1.3), SLATE);
            ink.convex(&drop(0.95), SILVER);
        } else {
            ink.convex(&drop(0.9), mix(CREAM, KERB, 0.3));
        }
    }
}

/// The colour of brackets inside so many others.
fn deep(depth: usize) -> Color {
    [VIOLET, SAPPHIRE, EMERALD][depth.min(2)]
}

fn pale(depth: usize) -> Color {
    [hex(0xe6ccf6), hex(0xb6dcf8), hex(0xc2ecc4)][depth.min(2)]
}

/// A band of colour from each bracket to its partner, over as many lines as it takes.
fn bands(ink: &mut Ink, page: &Page, pairs: &[(usize, usize, usize)]) {
    let mut outer_first = pairs.to_vec();
    outer_first.sort_by_key(|pair| pair.2);
    for (from, to, depth) in outer_first {
        let keys = &page.keys[page.words[from].at.start..page.words[to].at.end];
        let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
            continue;
        };
        let out = (0.17 - 0.07 * depth as f32).max(0.02) * page.size;
        let paint = pale(depth);
        for line in first.line..=last.line {
            let on = || keys.iter().filter(move |key| key.line == line);
            let left = on().map(|key| key.left).fold(f32::MAX, f32::min);
            let right = on().map(|key| key.right).fold(f32::MIN, f32::max);
            let corner = vec2(TEXT.x + left, page.top(line)) - Vec2::splat(out);
            let size = vec2(right - left, page.size) + Vec2::splat(out * 2.0);
            ink.convex(&plate(corner, size, 5.0), paint);
        }
    }
}

fn write_word(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    page: &Page,
    index: usize,
    paint: Color,
    look: &Look,
) {
    let Some(place) = page.word(index) else {
        return;
    };
    let word = &page.words[index];
    let lit = look.lit == Some(index);
    if lit {
        for (out, paint) in [(0.17, SOOT), (0.11, GOLD)] {
            let out = out * page.size;
            let corner = place.point() - Vec2::splat(out);
            let size = place.size() + Vec2::splat(out * 2.0);
            ink.convex(&plate(corner, size, 7.0), paint);
        }
    }
    let style = Style::new(page.size, if lit { SOOT } else { paint })
        .weight(0.2)
        .centred()
        .light();
    let text = world.code[word.at.clone()].chars();
    for (key, letter) in page.keys[word.at.clone()].iter().zip(text) {
        let middle = TEXT.x + (key.left + key.right) / 2.0;
        letters.write(ink, &letter.to_string(), vec2(middle, place.y), &style);
    }
}

/// What is wrong with a programme, to somebody who is learning.
fn help(fault: &Fault, code: &str) -> String {
    let digits: String = code[fault.at.clone()]
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    match fault.why {
        Why::Length => "FORWARD IS FROM 1 TO 9".to_owned(),
        Why::Turn => format!("NO {digits} TURNS AT THIS SKILL"),
        Why::Times => "BRACKETS GO 2 TO 36 TIMES".to_owned(),
        Why::NoTimes => "HOW MANY TIMES?".to_owned(),
        Why::Alone => "THIS NEEDS F, L OR R FIRST".to_owned(),
        Why::Open => "CLOSE THE BRACKET".to_owned(),
        Why::Close => "THIS CLOSES NOTHING".to_owned(),
        Why::Deep => "ONE BRACKET TOO DEEP".to_owned(),
    }
}

/// A line under a word, and a few words on a label. What makes no sense is underlined, and
/// what went astray is scribbled under, as the trail is.
fn note(ink: &mut Ink, letters: &Lettering, world: &World, page: &Page) {
    let Some(place) = page.called() else {
        return;
    };
    let (text, paper, paint) = match &world.fault {
        Some(fault) => (help(fault, &world.code), TEAL, WHITE),
        None if world.marked.is_some() => ("IT WENT ASTRAY HERE".to_owned(), PLUM, PINK),
        None => ("AND THEN?".to_owned(), TEAL, WHITE),
    };
    let y = place.y + place.h + 0.17 * page.size + 3.0;
    let (left, right) = (place.x, place.x + place.w);
    if world.marked.is_some() {
        let count = ((place.w / 9.0) as usize).max(4);
        let points: Vec<Vec2> = (0..=count)
            .map(|k| {
                let x = left + place.w * k as f32 / count as f32;
                vec2(x, y + if k % 2 == 0 { 2.5 } else { -2.5 })
            })
            .collect();
        ink.stroke(&points, 8.0, PLUM, false);
        ink.stroke(&points, 3.6, PINK, false);
    } else {
        ink.rect(left, y - 2.5, place.w, 5.0, paper);
    }

    let style = Style::new(14.0, paint).weight(0.2).centred().light();
    let size = vec2(letters.width(&text, &style) + 22.0, 24.0);
    let middle = (left + right) / 2.0;
    let most = PAD.x + PAD.w - 8.0 - size.x;
    let corner = vec2((middle - size.x / 2.0).clamp(PAD.x + 8.0, most), y + 7.0);
    let tip = vec2(middle, y - 1.0);
    ink.convex(&[tip, tip + vec2(9.0, 10.0), tip + vec2(-9.0, 10.0)], paper);
    ink.convex(&plate(corner, size, 5.0), paper);
    letters.write(ink, &text, corner + vec2(size.x / 2.0, 5.0), &style);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snail_trail::{Edit, Input, PICTURES, Phase};

    /// A game with a programme in it.
    fn written(level: u8, number: usize, code: &str) -> World {
        let mut world = World::at_picture(level, 1, number);
        while world.phase != Phase::Writing {
            world.step(&Input::default(), 0.1);
        }
        for key in code.chars() {
            let edit = Some(Edit::Type(key));
            world.step(&Input { edit }, 0.01);
        }
        world
    }

    /// The bottom of the last line, with its brackets.
    fn foot(page: &Page) -> f32 {
        let last = page.keys.last().map_or(0, |key| key.line);
        page.top(last) + page.size * 1.1
    }

    #[test]
    fn every_answer_is_in_view_and_large_and_keeps_its_size_while_it_is_typed() {
        for level in 1..=5 {
            for number in 1..=PICTURES {
                let code = write(written(level, number, "").answer());
                let empty = Page::new(&written(level, number, "")).size;
                for end in 0..=code.len() {
                    let page = Page::new(&written(level, number, &code[..end]));
                    assert!(page.size == empty && page.size >= 33.0, "{code}: {empty}");
                    assert!(foot(&page) <= PAD.y + PAD.h, "{code}");
                }
            }
        }
    }

    /// Five digits after every letter, which is as much as can be typed.
    #[test]
    fn the_longest_programme_there_can_be_is_in_view() {
        for level in 1..=5 {
            for number in 1..=PICTURES {
                let world = written(level, number, &"R12345".repeat(40));
                assert_eq!(world.used(), world.spaces());
                let page = Page::new(&world);
                assert!(foot(&page) <= PAD.y + PAD.h, "{level}: {}", world.code);
                assert!(page.keys.iter().all(|key| key.right <= TEXT.w + 0.1));
            }
        }
    }

    #[test]
    fn the_cursor_goes_where_it_is_put() {
        for code in ["", "F5RF2RF3", "R452(F5R60)F4F5R2(F1)"] {
            let world = written(5, 9, code);
            let page = Page::new(&world);
            for cursor in 0..=world.code.len() {
                let (found, _) = page.under(page.spot(cursor)).unwrap();
                assert_eq!(found, cursor, "{}", world.code);
            }
        }
    }

    #[test]
    fn no_word_is_broken_between_lines() {
        let world = written(3, 10, "F4R60F4R60F4R60F4R60F4R60F4R120F4L60F4RRF4L60F4");
        let page = Page::new(&world);
        assert!(page.keys.last().unwrap().line > 1);
        for word in &page.words {
            let keys = &page.keys[word.at.clone()];
            assert!(keys.iter().all(|key| key.line == keys[0].line));
        }
    }

    #[test]
    fn brackets_are_matched_from_the_inside_out() {
        let page = Page::new(&written(5, 9, "2(F2(R)"));
        assert_eq!(page.pairs(), [(2, 4, 1)]);
        let page = Page::new(&written(5, 9, "2(F2(R))"));
        assert_eq!(page.pairs(), [(2, 4, 1), (0, 5, 0)]);
    }
}
