//! The game's name, leaning into the wind. The font is Racing Sans One.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{INK, PAPER};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(55.0, 60.0),
            size: 100.0,
            colours: &[INK, PAPER],
        },
        Line {
            at: vec2(54.0, 183.0),
            size: 100.0,
            colours: &[INK, PAPER],
        },
    ];
    NAME.write(ink, &lines);
}
