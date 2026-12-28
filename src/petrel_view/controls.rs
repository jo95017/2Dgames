//! Which keys do what.

use macroquad::input::{KeyCode, get_char_pressed, is_key_down, is_key_pressed};

use crate::storm_petrel::Input;

/// The keys pressed since the last frame, and those held now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keys {
    pub flying: Input,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    /// Enter alone, where a finger still on the cannon must not choose.
    pub enter: bool,
    pub back: bool,
    pub pause: bool,
    pub mute: bool,
    pub full_screen: bool,
    /// A letter typed, as a capital.
    pub letter: Option<u8>,
}

const ROCKET: [KeyCode; 3] = [KeyCode::X, KeyCode::LeftControl, KeyCode::RightControl];
const BOMB: [KeyCode; 3] = [KeyCode::C, KeyCode::LeftShift, KeyCode::RightShift];

pub fn read() -> Keys {
    let held = |keys: &[KeyCode]| keys.iter().any(|&key| is_key_down(key));
    let pressed = |keys: &[KeyCode]| keys.iter().any(|&key| is_key_pressed(key));
    let axis = |plus: &[KeyCode], minus: &[KeyCode]| {
        f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)))
    };

    let mut letter = None;
    while let Some(typed) = get_char_pressed() {
        if typed.is_ascii_alphabetic() {
            letter = Some(typed.to_ascii_uppercase() as u8);
        }
    }

    Keys {
        flying: Input {
            throttle: axis(&[KeyCode::Right, KeyCode::D], &[KeyCode::Left, KeyCode::A]),
            climb: axis(&[KeyCode::Up, KeyCode::W], &[KeyCode::Down, KeyCode::S]),
            // A tap shorter than a frame still counts.
            cannon: held(&[KeyCode::Space]) || pressed(&[KeyCode::Space]),
            rocket: held(&ROCKET) || pressed(&ROCKET),
            bomb: held(&BOMB) || pressed(&BOMB),
            eject: held(&[KeyCode::E]),
        },
        up: pressed(&[KeyCode::Up]),
        down: pressed(&[KeyCode::Down]),
        left: pressed(&[KeyCode::Left]),
        right: pressed(&[KeyCode::Right]),
        confirm: pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]),
        enter: pressed(&[KeyCode::Enter, KeyCode::KpEnter]),
        back: pressed(&[KeyCode::Escape, KeyCode::Backspace]),
        pause: pressed(&[KeyCode::Escape, KeyCode::P]),
        mute: pressed(&[KeyCode::M]),
        full_screen: pressed(&[KeyCode::F11]),
        letter,
    }
}
