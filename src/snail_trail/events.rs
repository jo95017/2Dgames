//! What happened in a step, for the pictures and the sound.

use super::code::Why;
use super::order::Order;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    PictureStarted,
    /// A key was typed.
    Written,
    /// Something was rubbed out.
    Rubbed,
    /// A key that means nothing here, or a programme with no spaces left.
    Refused,
    /// The programme cannot be played. What is wrong is marked, and it costs no try.
    Senseless(Why),
    SetOff,
    /// The snail began an order, which is at `index` in the list.
    Began {
        order: Order,
        index: usize,
    },
    /// The trail has just left the picture, for the first time in this try.
    Strayed,
    /// The programme came to its end and the trail is not the picture. `strayed` is false if it was
    /// right as far as it went.
    WentWrong {
        strayed: bool,
    },
    Right {
        points: u32,
    },
    /// Too many tries. A lettuce is spent on another picture.
    LettuceSpent,
    Won,
    Lost,
}
