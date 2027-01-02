//! The game's name, as a film of the nineteen thirties would show it. The font is Limelight.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::office::GOLD;
use super::pictures::kit::{CREAM, DARK};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(50.0, 56.0),
            size: 66.5,
            colours: &[DARK, CREAM],
        },
        Line {
            at: vec2(46.0, 143.0),
            size: 66.5,
            colours: &[DARK, GOLD],
        },
    ];
    NAME.write(ink, &lines);
}
