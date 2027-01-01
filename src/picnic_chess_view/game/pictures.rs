//! What a game looks like just now: the pieces and their faces, the marks on the board, the
//! table and whoever is sitting at it.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};

use super::{FLIES, Guest, LIVELY, PicnicChess, Props, Slide, WAITS};
use crate::picnic_chess::{Ending, Goal, Kind, Mode, Move, Phase, Piece, Side, Square, file, row};
use crate::picnic_chess_view::cloth::{self, STANDING, foot, middle, square_at};
use crate::picnic_chess_view::effects::arc;
use crate::picnic_chess_view::hosts::{self, host};
use crate::picnic_chess_view::palette::{CORAL, CRIMSON, GOLD, SOOT, WHITE, WOOD, ease, pen};
use crate::picnic_chess_view::pieces::{Figure, piece};
use crate::picnic_chess_view::table::{self, DISHES, SEATED, goose};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, Place, fade, mix};

impl PicnicChess {
    pub(super) fn seats(&self) -> Vec<table::Seat> {
        let table = self.table();
        let mut each = [Side::Romans, Side::Barbarians].map(|side| {
            let kinds: Vec<Kind> = self
                .guests
                .iter()
                .filter(|guest| guest.piece.side == side)
                .map(|guest| guest.piece.kind)
                .collect();
            table.seats(&kinds).into_iter()
        });
        let seats = self
            .guests
            .iter()
            .filter_map(|guest| each[guest.piece.side as usize].next());
        seats.collect()
    }

    /// How lively the table is, from 0 to 1. It is calm while anybody is thinking.
    fn lively(&self) -> f32 {
        if self.world.phase == Phase::Over {
            return 1.0;
        }
        let since = self
            .guests
            .last()
            .map_or(LIVELY, |guest| (guest.age - WAITS - FLIES).max(0.0));
        (1.0 - since / LIVELY).max(0.0)
    }

    /// Where everybody is looking.
    fn focus(&self) -> Vec2 {
        match self.world.phase {
            Phase::Moving => self.world.last.map_or(self.pointer, |last| middle(last.to)),
            Phase::Thinking => vec2(1_170.0, 90.0),
            _ if self.keyed => middle(self.world.cursor),
            _ => self.pointer,
        }
    }

    fn mood(&self, at: Square, piece: Piece, treats: &[Square]) -> (Mood, bool) {
        let world = &self.world;
        let in_check = piece.kind == Kind::King && world.board.is_in_check(piece.side);
        if world.phase == Phase::Over {
            return match world.ending {
                Some(Ending::Checkmate(side)) if side == piece.side => (Mood::Laugh, false),
                Some(Ending::Checkmate(_)) if in_check => (Mood::Wince, true),
                Some(Ending::Checkmate(_)) => (Mood::Shock, false),
                _ => (Mood::Glad, false),
            };
        }
        if in_check || self.at_risk() == Some(at) {
            return (Mood::Shock, true);
        }
        if world.picked == Some(at) {
            return (Mood::Keen, false);
        }
        // There is pie.
        if treats.contains(&at) {
            return (Mood::Glad, false);
        }
        if world.last.is_some_and(|last| last.to == at) && world.phase != Phase::Ready {
            let took = self.gloats[piece.side as usize] < 1.6;
            return (if took { Mood::Laugh } else { Mood::Glad }, false);
        }
        (Mood::Calm, false)
    }

