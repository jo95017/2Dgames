//! The board along the top, the message under it, and the cards between playtimes.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::{Color, WHITE};

use super::effects::shadowed;
use super::ground;
use super::palette::{
    BOARD, BOARD_DEEP, CREAM, IT, LINE, MARBLES, SAFE, STAR, WOOD, WOOD_DARK, YOU, look,
};
use super::{Message, TOP, star};
use crate::playground_tag::names::Names;
use crate::playground_tag::world::{DASH_REST, Outcome, READY, REST, ROUNDS, TREAT};
use crate::playground_tag::{PLAYER, Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::WIDTH;

/// Width of the red strip that says who is it. The longest name must fit.
pub const WHO_IS_IT: f32 = 330.0;

pub fn board(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names, time: f32) {
    ink.rect(-4.0, -4.0, WIDTH + 8.0, TOP + 4.0, WOOD_DARK);
    ink.rect(-4.0, -4.0, WIDTH + 8.0, TOP, WOOD);
    ink.rect(6.0, 5.0, WIDTH - 12.0, TOP - 16.0, BOARD_DEEP);
    ink.rect(8.0, 8.0, WIDTH - 16.0, TOP - 21.0, BOARD);

    let words = Style::new(24.0, CREAM).weight(0.19).spread(0.04);
    let small = Style::new(13.0, mix(CREAM, BOARD, 0.25))
        .weight(0.2)
        .spread(0.06);

    for i in 0..world.skill.stars {
        let at = vec2(32.0 + 32.0 * f32::from(i), 32.0);
        if i < world.stars {
            star(ink, at, 17.5, 0.0, LINE);
            star(ink, at, 14.0, 0.0, STAR);
        } else {
            star(ink, at, 13.0, 0.0, BOARD_DEEP);
        }
    }

    let at = vec2(242.0, 32.0);
    let (deep, light) = MARBLES[0];
    ink.circle(at, 13.5, LINE);
    ink.circle(at, 11.5, deep);
    ink.ellipse(at + vec2(1.0, 3.0), vec2(7.0, 5.0), mix(deep, light, 0.5));
    ink.circle(at + vec2(-4.0, -4.0), 3.4, WHITE);
    let got = world.skill.marbles - world.marbles.len();
    let count = format!("{got}/{}", world.skill.marbles);
    letters.write(ink, &count, vec2(266.0, 20.0), &words);

    // The same gauge shows a treat's speed while that lasts.
    let (label, share, colour) = if world.boost > 0.0 {
        ("FAST!", world.boost / TREAT, hex(0xff8fb5))
    } else {
        ("DASH", 1.0 - world.dash_rest / DASH_REST, SAFE)
    };
    letters.write(ink, label, vec2(392.0, 15.0), &small);
    ink.rect(390.0, 34.0, 108.0, 15.0, BOARD_DEEP);
    let full = share >= 1.0;
    let colour = if full || world.boost > 0.0 {
        colour
    } else {
        mix(colour, BOARD, 0.55)
    };
    ink.rect(392.0, 36.0, 104.0 * share.clamp(0.0, 1.0), 11.0, colour);

    clock(ink, letters, world, time);
    who_is_it(ink, letters, world, names);

    let score = world.score.to_string();
    letters.write(ink, &score, vec2(WIDTH - 26.0, 20.0), &words.right());
}

fn clock(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    let seconds = world.clock.ceil() as u32;
    let late = world.clock < 10.0 && world.phase == Phase::Playing;
    let swell = if late {
        1.0 + 0.12 * (time * 9.0).sin().abs()
    } else {
        1.0
    };
    let face = vec2(566.0, 31.0);
    ink.circle(face, 21.0, LINE);
    ink.circle(face, 18.5, CREAM);
    let gone = 1.0 - world.clock / world.skill.clock;
    let hand = Vec2::from_angle((gone - 0.25) * std::f32::consts::TAU);
    let mut slice = vec![face];
    slice.extend((0..=16).map(|i| {
        let turn = (gone * i as f32 / 16.0 - 0.25) * std::f32::consts::TAU;
        face + Vec2::from_angle(turn) * 15.0
    }));
    for pair in slice[1..].windows(2) {
        ink.convex(&[face, pair[0], pair[1]], hex(0xffb39c));
    }
    ink.line(face, face + hand * 14.0, 3.5, LINE);
    ink.circle(face, 3.0, LINE);

    let text = format!("{}:{:02}", seconds / 60, seconds % 60);
    let size = 30.0 * swell;
    let style = Style::new(size, if late { hex(0xff8a70) } else { CREAM })
        .weight(0.2)
        .spread(0.04);
    letters.write(ink, &text, vec2(598.0, 32.0 - size / 2.0), &style);
}

fn who_is_it(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names) {
    let mine = world.it == PLAYER;
    let text = if mine {
        "YOU ARE IT".to_owned()
    } else {
        format!("{} IS IT", names.of(world.it))
    };
    let corner = vec2(732.0, 12.0);
    ink.rect(corner.x - 2.0, corner.y - 2.0, WHO_IS_IT + 4.0, 42.0, LINE);
    ink.rect(corner.x, corner.y, WHO_IS_IT, 38.0, IT);
    let style = Style::new(21.0, WHITE).weight(0.21).spread(0.05).centred();
    let high = if mine { 5.0 } else { 9.0 };
    letters.write(ink, &text, corner + vec2(WHO_IS_IT / 2.0, high), &style);
    if mine {
        // How long before a star goes.
        let left = 1.0 - world.it_time / world.skill.patience;
        ink.rect(
            corner.x + 10.0,
            corner.y + 29.0,
            WHO_IS_IT - 20.0,
            6.0,
            hex(0x9c1420),
        );
        ink.rect(
            corner.x + 10.0,
            corner.y + 29.0,
            (WHO_IS_IT - 20.0) * left,
            6.0,
            YOU,
        );
    }
}

/// A line of big words over the top hedge, clear of the paths.
pub fn message(ink: &mut Ink, letters: &Lettering, message: &Message) {
    let pop = 1.0 + 0.35 * (1.0 - message.age * 6.0).max(0.0);
    let size = 29.0 * pop;
    let at = vec2(WIDTH / 2.0, TOP + 21.0 - size / 2.0);
    shadowed(ink, letters, &message.text, at, size, message.colour);
}

/// A chalkboard in a wooden frame.
pub fn chalkboard(ink: &mut Ink, corner: Vec2, size: Vec2) {
    let layer = |ink: &mut Ink, grow: f32, colour: Color| {
        ink.rect(
            corner.x - grow,
            corner.y - grow,
            size.x + grow * 2.0,
            size.y + grow * 2.0,
            colour,
        );
    };
    ink.rect(
        corner.x,
        corner.y + 8.0,
        size.x + 18.0,
        size.y + 14.0,
        fade(LINE, 0.35),
    );
    layer(ink, 16.0, LINE);
    layer(ink, 13.0, WOOD);
    layer(ink, 3.0, WOOD_DARK);
    layer(ink, 0.0, BOARD);
    // Wiped chalk.
    for i in 0..3 {
        let y = corner.y + size.y * (0.3 + 0.22 * i as f32);
        let from = vec2(corner.x + 24.0 + 40.0 * i as f32, y);
        ink.line(
            from,
            from + vec2(size.x * 0.5, -14.0),
            16.0,
            fade(WHITE, 0.025),
        );
    }
}

/// Before each playtime: where it is, and who is it first.
pub fn opening(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names) {
    let age = world.phase_time;
    // It drops in, and is pulled up again.
    let gone = (1.0 - age * 4.0).max(0.0) + ((age - READY + 0.25) * 4.0).max(0.0);
    let corner = vec2(330.0, 118.0 - 560.0 * gone * gone);
    let size = vec2(620.0, 290.0);
    chalkboard(ink, corner, size);

    let middle = corner.x + size.x / 2.0;
    let chalk = Style::new(17.0, mix(CREAM, BOARD, 0.25))
        .weight(0.17)
        .spread(0.1)
        .centred();
    let title = Style::new(42.0, YOU).weight(0.18).spread(0.04).centred();
    let line = Style::new(23.0, CREAM).weight(0.18).spread(0.06).centred();

    let which = format!("PLAYTIME {} OF {ROUNDS}", world.round + 1);
    letters.write(ink, &which, vec2(middle, corner.y + 26.0), &chalk);
    letters.write(
        ink,
        look(world.round).name,
        vec2(middle, corner.y + 62.0),
        &title,
    );

    let mine = world.it == PLAYER;
    let first = if mine {
        "YOUR TURN TO BE IT!".to_owned()
    } else {
        format!("{} IS IT!", names.of(world.it))
    };
    ink.rect(corner.x + 60.0, corner.y + 134.0, size.x - 120.0, 52.0, IT);
    let bold = Style::new(27.0, WHITE).weight(0.2).spread(0.06).centred();
    letters.write(ink, &first, vec2(middle, corner.y + 146.5), &bold);

    let advice = if mine {
        "CATCH SOMEONE!"
    } else {
        "RUN AWAY, AND PICK UP MARBLES"
    };
    letters.write(ink, advice, vec2(middle, corner.y + 218.0), &line);
    if world.round == 0 {
        ground::lolly(ink, corner + vec2(size.x - 56.0, 80.0), 1.7);
    }
}

/// After the bell: how it went, and the stars there are now.
pub fn closing(ink: &mut Ink, letters: &Lettering, world: &World, outcome: Outcome) {
    let age = world.phase_time;
    let gone = (1.0 - age * 4.0).max(0.0) + ((age - REST + 0.25) * 4.0).max(0.0);
    let corner = vec2(330.0, 130.0 - 560.0 * gone * gone);
    let size = vec2(620.0, 236.0);
    chalkboard(ink, corner, size);

    let (heading, line, colour) = match outcome {
        Outcome::AllMarbles => ("ALL THE MARBLES!", "WHAT A CATCH", YOU),
        Outcome::Free => ("DING DING!", "YOU GOT AWAY", YOU),
        Outcome::Caught => ("DING DING!", "OH NO, YOU WERE IT", hex(0xffa08a)),
        Outcome::OutOfStars => ("OUT OF STARS", "TIME FOR A SIT DOWN", hex(0xffa08a)),
    };
    let middle = corner.x + size.x / 2.0;
    let title = Style::new(40.0, colour).weight(0.18).spread(0.05).centred();
    let words = Style::new(23.0, CREAM).weight(0.18).spread(0.06).centred();
    letters.write(ink, heading, vec2(middle, corner.y + 34.0), &title);
    letters.write(ink, line, vec2(middle, corner.y + 98.0), &words);

    let count = world.skill.stars;
    for i in 0..count {
        let across = (f32::from(i) - f32::from(count - 1) / 2.0) * 62.0;
        let at = vec2(middle + across, corner.y + 178.0);
        let have = i < world.stars;
        // The newest star jumps.
        let newest = have && i + 1 == world.stars && outcome != Outcome::Caught;
        let swell = if newest {
            1.0 + 0.25 * (age * 7.0).sin().abs()
        } else {
            1.0
        };
        star(ink, at, 29.0 * swell, 0.0, LINE);
        star(
            ink,
            at,
            24.0 * swell,
            0.0,
            if have { STAR } else { BOARD_DEEP },
        );
    }
}
