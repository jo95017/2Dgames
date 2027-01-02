//! The game's name, as on the poster of a fair. The font is Sancreek.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{GOLD, SOOT, WHITE};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(54.0, 60.0),
            size: 89.0,
            colours: &[SOOT, GOLD],
        },
        Line {
            at: vec2(50.0, 168.0),
            size: 126.0,
            colours: &[SOOT, WHITE],
        },
    ];
    NAME.write(ink, &lines);
}