    /// Where a piece is drawn, and how it leans and turns as it goes.
    fn stance(&self, at: Square, kind: Kind) -> Place {
        let home = foot(at);
        let size = STANDING;
        let place = Place::new(home).scaled(size, size);
        let world = &self.world;
        if let Some(slide) = self.slides.iter().find(|slide| slide.to == at) {
            return strut(slide, home, kind, size);
        }
        if world.phase == Phase::Ready && self.intro.is_none() {
            // Everybody arrives at a run, file by file.
            let late = 0.07 * file(at) as f32 + 0.02 * row(at) as f32;
            let t = ((world.phase_time - late) / 0.3).clamp(0.0, 1.0);
            let drop = 60.0 * (1.0 - t) * (1.0 - t);
            let squash = 1.0 - 0.16 * (t * PI).sin();
            let grown = size * ease(t * 2.0);
            return Place::new(home - vec2(0.0, drop)).scaled(grown, grown * squash);
        }
        if world.picked == Some(at) {
            if self.hold.is_some() && !self.keyed {
                let lean = 0.07 * (self.time * 8.0).sin();
                return Place::new(self.pointer + vec2(0.0, 30.0))
                    .scaled(size * 1.14, size * 1.14)
                    .turned(lean);
            }
            let lift = 9.0 + 2.5 * (self.time * 5.0).sin();
            return Place::new(home - vec2(0.0, lift))
                .scaled(size * 1.05, size * 1.05)
                .turned(0.05 * (self.time * 5.0).cos());
        }
        if world.phase == Phase::Over
            && let Some(Ending::Checkmate(side)) = world.ending
        {
            let hop = (self.time * 5.0 + f32::from(at)).sin().abs() * 7.0;
            let won = world.board.at(at).is_some_and(|piece| piece.side == side);
            if won {
                return Place::new(home - vec2(0.0, hop)).scaled(size, size);
            }
            if kind == Kind::King {
                // He takes his bow.
                let tip = 1.25 * ease(world.phase_time / 0.7);
                return Place::new(home - vec2(18.0 * tip, 6.0 * tip))
                    .scaled(size, size)
                    .turned(-tip);
            }
        }
        place
    }

