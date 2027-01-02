//! The game's name, as a snail would write it: in its own trail, in the neat joined letters of
//! a French school. The font is Playwrite FR Moderne.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::WHITE;
use crate::shared::ink::{Ink, hex};
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let wet = [hex(0x0a3c4c), hex(0xc4eade), WHITE];
    let lines = [
        Line {
            at: vec2(52.0, 62.0),
            size: 126.0,
            colours: &wet,
        },
        Line {
            at: vec2(59.0, 212.0),
            size: 126.0,
            colours: &wet,
        },
    ];
    NAME.write(ink, &lines);
}
