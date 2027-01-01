//! What happened in a step, for the pictures and the sound.

use super::order::Order;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    PictureStarted,
    /// An order was written, or its number changed.
    Written,
    /// Orders were rubbed out.
    Rubbed,
    /// Something that is not allowed, or a list with no spaces left.
    Refused,
    SetOff,
    /// The snail began an order, which is at `index` in the list.
    Began {
        order: Order,
        index: usize,
    },
    /// The trail has just left the picture, for the first time in this try.
    Strayed,
    /// The list came to its end and the trail is not the picture. `strayed` is false if it was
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
