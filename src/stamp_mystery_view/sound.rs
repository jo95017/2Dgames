//! Which sound goes with what. A sound that has no file is silent.

use crate::shared::audio::Audio;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// Another thing is chosen, or pointed at.
    Point,
    /// A page turns, and a new letter lies on it.
    Letter,
    /// A stamp drops on the paper: the first clue, the second, and so on.
    Clue(usize),
    /// It cannot be done.
    Refused,
    /// It is not this country.
    Wrong,
    /// An ink pad is used up.
    Pad,
    Solved,
    /// The rubber stamp comes down.
    Thump,
    /// A stamp that was not in the album before.
    New,
    Missed,
    /// The map opens at another chart, or goes back to the world.
    Unfold,
    Fold,
    /// A page of the collection.
    Page,
}

pub fn cue(audio: &mut Audio, cue: Cue) {
    let (name, volume) = match cue {
        Cue::Point => ("point", 0.22),
        Cue::Letter => ("letter", 0.5),
        Cue::Clue(_) => ("clue", 0.5),
        Cue::Refused => ("refused", 0.35),
        Cue::Wrong => ("wrong", 0.55),
        Cue::Pad => ("pad", 0.45),
        Cue::Solved => ("solved", 0.65),
        Cue::Thump => ("thump", 0.8),
        Cue::New => ("new_stamp", 0.6),
        Cue::Missed => ("missed", 0.55),
        Cue::Unfold => ("unfold", 0.45),
        Cue::Fold => ("fold", 0.4),
        Cue::Page => ("page", 0.45),
    };
    // Each clue is a note higher.
    let rate = match cue {
        Cue::Clue(k) => 2.0_f32.powf(k.min(6) as f32 / 12.0),
        _ => 1.0,
    };
    audio.play(name, volume, 0.0, rate);
}