    /// Where the piece in the hand can go, as far as this skill shows it, and whether it would
    /// take something there.
    fn ways(&self) -> impl Iterator<Item = (Square, bool)> + '_ {
        let world = &self.world;
        world.shown().into_iter().map(|to| {
            let takes = world.picked.is_some_and(|from| {
                let next = Move {
                    from,
                    to,
                    promote: None,
                };
                world.board.taken_by(next).is_some()
            });
            (to, takes)
        })
    }

    pub(super) fn draw_pieces(&self, ink: &mut Ink, props: &Props) {
        let world = &self.world;
        let treats: Vec<Square> = self
            .ways()
            .filter(|&(_, takes)| takes)
            .map(|(to, _)| to)
            .collect();
        let focus = self.focus();
        let moving =
            |at: Square| world.picked == Some(at) || self.slides.iter().any(|slide| slide.to == at);
        // From the far side to the near, and whoever is on the move over all the rest.
        let mut all: Vec<(Square, Piece)> = world.board.pieces().collect();
        all.sort_by_key(|&(at, _)| (moving(at), 7 - row(at)));
        for (at, one) in all {
            let (mood, sweats) = self.mood(at, one, &treats);
            let way = (focus - middle(at)).clamp_length_max(150.0) / 150.0;
            let mut figure = Figure::new(
                one,
                mood,
                vec2(way.x, -way.y),
                self.time + 0.73 * f32::from(at),
            );
            figure.sweats = sweats;
            let place = self.stance(at, one.kind);
            if moving(at) {
                let down = foot(at) - vec2(0.0, 6.0);
                let under = if world.picked == Some(at) && self.hold.is_none() {
                    down
                } else {
                    vec2(place.at.x, place.at.y + 4.0)
                };
                ink.ellipse(under, vec2(25.0, 8.0), fade(SOOT, 0.4));
            }
            let mut drawing = pen(ink, place.at, 1.0);
            drawing.place = place;
            piece(&mut drawing, &props.cuts, &figure);
        }
        for at in treats {
            cloth::slice(ink, cloth::corner(at), cloth::SQUARE, self.time);
        }
    }

    /// Marks that lie on the cloth, under the pieces.
    pub(super) fn draw_marks(&self, ink: &mut Ink) {
        let world = &self.world;
        if let Some(last) = world.last {
            cloth::last(ink, last.from, last.to);
        }
        if let Some(stage) = world.lesson_stage() {
            let barbarians = world
                .board
                .pieces()
                .filter(|(_, one)| one.side == Side::Barbarians);
            match stage.goal {
                Goal::TakeAll => {
                    for (at, _) in barbarians {
                        cloth::target(ink, at, self.time);
                    }
                }
                Goal::Mate => {
                    for (at, one) in barbarians {
                        if one.kind == Kind::King {
                            cloth::target(ink, at, self.time);
                        }
                    }
                }
                Goal::Race => cloth::finish(ink, self.time),
                Goal::Escape => {}
            }
        }
        for side in [Side::Romans, Side::Barbarians] {
            if let Some(king) = world
                .board
                .king(side)
                .filter(|_| world.board.is_in_check(side))
            {
                cloth::check(ink, king, self.time);
            }
        }
        if let Some(from) = world.picked {
            cloth::picked(ink, from);
        }
        for (to, takes) in self.ways() {
            if takes {
                cloth::treat(ink, cloth::corner(to), cloth::SQUARE);
            } else {
                cloth::plate(ink, middle(to), 1.0);
            }
        }
    }

    /// Marks that must not be hidden by anybody.
    pub(super) fn draw_signs(&self, ink: &mut Ink) {
        let world = &self.world;
        if world.phase == Phase::Turn {
            let off = if self.nobody < 0.35 {
                5.0 * (self.nobody * 40.0).sin() * (1.0 - self.nobody / 0.35)
            } else {
                0.0
            };
            if self.keyed {
                cloth::pointed(ink, world.cursor, off, true);
            } else if let Some(at) = square_at(self.pointer) {
                cloth::pointed(ink, at, off, false);
            }
        }
        if let Some((next, _)) = world.warning {
            cloth::doubtful(ink, next.from, next.to, self.time);
        }
        if let Some(at) = self.at_risk() {
            cloth::alarm(ink, at, self.time);
        }
        for side in [Side::Romans, Side::Barbarians] {
            if let Some(king) = world
                .board
                .king(side)
                .filter(|_| world.board.is_in_check(side))
            {
                cloth::alarm(ink, king, self.time);
            }
        }
        if let Some((at, age)) = self.refused {
            cloth::refused(ink, at, age);
        }
    }

    pub(super) fn draw_table(&self, ink: &mut Ink, props: &Props) {
        let table = self.table();
        let lively = self.lively();
        let seats = self.seats();
        let pies = [CRIMSON, CORAL, GOLD];
        let gape = self.guests.last().map_or(0.0, |guest| {
            let since = guest.age - WAITS;
            if (0.0..0.9).contains(&since) {
                (since * 14.0).sin().abs()
            } else {
                0.0
            }
        });
        let look = if gape > 0.0 {
            -0.8
        } else {
            (self.time * 0.4).sin()
        };
        let perch = vec2(986.0, table.top + 2.0);
        goose(&mut pen(ink, perch, 0.66), gape, look, self.time, pies[0]);

        for side in [Side::Romans, Side::Barbarians] {
            let served: Vec<_> = self
                .guests
                .iter()
                .zip(&seats)
                .enumerate()
                .filter(|(_, (guest, _))| guest.piece.side == side)
                .map(|(k, (guest, &seat))| {
                    let here = ((guest.age - WAITS - FLIES * 0.6) / 0.3).clamp(0.0, 1.0);
                    (seat, k * 3 % DISHES, here)
                })
                .filter(|&(_, _, here)| here > 0.0)
                .collect();
            table.serve(ink, side, &served, self.time);
        }
        let mut sitting: Vec<(usize, &Guest)> = self
            .guests
            .iter()
            .enumerate()
            .filter(|(_, guest)| guest.age >= WAITS + FLIES)
            .collect();
        sitting.sort_by_key(|&(k, _)| (seats[k].1, 1 - seats[k].0));
        for (k, guest) in sitting {
            let at = table.place(guest.piece.side, seats[k]);
            let beat = self.time * 7.0 + k as f32 * 1.9;
            let hop = 7.0 * lively * beat.sin().abs();
            let fresh = guest.age < WAITS + FLIES + 1.4;
            let mood = if fresh || lively > 0.45 {
                [Mood::Laugh, Mood::Glad, Mood::Laugh][k % 3]
            } else {
                [Mood::Calm, Mood::Glad, Mood::Calm][k % 3]
            };
            let way = if guest.piece.side == Side::Romans {
                1.0
            } else {
                -1.0
            };
            let look = vec2(0.7 * way, -0.3);
            let mut figure = Figure::new(guest.piece, mood, look, self.time + k as f32);
            figure.dines = true;
            let mut drawing = pen(ink, at - vec2(0.0, hop), SEATED);
            drawing.place = drawing.place.turned(0.07 * lively * (beat * 0.5).sin());
            piece(&mut drawing, &props.cuts, &figure);
        }
    }

    /// Whoever has just been taken, on the way to the table.
    pub(super) fn draw_flights(&self, ink: &mut Ink, props: &Props) {
        let table = self.table();
        let seats = self.seats();
        for (guest, &seat) in self.guests.iter().zip(&seats) {
            if guest.age >= WAITS + FLIES {
                continue;
            }
            let t = ease((guest.age - WAITS) / FLIES);
            let to = table.place(guest.piece.side, seat);
            let at = arc(guest.from, to, t, 130.0);
            let size = STANDING + (SEATED - STANDING) * t + 0.25 * (t * PI).sin();
            let mood = if t > 0.0 { Mood::Laugh } else { Mood::Shock };
            let mut figure = Figure::new(guest.piece, mood, vec2(0.6, 0.2), self.time);
            figure.dines = t > 0.0;
            let mut drawing = pen(ink, at, size);
            drawing.place = drawing.place.turned(-TAU * t);
            piece(&mut drawing, &props.cuts, &figure);
        }
    }

    /// The chief, and with two players the general as well.
    pub(super) fn draw_hosts(&self, ink: &mut Ink) {
        let world = &self.world;
        let to_eyes = |at: Vec2| {
            let way = (self.focus() - at).clamp_length_max(260.0) / 260.0;
            vec2(way.x, -way.y)
        };
        let mut pose = Pose {
            mood: Mood::Calm,
            look: to_eyes(vec2(1_170.0, 90.0)),
            time: self.time,
            hands: hosts::IDLE,
        };
        if world.mode == Mode::Two {
            for (side, x) in [(Side::Romans, 776.0), (Side::Barbarians, 1_196.0)] {
                let turn = world.board.turn == side && world.phase != Phase::Over;
                let mut pose = Pose {
                    look: to_eyes(vec2(x, 110.0)),
                    ..pose
                };
                if world.phase == Phase::Over {
                    let won = world.ending == Some(Ending::Checkmate(side));
                    pose.mood = if won { Mood::Laugh } else { Mood::Glad };
                    if won {
                        pose.hands = hosts::CHEERS;
                    }
                } else if turn {
                    pose.mood = Mood::Keen;
                    pose.hands = hosts::PONDERS;
                } else if self.gloats[side as usize] < 1.5 {
                    pose.mood = Mood::Laugh;
                }
                let size = if turn { 0.8 } else { 0.64 };
                host(&mut pen(ink, vec2(x, 188.0), size), side, &pose, 0.0);
            }
            return;
        }
        if self.lesson().is_some() {
            if world.phase == Phase::Between {
                pose.mood = Mood::Glad;
                pose.hands = hosts::CHEERS;
            } else if self.world.phase == Phase::Turn {
                pose.mood = Mood::Keen;
            }
            pose.look = vec2(-0.8, -0.2);
            host(
                &mut pen(ink, vec2(1_124.0, 330.0), 0.7),
                Side::Romans,
                &pose,
                0.0,
            );
            return;
        }

        let chief = Side::Barbarians;
        let in_check = world.board.is_in_check(chief);
        let (took, lost) = (self.gloats[1], self.gloats[0]);
        let mut steam = 0.0;
        let mut at = vec2(1_172.0, 194.0);
        match world.phase {
            Phase::Over => match world.ending {
                Some(Ending::Checkmate(Side::Romans)) => {
                    pose.mood = Mood::Shock;
                    pose.hands = hosts::CHEERS;
                }
                Some(Ending::Checkmate(Side::Barbarians)) => {
                    pose.mood = Mood::Laugh;
                    pose.hands = hosts::CHEERS;
                    at.y -= 8.0 * (self.time * 6.0).sin().abs();
                }
                _ => pose.mood = Mood::Glad,
            },
            Phase::Thinking => {
                // His eyes go all over the board, and his hand goes into his beard.
                let t = world.phase_time;
                pose.mood = if in_check { Mood::Shock } else { Mood::Calm };
                pose.look = vec2(-0.6 + 0.4 * (t * 9.0).sin(), -0.3 + 0.5 * (t * 6.0).cos());
                pose.hands = hosts::PONDERS;
                pose.hands[0].y += 7.0 * (t * 14.0).sin();
                steam = ease((t - 0.3) / 0.4);
            }
            _ if took < 1.5 => {
                pose.mood = Mood::Laugh;
                pose.hands = hosts::HOLDS;
            }
            _ if lost < 1.5 => pose.mood = Mood::Shock,
            _ if in_check => pose.mood = Mood::Wince,
            _ => {}
        }
        host(&mut pen(ink, at, 0.84), chief, &pose, steam);
        // His own end of the far bench, with something to be going on with.
        ink.rect(1_088.0, 190.0, 196.0, 11.0, WOOD);
        ink.rect(1_088.0, 190.0, 196.0, 2.5, mix(WOOD, WHITE, 0.45));
        if in_check {
            hosts::drop(&mut pen(ink, at, 0.84), vec2(44.0, 150.0), self.time);
        }
    }

    pub(super) fn turn_text(&self) -> &'static str {
        let romans = self.world.board.turn == Side::Romans;
        match (self.world.mode, self.world.phase) {
            (_, Phase::Over) => "THE GAME IS OVER",
            (Mode::Two, _) if romans => "ROMANS TO MOVE",
            (Mode::Two, _) => "BARBARIANS TO MOVE",
            (_, Phase::Promoting) => "CHOOSE A HAT",
            _ if romans => "YOUR TURN",
            (Mode::Lesson(_), _) => "THEIR TURN",
            _ => "THE CHIEF IS THINKING",
        }
    }
}

