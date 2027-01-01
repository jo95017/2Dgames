//! The menu, high scores, pause sheet and signing strip that every game shows, in the
//! game's own colours.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{Ink, fade, mix};
use super::lettering::{Lettering, Style};
use super::scores::Table;
use super::stage::{HEIGHT, WIDTH};

/// Height of the strip along the bottom of the picture.
pub const PANEL: f32 = 104.0;

/// Bottom of the scene, where the strip starts.
pub const SCENE: f32 = HEIGHT - PANEL;

pub const PAUSE: [&str; 3] = ["CARRY ON", "START AGAIN", "LEAVE"];

const MENU_TOP: f32 = 384.0;

/// How far apart the title menu's rows are, and how tall. A fifth row fits only if they are
/// all a little shorter.
fn menu_rows(items: usize) -> (f32, f32) {
    if items > 5 {
        (38.0, 33.0)
    } else if items > 4 {
        (46.0, 39.0)
    } else {
        (53.0, 43.0)
    }
}

/// The colours of a game's words and sheets.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub ink: Color,
    pub paper: Color,
    /// Lines ruled on the paper.
    pub shade: Color,
    /// Whatever is chosen.
    pub accent: Color,
    pub lit: Color,
    /// Words on the accent colour.
    pub bright: Color,
}

/// A name being entered into the high scores.
#[derive(Debug, Clone, Copy)]
pub struct Signature {
    pub letters: [u8; 3],
    pub cursor: usize,
}

impl Default for Signature {
    fn default() -> Self {
        Self {
            letters: *b"AAA",
            cursor: 0,
        }
    }
}

impl Signature {
    pub fn name(&self) -> String {
        self.letters.iter().map(|&l| char::from(l)).collect()
    }

    /// Answers the keys. Returns whether a letter changed.
    pub fn edit(
        &mut self,
        typed: Option<u8>,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
    ) -> bool {
        let last = self.letters.len() - 1;
        if let Some(letter) = typed {
            self.letters[self.cursor] = letter;
            self.cursor = (self.cursor + 1).min(last);
            return true;
        }

        let turned = i32::from(down) - i32::from(up);
        if turned != 0 {
            let letter = &mut self.letters[self.cursor];
            *letter = b'A' + (i32::from(*letter - b'A') + turned).rem_euclid(26) as u8;
        }
        if left {
            self.cursor = self.cursor.saturating_sub(1);
        }
        if right {
            self.cursor = (self.cursor + 1).min(last);
        }
        turned != 0
    }
}

/// Where a click finishes signing: round the words that say what Enter does.
pub const DONE: Rect = Rect::new(850.0, SCENE, WIDTH - 850.0, PANEL);

/// The title menu's item under a place in the picture.
pub fn menu_at(at: Vec2, items: usize) -> Option<usize> {
    let (pitch, tall) = menu_rows(items);
    row_at(at, vec2(54.0, MENU_TOP), vec2(356.0, tall), pitch, items)
}

/// The pause sheet's item under a place in the picture.
pub fn pause_at(at: Vec2) -> Option<usize> {
    let corner = vec2(WIDTH / 2.0 - 200.0, 228.0);
    row_at(at, corner, vec2(400.0, 42.0), 52.0, PAUSE.len())
}

fn row_at(at: Vec2, corner: Vec2, size: Vec2, pitch: f32, rows: usize) -> Option<usize> {
    let off = at - corner;
    let row = (off.y / pitch).floor();
    let inside = (0.0..size.x).contains(&off.x)
        && (0.0..rows as f32).contains(&row)
        && off.y - row * pitch < size.y;
    inside.then_some(row as usize)
}

/// Draws the shared screens.
pub struct Sheets<'a> {
    pub letters: &'a Lettering,
    pub theme: Theme,
}

