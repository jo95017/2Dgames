//! Which sound each event makes. Every kind of piece has a voice of its own.

use crate::picnic_chess::{Ending, Event, Kind, Side, Square, World, file};
use crate::shared::audio::Audio;

/// How far to the left or right of the board a sound comes from.
fn pan(at: Square) -> f32 {
    (file(at) as f32 / 7.0 - 0.5) * 0.7 - 0.2
}

fn voice(kind: Kind) -> &'static str {
    match kind {
        Kind::Pawn => "pawn",
        Kind::Knight => "knight",
        Kind::Bishop => "bishop",
        Kind::Rook => "rook",
        Kind::Queen => "queen",
        Kind::King => "king",
    }
}

/// How high a side speaks. The barbarians are larger.
fn size(side: Side) -> f32 {
    match side {
        Side::Romans => 1.0,
        Side::Barbarians => 0.8,
    }
}

pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    // No two together sound the same.
    let rate = 1.0 + 0.04 * (count % 4) as f32;
    let speak = |audio: &mut Audio, at: Square, volume: f32, rate: f32| {
        if let Some(piece) = world.board.at(at) {
            audio.play(voice(piece.kind), volume, pan(at), rate * size(piece.side));
        }
    };
    match *event {
        Event::Started => audio.play("gather", 0.45, 0.0, 1.0),
        Event::Pointed { at } => audio.play("point", 0.3, pan(at), rate),
        Event::PickedUp { at } => speak(audio, at, 0.5, rate),
        Event::PutBack { at } => audio.play("settle", 0.4, pan(at), 1.0),
        Event::NotYours { at } => audio.play("nobody", 0.4, pan(at), 1.0),
        Event::NotAllowed { next, .. } => audio.play("refuse", 0.5, pan(next.to), 1.0),
        Event::Warned { at, .. } => audio.play("warn", 0.6, pan(at), 1.0),
        Event::Moved { side, piece, next } => {
            let name = match piece.kind {
                Kind::Pawn => "go_pawn",
                Kind::Knight => "go_knight",
                Kind::Bishop => "go_bishop",
                Kind::Rook => "go_rook",
                Kind::Queen => "go_queen",
                Kind::King => "go_king",
            };
            audio.play(name, 0.55, pan(next.to), size(side).sqrt());
        }
        Event::Taken { at, piece } => {
            audio.play("whee", 0.5, pan(at), rate * size(piece.side));
        }
        Event::Castled { to, .. } => audio.play("castle", 0.5, pan(to), 1.0),
        Event::Choosing => audio.play("choosing", 0.5, 0.5, 1.0),
        Event::Promoted { at, .. } => audio.play("promote", 0.6, pan(at), 1.0),
        Event::Check { side } => audio.play("check", 0.6, 0.0, size(side.other())),
        Event::TookBack => audio.play("rewind", 0.5, 0.3, 1.0),
        Event::CannotTakeBack => audio.play("no_more", 0.5, 0.6, 1.0),
        Event::StageDone => audio.play("stage", 0.6, 0.0, 1.0),
        Event::StageAgain => audio.play("again", 0.5, 0.0, 1.0),
        Event::Over { ending } => match ending {
            Ending::Checkmate(_) => audio.play("mate", 0.7, 0.0, 1.0),
            Ending::LessonDone => audio.play("stage", 0.6, 0.0, 1.0),
            _ => audio.play("drawn", 0.6, 0.0, 1.0),
        },
    }
}

/// Somebody sits down to eat.
pub fn sit(kind: Kind, count: u32, audio: &mut Audio) {
    let low = if kind == Kind::Pawn { 1.15 } else { 0.95 };
    audio.play("munch", 0.45, 0.6, low + 0.05 * (count % 3) as f32);
}
