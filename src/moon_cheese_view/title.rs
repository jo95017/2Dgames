//! The game's name, as fat as a comic's. The font is Luckiest Guy.

use std::sync::LazyLock;

use macroquad::math::vec2;

use crate::shared::ink::Ink;
use crate::shared::poster::{GOLD, SOOT, WHITE};
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(50.5, 55.5),
            size: 106.0,
            colours: &[SOOT, WHITE],
        },
        Line {
            at: vec2(53.0, 178.0),
            size: 92.0,
            colours: &[SOOT, GOLD],
        },
    ];
    NAME.write(ink, &lines);
}