impl Sheets<'_> {
    /// The title's menu. `SKILL` shows its level beside it.
    pub fn menu(
        &self,
        ink: &mut Ink,
        names: &[&str],
        skills: &[&str; 5],
        time: f32,
        item: usize,
        level: u8,
    ) {
        let (pitch, tall) = menu_rows(names.len());
        for (i, &name) in names.iter().enumerate() {
            let y = MENU_TOP + pitch * i as f32;
            let middle = y + tall / 2.0;
            let chosen = i == item;
            let nudge = if chosen {
                5.0 + 3.0 * (time * 5.0).sin()
            } else {
                0.0
            };
            let strip = [
                vec2(54.0, y),
                vec2(410.0 + nudge, y),
                vec2(396.0 + nudge, y + tall),
                vec2(54.0, y + tall),
            ];
            ink.convex(
                &strip,
                if chosen {
                    self.theme.accent
                } else {
                    self.theme.ink
                },
            );

            let style = Style::new(
                22.0,
                if chosen {
                    self.theme.bright
                } else {
                    self.theme.paper
                },
            )
            .weight(0.19)
            .spread(0.05);
            self.letters
                .write(ink, name, vec2(74.0, middle - 11.0), &style);

            if name == "SKILL" {
                let small = Style::new(14.0, style.colour).weight(0.2).right();
                let text = skills[usize::from(level.clamp(1, 5) - 1)];
                self.letters
                    .write(ink, text, vec2(382.0, middle - 7.0), &small);
                for k in 0..5 {
                    let lit = k < level;
                    let x = 180.0 + 15.0 * f32::from(k);
                    let colour = if lit {
                        self.theme.lit
                    } else {
                        fade(self.theme.paper, 0.25)
                    };
                    ink.rect(x, middle - 10.5, 10.0, 21.0, colour);
                }
            }
        }
    }

    /// The controls, along the bottom like a poster's small print.
    pub fn keys(&self, ink: &mut Ink, keys: &[(&str, &str)]) {
        ink.rect(-4.0, SCENE, WIDTH + 8.0, PANEL + 4.0, self.theme.paper);
        ink.rect(-4.0, SCENE, WIDTH + 8.0, 5.0, self.theme.ink);

        let key = Style::new(12.0, self.theme.paper).weight(0.2).spread(0.04);
        let job = Style::new(14.0, self.theme.ink).weight(0.19).spread(0.05);
        for (i, (cap, what)) in keys.iter().enumerate() {
            let at = vec2(
                30.0 + 311.0 * (i % 4) as f32,
                SCENE + 20.0 + 40.0 * (i / 4) as f32,
            );
            let wide = self.letters.width(cap, &key) + 20.0;
            ink.rect(at.x, at.y, wide, 28.0, self.theme.ink);
            self.letters.write(ink, cap, at + vec2(10.0, 8.0), &key);
            self.letters
                .write(ink, what, at + vec2(wide + 11.0, 7.0), &job);
        }
    }

    /// The button that turns the sound off and on: a speaker, crossed out when it is off.
    pub fn speaker(&self, ink: &mut Ink, place: Rect, muted: bool, over: bool) {
        let Theme { ink: line, .. } = self.theme;
        let (corner, size) = (place.point(), place.size());
        ink.rect(corner.x, corner.y, size.x, size.y, line);
        let inside = size - Vec2::splat(4.0);
        let paper = mix(self.theme.paper, line, if over { 0.25 } else { 0.0 });
        ink.rect(corner.x + 2.0, corner.y + 2.0, inside.x, inside.y, paper);

        let unit = size.min_element() / 20.0;
        let at = |x: f32, y: f32| corner + size / 2.0 + vec2(x, y) * unit;
        ink.convex(
            &[at(-6.5, -2.0), at(-3.5, -2.0), at(-3.5, 2.0), at(-6.5, 2.0)],
            line,
        );
        ink.convex(
            &[at(-4.0, -2.0), at(0.0, -5.5), at(0.0, 5.5), at(-4.0, 2.0)],
            line,
        );
        if muted {
            for side in [-1.0, 1.0] {
                let wide = 1.8 * unit;
                ink.line(
                    at(2.0, -2.5 * side),
                    at(7.0, 2.5 * side),
                    wide,
                    self.theme.lit,
                );
            }
            return;
        }
        for (x, tall) in [(2.4, 2.4), (5.0, 4.6)] {
            let wave = [at(x, -tall), at(x + 1.5, 0.0), at(x, tall)];
            ink.stroke(&wave, 1.5 * unit, line, false);
        }
    }

    /// A sheet of paper with a coloured edge, for words that need a calm background.
    pub fn sheet(&self, ink: &mut Ink, corner: Vec2, size: Vec2, heading: &str) {
        ink.rect(
            corner.x + 8.0,
            corner.y + 8.0,
            size.x,
            size.y,
            fade(self.theme.ink, 0.55),
        );
        ink.rect(corner.x, corner.y, size.x, size.y, self.theme.paper);
        ink.rect(corner.x, corner.y, size.x, 58.0, self.theme.ink);
        ink.rect(corner.x, corner.y + 58.0, size.x, 5.0, self.theme.accent);
        let style = Style::new(28.0, self.theme.paper).weight(0.2).spread(0.06);
        self.letters
            .write(ink, heading, corner + vec2(28.0, 15.0), &style);
    }

    pub fn table(&self, ink: &mut Ink, table: &Table, nobody: &str) {
        let corner = vec2(54.0, 52.0);
        self.sheet(ink, corner, vec2(520.0, 506.0), "HIGH SCORES");
        self.entries(ink, table, corner + vec2(28.0, 86.0), 464.0, 49.0);
        if table.entries.is_empty() {
            let style = Style::new(18.0, self.theme.ink).weight(0.18).spread(0.05);
            self.letters
                .write(ink, nobody, corner + vec2(28.0, 96.0), &style);
        }
    }

    fn entries(&self, ink: &mut Ink, table: &Table, at: Vec2, width: f32, pitch: f32) {
        let size = pitch * 0.46;
        for (i, entry) in table.entries.iter().enumerate() {
            let y = at.y + pitch * i as f32;
            let style = Style::new(size, self.theme.ink).weight(0.18).spread(0.04);
            let faint = Style {
                colour: mix(self.theme.ink, self.theme.paper, 0.35),
                ..style
            };
            self.letters
                .write(ink, &(i + 1).to_string(), vec2(at.x, y), &faint);
            self.letters
                .write(ink, &entry.name, vec2(at.x + size * 2.0, y), &style);
            for k in 0..entry.skill {
                let x = at.x + size * 5.4 + size * 0.5 * f32::from(k);
                ink.rect(
                    x,
                    y + size * 0.15,
                    size * 0.3,
                    size * 0.7,
                    self.theme.accent,
                );
            }
            self.letters.write(
                ink,
                &entry.score.to_string(),
                vec2(at.x + width, y),
                &style.right(),
            );
        }
    }

    pub fn pause(&self, ink: &mut Ink, item: usize) {
        let corner = vec2(WIDTH / 2.0 - 220.0, 150.0);
        self.sheet(ink, corner, vec2(440.0, 260.0), "PAUSED");
        for (i, name) in PAUSE.into_iter().enumerate() {
            let y = corner.y + 88.0 + 52.0 * i as f32;
            let chosen = i == item;
            if chosen {
                ink.rect(corner.x + 20.0, y - 10.0, 400.0, 42.0, self.theme.accent);
            }
            let style = Style::new(
                21.0,
                if chosen {
                    self.theme.bright
                } else {
                    self.theme.ink
                },
            )
            .weight(0.19)
            .spread(0.05);
            self.letters
                .write(ink, name, vec2(corner.x + 38.0, y), &style);
        }
    }

    pub fn total(&self, ink: &mut Ink, at: Vec2, width: f32, score: u32) {
        ink.rect(at.x - 28.0, at.y, width + 56.0, 70.0, self.theme.ink);
        let label = Style::new(20.0, self.theme.lit).weight(0.2).spread(0.08);
        self.letters
            .write(ink, "SCORE", at + vec2(0.0, 25.0), &label);
        let number = Style::new(40.0, self.theme.paper).weight(0.19).right();
        self.letters
            .write(ink, &score.to_string(), at + vec2(width, 15.0), &number);
    }

    /// Along the bottom of both ends of a game that was not played for a score.
    pub fn leave(&self, ink: &mut Ink) {
        ink.rect(-4.0, SCENE, WIDTH + 8.0, PANEL + 4.0, self.theme.paper);
        ink.rect(-4.0, SCENE, WIDTH + 8.0, 5.0, self.theme.ink);
        let style = Style::new(18.0, self.theme.ink).weight(0.19).spread(0.06);
        let at = vec2(WIDTH / 2.0, SCENE + 45.0);
        self.letters
            .write(ink, "ENTER - CARRY ON", at, &style.centred());
    }

    /// Along the bottom of both ends: the name to sign with, or where the score came.
    pub fn sign(
        &self,
        ink: &mut Ink,
        signature: Option<&Signature>,
        place: Option<usize>,
        time: f32,
    ) {
        ink.rect(-4.0, SCENE, WIDTH + 8.0, PANEL + 4.0, self.theme.paper);
        ink.rect(-4.0, SCENE, WIDTH + 8.0, 5.0, self.theme.ink);
        let style = Style::new(18.0, self.theme.ink).weight(0.19).spread(0.06);
        let y = SCENE + 45.0;

        let Some(signature) = signature else {
            let text = match place {
                Some(place) => format!("PLACE {} IN THE HIGH SCORES", place + 1),
                None => "NOT A HIGH SCORE THIS TIME".to_owned(),
            };
            self.letters.write(ink, &text, vec2(54.0, y), &style);
            self.letters
                .write(ink, "ENTER - TITLE", vec2(WIDTH - 54.0, y), &style.right());
            return;
        };

        self.letters
            .write(ink, "A HIGH SCORE. SIGN HERE", vec2(54.0, y), &style);
        for (i, letter) in signature.letters.iter().enumerate() {
            let x = 470.0 + 74.0 * i as f32;
            let chosen = i == signature.cursor;
            let paper: Color = if chosen {
                self.theme.accent
            } else {
                self.theme.ink
            };
            ink.rect(x, SCENE + 20.0, 62.0, 68.0, paper);
            if chosen && time % 0.6 < 0.4 {
                ink.rect(x + 8.0, SCENE + 80.0, 46.0, 4.0, self.theme.lit);
            }
            let style = Style::new(40.0, self.theme.paper).weight(0.19).centred();
            let text = char::from(*letter).to_string();
            self.letters
                .write(ink, &text, vec2(x + 31.0, SCENE + 32.0), &style);
        }
        let hint = Style {
            size: 14.0,
            ..style
        }
        .right();
        self.letters.write(
            ink,
            "TYPE, OR USE THE ARROWS",
            vec2(WIDTH - 54.0, SCENE + 33.0),
            &hint,
        );
        self.letters
            .write(ink, "ENTER - DONE", vec2(WIDTH - 54.0, SCENE + 62.0), &hint);
    }
}
