//! Which sound goes with what.

use crate::shared::audio::Audio;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// Another thing is chosen, or pointed at.
    Point,
    /// A note with the night's mystery on it.
    Mystery,
    Ask,
    Yes,
    No,
    /// A portrait turns over: the first of a row, the second, and so on.
    Turn(usize),
    /// The player turns one.
    Hand,
    /// It cannot be done.
    Refused,
    /// "Is it the...?"
    Suspect,
    Wrong,
    Solved,
    Missed,
    /// A magnifying glass comes apart.
    Glass,
    Swap,
    Think,
    /// "You are thinking of the...!"
    Named,
    Stumped,
    Told,
}

pub fn cue(audio: &mut Audio, cue: Cue) {
    let (name, volume) = match cue {
        Cue::Point => ("point", 0.22),
        Cue::Mystery => ("mystery", 0.5),
        Cue::Ask => ("ask", 0.4),
        Cue::Yes => ("yes", 0.6),
        Cue::No => ("no", 0.6),
        Cue::Turn(_) => ("turn", 0.3),
        Cue::Hand => ("hand", 0.45),
        Cue::Refused => ("refused", 0.35),
        Cue::Suspect => ("suspect", 0.5),
        Cue::Wrong => ("wrong", 0.55),
        Cue::Solved => ("solved", 0.65),
        Cue::Missed => ("missed", 0.55),
        Cue::Glass => ("glass", 0.45),
        Cue::Swap => ("swap", 0.55),
        Cue::Think => ("think", 0.35),
        Cue::Named => ("named", 0.6),
        Cue::Stumped => ("stumped", 0.55),
        Cue::Told => ("told", 0.55),
    };
    // A row of portraits climbs, half a tone each time, for two octaves at most.
    let rate = match cue {
        Cue::Turn(k) => 2.0_f32.powf(k.min(24) as f32 / 12.0),
        _ => 1.0,
    };
    audio.play(name, volume, 0.0, rate);
}
