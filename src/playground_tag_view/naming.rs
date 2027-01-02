//! The screen where the player names the children.

use std::path::PathBuf;

use macroquad::math::vec2;
use macroquad::prelude::WHITE;

use super::child::{self, Mood, Pose};
use super::palette::{BOARD, BOARD_DEEP, CREAM, IT, LINE, YOU};
use super::screens::backdrop;
use crate::playground_tag::names::{LONGEST, Names};
use crate::playground_tag::yard::Dir;
use crate::playground_tag::{CHILDREN, PLAYER};
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, mix};
use crate::shared::keys::Keys;
use crate::shared::lettering::{Lettering, Style};

/// How each child plays, beside their name.
const ABOUT: [&str; CHILDREN] = [
    "THAT IS YOU",
    "FAST, BUT SOON PUFFED",
    "CAREFUL, AND HIDES",
    "FOLLOWS A FRIEND",
    "A DAYDREAMER",
];

/// The children's names, and which one is being changed.
pub struct Naming {
    pub names: Names,
    /// Where the names are kept. None while testing, so that a test never saves.
    pub file: Option<PathBuf>,
    row: usize,
    /// Set until a name is touched. Then the first letter typed starts it afresh.
    whole: bool,
}

impl Naming {
    pub fn new(file: Option<PathBuf>) -> Self {
        Self {
            names: file.as_deref().map(Names::load).unwrap_or_default(),
            file,
            row: PLAYER,
            whole: true,
        }
    }

    /// Answers the keys. Returns false once the player is done.
    pub fn update(&mut self, keys: &Keys, audio: &mut Audio) -> bool {
        if let Some(letter) = keys.letter.filter(|_| keys.fresh) {
            if self.whole {
                self.names.clear(self.row);
            }
            self.whole = false;
            let sound = if self.names.push(self.row, letter) {
                "ui_move"
            } else {
                "bump"
            };
            audio.play(sound, 0.7, 0.0, 1.0);
            return true;
        }

        if keys.enter || keys.escape {
            self.names.fill_gaps();
            if let Some(file) = &self.file
                && let Err(error) = self.names.save(file)
            {
                eprintln!("the names were not saved: {error}");
            }
            self.row = PLAYER;
            self.whole = true;
            audio.play("ui_select", 0.7, 0.0, 1.0);
            return false;
        }

        let down = i32::from(keys.down) - i32::from(keys.up);
        let turn = i32::from(keys.right) - i32::from(keys.left);
        if down != 0 {
            self.names.fill_gaps();
            self.row = (self.row as i32 + down).rem_euclid(CHILDREN as i32) as usize;
            self.whole = true;
        } else if turn != 0 {
            // The arrows turn the last letter round the alphabet.
            let letter = self.names.pop(self.row).unwrap_or(b'Z');
            let next = (i32::from(letter - b'A') + turn).rem_euclid(26) as u8;
            self.names.push(self.row, b'A' + next);
            self.whole = false;
        } else if keys.space {
            self.names.push(self.row, b'A');
            self.whole = false;
        } else if keys.backspace {
            self.names.pop(self.row);
            self.whole = false;
        } else {
            return true;
        }
        audio.play("ui_move", 0.7, 0.0, 1.0);
        true
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering, time: f32) {
        backdrop(ink);
        let title = Style::new(38.0, YOU).weight(0.19).spread(0.06);
        letters.write(ink, "WHO IS PLAYING", vec2(100.0, 72.0), &title);

        for who in 0..CHILDREN {
            self.draw_row(ink, letters, who, time);
        }

        let key = Style::new(13.0, LINE).weight(0.2).spread(0.05);
        let job = Style::new(16.0, CREAM).weight(0.18).spread(0.05);
        let hints = [
            ("UP DOWN", "PICK A CHILD"),
            ("A TO Z", "TYPE A NAME"),
            ("BACKSPACE", "RUB OUT"),
            ("LEFT RIGHT", "CHANGE LAST LETTER"),
            ("SPACE", "ADD A LETTER"),
        ];
        for (i, (cap, what)) in hints.into_iter().enumerate() {
            let at = vec2([96.0, 478.0, 742.0][i % 3], 574.0 + 48.0 * (i / 3) as f32);
            let wide = letters.width(cap, &key) + 20.0;
            ink.rect(at.x, at.y, wide, 29.0, CREAM);
            letters.write(ink, cap, at + vec2(10.0, 8.0), &key);
            letters.write(ink, what, at + vec2(wide + 12.0, 6.5), &job);
        }

        let done = Style::new(17.0, WHITE).weight(0.21).spread(0.05).centred();
        let glow = 0.5 + 0.5 * (time * 4.0).sin();
        ink.rect(938.0, 612.0, 262.0, 48.0, LINE);
        ink.rect(941.0, 615.0, 256.0, 42.0, mix(IT, YOU, 0.12 * glow));
        letters.write(ink, "ENTER OR ESC - DONE", vec2(1069.0, 627.5), &done);
    }

    fn draw_row(&self, ink: &mut Ink, letters: &Lettering, who: usize, time: f32) {
        let chosen = who == self.row;
        let top = 130.0 + 84.0 * who as f32;
        if chosen {
            ink.rect(84.0, top, 1112.0, 78.0, YOU);
            ink.rect(88.0, top + 4.0, 1104.0, 70.0, mix(BOARD, YOU, 0.16));
        }

        let mood = if chosen { Mood::Cheering } else { Mood::Happy };
        let pose = Pose::new(Dir::Down, mood, time);
        child::draw(
            ink,
            who,
            &pose,
            vec2(146.0, top + 71.0),
            if chosen { 1.25 } else { 1.35 },
        );

        // A box for each letter there is room for.
        let name = self.names.of(who).as_bytes();
        let style = Style::new(30.0, WHITE).weight(0.19).centred();
        for i in 0..LONGEST {
            let x = 212.0 + 50.0 * i as f32;
            let edited = chosen
                && if self.whole {
                    i < name.len()
                } else {
                    i + 1 == name.len().max(1)
                };
            let paper = if edited {
                IT
            } else if i < name.len() {
                mix(BOARD_DEEP, WHITE, 0.12)
            } else {
                BOARD_DEEP
            };
            ink.rect(x, top + 14.0, 45.0, 50.0, paper);
            if let Some(&letter) = name.get(i) {
                let letter = char::from(letter).to_string();
                letters.write(ink, &letter, vec2(x + 22.5, top + 24.0), &style);
            }
        }
        let about = Style::new(21.0, if chosen { YOU } else { CREAM })
            .weight(0.18)
            .spread(0.05);
        letters.write(ink, ABOUT[who], vec2(650.0, top + 29.0), &about);
    }
}