/// How a piece goes: each kind has a way of its own.
fn strut(slide: &Slide, home: Vec2, kind: Kind, size: f32) -> Place {
    let t = (slide.age / slide.long).clamp(0.0, 1.0);
    let way = (home.x - slide.from.x).signum() * (home.x - slide.from.x).abs().min(1.0);
    if !slide.struts {
        let shake = 0.16 * (t * 22.0).sin() * (1.0 - t);
        return Place::new(slide.from.lerp(home, ease(t)))
            .scaled(size, size)
            .turned(shake);
    }
    let wave = (t * PI).sin();
    let (along, lift, lean, wide, tall) = match kind {
        // Two little hops.
        Kind::Pawn => (
            ease(t),
            11.0 * (t * TAU).sin().abs(),
            0.16 * (t * TAU).sin(),
            1.0,
            1.0,
        ),
        // Slow to start, and then nothing will stop it.
        Kind::Rook => (
            t * t,
            0.0,
            -0.14 * wave * way,
            1.0 + 0.1 * wave,
            1.0 - 0.08 * wave,
        ),
        // Glides, leaning over.
        Kind::Bishop => (ease(t), 3.0, 0.34 * wave * -way, 1.0, 1.05),
        // Up, over and down.
        Kind::Knight => (
            ease(t),
            66.0 * wave,
            0.3 * (0.5 - t) * -way,
            1.0,
            1.0 + 0.1 * wave,
        ),
        // Sweeps round as she goes.
        Kind::Queen => (ease(t), 6.0 * wave, 0.0, (t * TAU).cos(), 1.0),
        // Three pompous little steps.
        Kind::King => (
            t,
            5.0 * (t * 3.0 * PI).sin().abs(),
            0.13 * (t * 3.0 * PI).sin(),
            1.0,
            1.0,
        ),
    };
    let at = slide.from.lerp(home, along) - vec2(0.0, lift);
    // Edge on, she is thin but never gone.
    let wide = if wide.abs() < 0.45 {
        0.45 * wide.signum()
    } else {
        wide
    };
    Place::new(at).scaled(size * wide, size * tall).turned(lean)
}
