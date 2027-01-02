//! The game's name, as a machine would write it. The font is Audiowide.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{GOLD, SOOT, WHITE};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(46.0, 55.0),
            size: 90.0,
            colours: &[SOOT, GOLD],
        },
        Line {
            at: vec2(49.5, 166.0),
            size: 75.0,
            colours: &[SOOT, WHITE],
        },
    ];
    NAME.write(ink, &lines);
}
