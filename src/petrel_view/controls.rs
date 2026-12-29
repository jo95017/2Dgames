//! Which keys do what.

use macroquad::input::KeyCode;
use macroquad::math::Vec2;

use crate::shared::keys;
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

pub fn read() -> Keys {
    let keys = keys::read(Vec2::ZERO);
    Keys {
        flying: Input {
            throttle: keys.across,
            climb: keys.upward,
            cannon: keys.fire,
            bomb: keys.second,
            eject: keys::held(&[KeyCode::E]),
        },
        up: keys.up,
        down: keys.down,
        left: keys.left,
        right: keys.right,
        confirm: keys.confirm,
        enter: keys.enter,
        back: keys.back,
        pause: keys.pause,
        mute: keys.mute,
        full_screen: keys.full_screen,
        letter: keys.letter,
    }
}
