//! A sheet of every portrait that has been drawn, for whoever draws them.

use macroquad::math::vec2;

use super::pictures::kit::{Gaze, Temper};
use super::pictures::{Album, PICTURES};
use crate::creature_detective::facts;
use crate::shared::ink::{Ink, Place, hex};
use crate::shared::lettering::{Lettering, Style};

const ACROSS: usize = 7;
const DOWN: usize = 4;
/// Seconds for each page.
const PAGE: f32 = 5.0;

pub fn sheet(ink: &mut Ink, letters: &Lettering, album: &Album, time: f32) {
    ink.rect(0.0, 0.0, 1280.0, 720.0, hex(0x180b2c));
    let pages = PICTURES.len().div_ceil(ACROSS * DOWN);
    let page = (time / PAGE) as usize % pages;
    let drawn = PICTURES.iter().skip(page * ACROSS * DOWN);
    for (k, (species, ..)) in drawn.take(ACROSS * DOWN).enumerate() {
        let Some(animal) = facts::animals().iter().position(|a| a.species == *species) else {
            continue;
        };
        let at = vec2(
            94.0 + 182.0 * (k % ACROSS) as f32,
            82.0 + 179.0 * (k / ACROSS) as f32,
        );
        let gaze = Gaze {
            temper: Temper::Itself,
            towards: at,
            // Between blinks.
            time: 1.0,
        };
        let portrait = album.at(animal, 150.0);
        portrait.show(ink, &Place::new(at), Some(&gaze), 0.2);
        let style = Style::new(11.0, hex(0xfff0d8)).light().centred();
        letters.write(ink, species, at + vec2(0.0, 78.0), &style);
    }
}
