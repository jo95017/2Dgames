//! Who the detective is: a name typed once, and kept for the next time.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use macroquad::math::{Vec2, vec2};

use super::detective::{Droop, Feel, droop, wren};
use super::office::{GOLD, NIGHT, desk, lamp};
use super::pictures::kit::{CREAM, DARK};
use super::screens::outside;
use super::{desk::fit, game::Props};
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::keys::Keys;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, raised};
use crate::shared::scores;

/// The most letters in a name.
pub const LONGEST: usize = 12;

#[derive(Debug, Default)]
pub struct Badge {
    /// In capitals, and empty until somebody has said who they are.
    name: String,
    /// What it was before the writing began, for whoever thinks better of it.
    before: Option<String>,
    /// Where it is kept. None while testing, so that a test never saves.
    file: Option<PathBuf>,
}

impl Badge {
    pub fn load(testing: bool, folder: &str) -> Self {
        let file = scores::data_folder(folder)
            .filter(|_| !testing)
            .map(|folder| folder.join("name.txt"));
        Self::kept_in(file)
    }

    /// A missing or damaged file gives a detective without a name.
    pub fn kept_in(file: Option<PathBuf>) -> Self {
        let mut text = String::new();
        if let Some(file) = file.as_deref().and_then(|file| fs::File::open(file).ok()) {
            // More than a name needs. Anything that is not text is no name either.
            let _ = file.take(64).read_to_string(&mut text);
        }
        let name = text.trim();
        let valid = name.len() <= LONGEST && name.bytes().all(|it| it.is_ascii_uppercase());
        Self {
            name: if valid {
                name.to_owned()
            } else {
                String::new()
            },
            before: None,
            file,
        }
    }

    pub fn name(&self) -> Option<&str> {
        Some(self.name.as_str()).filter(|name| !name.is_empty())
    }

    /// "DETECTIVE MIA", or what stands for it when nobody has said.
    pub fn title(&self) -> String {
        match self.name() {
            Some(name) => format!("DETECTIVE {name}"),
            None => "DETECTIVE: YOU".to_owned(),
        }
    }

    /// Answers the keys. Returns false once the name is written, or left as it was.
    pub fn write(&mut self, keys: &Keys, audio: &mut Audio) -> bool {
        if self.before.is_none() {
            self.before = Some(self.name.clone());
        }
        // A letter that comes from a key held down is not meant.
        if let Some(letter) = keys.letter.filter(|_| keys.fresh) {
            if self.name.len() < LONGEST {
                self.name.push(char::from(letter));
                audio.play("ui_move", 0.7, 0.0, 1.0);
            }
        } else if keys.backspace {
            self.name.pop();
            audio.play("ui_move", 0.5, 0.0, 0.8);
        } else if keys.confirm || keys.escape {
            audio.play("ui_select", 0.7, 0.0, 1.0);
            let before = self.before.take().unwrap_or_default();
            if keys.escape {
                self.name = before;
            } else {
                self.save();
            }
            return false;
        }
        true
    }

    fn save(&self) {
        let Some(file) = &self.file else {
            return;
        };
        let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
        if let Err(error) = folder.and_then(|()| fs::write(file, &self.name)) {
            eprintln!("the detective's name was not saved: {error}");
        }
    }
}

/// A brass plate with the detective's name, standing on a desk. `at` is the middle of its foot.
pub fn plate(ink: &mut Ink, letters: &Lettering, badge: &Badge, at: Vec2, size: Vec2) {
    let half = size.x / 2.0;
    let slab = |lean: f32, top: f32, foot: f32| {
        [
            at + vec2(-half, -top),
            at + vec2(half, -top),
            at + vec2(half + lean, -foot),
            at + vec2(-half - lean, -foot),
        ]
    };
    ink.convex(
        &slab(6.0, size.y, 0.0).map(|at| at + vec2(5.0, 4.0)),
        fade(DARK, 0.45),
    );
    ink.convex(&slab(6.0, size.y, 0.0), mix(GOLD, DARK, 0.5));
    ink.convex(&slab(5.0, size.y, size.y * 0.14), GOLD);
    ink.rect(at.x - half, at.y - size.y, size.x, 1.8, CREAM);
    let tall = size.y * 0.5;
    let style = Style::new(tall, NIGHT).weight(0.2).narrow(0.84);
    let title = badge.title();
    let most = size.x - 14.0;
    let wide = letters.width(&title, &style).min(most);
    let corner = at - vec2(wide / 2.0, size.y * 0.8);
    fit(ink, letters, &title, corner, &style, most);
}

/// The screen on which a new detective signs in.
pub fn signing_in(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    let badge = &props.badge;
    outside(ink, props);
    let feel = if badge.name().is_some() {
        Feel::Glad
    } else {
        Feel::Calm
    };
    let watched = vec2(300.0, 330.0);
    let dog = Droop {
        feel,
        hat: true,
        towards: watched,
        time,
    };
    droop(ink, vec2(900.0, 566.0), 1.42, &dog);
    desk(ink, -20.0, 562.0);
    lamp(ink, vec2(1_160.0, 578.0), 1.0);
    wren(ink, vec2(1_050.0, 580.0), 1.5, feel, watched, time);

    panel(ink, vec2(36.0, 60.0), vec2(600.0, 470.0), NIGHT);
    let words = |ink: &mut Ink, text: &str, y: f32, size: f32, colour| {
        let style = Style::new(size, colour).weight(0.2).narrow(0.9).centred();
        raised(ink, letters, text, vec2(336.0, y), &style, DARK);
    };
    words(ink, "A NEW DETECTIVE!", 96.0, 44.0, GOLD);
    words(ink, "WHAT IS YOUR FIRST NAME?", 164.0, 27.0, CREAM);
    words(ink, "DETECTIVE", 232.0, 34.0, hex(0x84c4ff));

    let (corner, size) = (vec2(76.0, 288.0), vec2(520.0, 92.0));
    ink.rect(
        corner.x - 4.0,
        corner.y - 4.0,
        size.x + 8.0,
        size.y + 8.0,
        GOLD,
    );
    ink.rect(corner.x, corner.y, size.x, size.y, CREAM);
    let name = badge.name().unwrap_or_default();
    let style = Style::new(54.0, NIGHT).weight(0.2).narrow(0.9);
    let most = size.x - 60.0;
    let wide = letters.width(name, &style).min(most);
    let left = 336.0 - wide / 2.0;
    fit(ink, letters, name, vec2(left, 307.0), &style, most);
    if (time * 2.0).fract() < 0.6 {
        ink.rect(left + wide + 8.0, 302.0, 5.0, 64.0, hex(0xf03058));
    }
    let hint = if name.is_empty() {
        "TYPE IT ON THE KEYBOARD"
    } else {
        "PRESS ENTER WHEN IT IS RIGHT"
    };
    words(ink, hint, 412.0, 23.0, CREAM);
    words(
        ink,
        "BACKSPACE RUBS OUT A LETTER",
        462.0,
        17.0,
        mix(CREAM, NIGHT, 0.3),
    );
}
