//! The keys and mouse, as every game reads them.

use macroquad::input::{
    KeyCode, MouseButton, get_char_pressed, get_last_key_pressed, is_key_down, is_key_pressed,
    is_mouse_button_down, is_mouse_button_pressed,
};
use macroquad::math::Vec2;

/// One of the four ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// What was pressed since the last frame, and what is held now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keys {
    /// Held: -1 is left, 1 is right.
    pub across: f32,
    /// Held: -1 is down, 1 is up.
    pub upward: f32,
    /// Space, held or tapped.
    pub fire: bool,
    /// B or Shift, held or tapped.
    pub second: bool,

    /// An arrow, W, A, S or D pressed afresh. Holding it does not count again.
    pub way: Option<Way>,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub space: bool,
    /// Enter or Space.
    pub confirm: bool,
    /// Enter alone, where a finger still on Space must not choose.
    pub enter: bool,
    /// Escape or Backspace.
    pub back: bool,
    pub escape: bool,
    pub backspace: bool,
    /// Escape or P.
    pub pause: bool,
    pub mute: bool,
    pub full_screen: bool,
    /// Whether any key went down since the last frame. A letter typed without one comes from
    /// a key that is being held.
    pub fresh: bool,
    /// A letter typed, as a capital.
    pub letter: Option<u8>,
    /// A digit typed, from 0 to 9.
    pub digit: Option<u8>,
    /// Everything typed since the last frame, in order, with letters as capitals. It is for a
    /// game where the order matters, or that reads brackets.
    pub text: [Option<char>; 4],

    /// The mouse's place in the picture, in canvas units.
    pub pointer: Vec2,
    pub click: bool,
    pub button: bool,
}

const FIRE: [KeyCode; 1] = [KeyCode::Space];
const SECOND: [KeyCode; 3] = [KeyCode::B, KeyCode::LeftShift, KeyCode::RightShift];
const WAYS: [(Way, [KeyCode; 2]); 4] = [
    (Way::Up, [KeyCode::Up, KeyCode::W]),
    (Way::Down, [KeyCode::Down, KeyCode::S]),
    (Way::Left, [KeyCode::Left, KeyCode::A]),
    (Way::Right, [KeyCode::Right, KeyCode::D]),
];
const ENTER: [KeyCode; 2] = [KeyCode::Enter, KeyCode::KpEnter];

pub fn held(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&key| is_key_down(key))
}

pub fn tapped(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&key| is_key_pressed(key))
}

#[derive(Debug, Default, PartialEq)]
struct Typed {
    letter: Option<u8>,
    digit: Option<u8>,
    text: [Option<char>; 4],
}

/// Sorts out what was typed in one frame. The last letter and the last digit count.
fn gather(typed: impl Iterator<Item = char>) -> Typed {
    let mut found = Typed::default();
    for (k, typed) in typed.filter(char::is_ascii_graphic).enumerate() {
        let typed = typed.to_ascii_uppercase();
        if typed.is_ascii_alphabetic() {
            found.letter = Some(typed as u8);
        } else if typed.is_ascii_digit() {
            found.digit = Some(typed as u8 - b'0');
        }
        if let Some(place) = found.text.get_mut(k) {
            *place = Some(typed);
        }
    }
    found
}

pub fn read(pointer: Vec2) -> Keys {
    let axis = |plus: &[KeyCode], minus: &[KeyCode]| {
        f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)))
    };

    let Typed {
        letter,
        digit,
        text,
    } = gather(std::iter::from_fn(get_char_pressed));

    Keys {
        across: axis(&[KeyCode::Right, KeyCode::D], &[KeyCode::Left, KeyCode::A]),
        upward: axis(&[KeyCode::Up, KeyCode::W], &[KeyCode::Down, KeyCode::S]),
        // A tap shorter than a frame still counts.
        fire: held(&FIRE) || tapped(&FIRE),
        second: held(&SECOND) || tapped(&SECOND),
        way: WAYS
            .iter()
            .find(|(_, keys)| tapped(keys))
            .map(|&(way, _)| way),
        up: tapped(&[KeyCode::Up]),
        down: tapped(&[KeyCode::Down]),
        left: tapped(&[KeyCode::Left]),
        right: tapped(&[KeyCode::Right]),
        space: tapped(&FIRE),
        confirm: tapped(&ENTER) || tapped(&FIRE),
        enter: tapped(&ENTER),
        back: tapped(&[KeyCode::Escape, KeyCode::Backspace]),
        escape: tapped(&[KeyCode::Escape]),
        backspace: tapped(&[KeyCode::Backspace]),
        pause: tapped(&[KeyCode::Escape, KeyCode::P]),
        mute: tapped(&[KeyCode::M]),
        full_screen: tapped(&[KeyCode::F11]),
        fresh: get_last_key_pressed().is_some(),
        letter,
        digit,
        text,
        pointer,
        click: is_mouse_button_pressed(MouseButton::Left),
        button: is_mouse_button_down(MouseButton::Left),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_in_one_frame_is_kept_in_order() {
        let typed = gather("r4(\r ".chars());
        assert_eq!(typed.text, [Some('R'), Some('4'), Some('('), None]);
        assert_eq!((typed.letter, typed.digit), (Some(b'R'), Some(4)));
        // More than there is room for does no harm, and the last ones still count.
        let typed = gather("F5RF2".chars());
        assert_eq!(typed.text, ['F', '5', 'R', 'F'].map(Some));
        assert_eq!((typed.letter, typed.digit), (Some(b'F'), Some(2)));
        assert_eq!(gather("".chars()), Typed::default());
    }
}
