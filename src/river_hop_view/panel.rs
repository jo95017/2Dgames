//! The strip along the bottom: lives, the farm, the clock and the score.

use macroquad::math::{Vec2, vec2};

use super::kitten::{coat_of, token};
use super::land::FLOOR;
use super::palette::{CORAL, GOLD, MINT, NIGHT, PAPER, SKY, SOOT};
use crate::river_hop::{FARM_NAMES, FARMS, LIVES, Mishap, Phase, World};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, pressed, raised};
use crate::shared::stage::{HEIGHT, WIDTH};

const EDGE: f32 = 20.0;

pub fn strip(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    let wide = WIDTH + 2.0 * EDGE;
    ink.rect(-EDGE, FLOOR, wide, HEIGHT - FLOOR + EDGE, NIGHT);
    ink.rect(-EDGE, FLOOR, wide, 5.0, GOLD);
    ink.rect(-EDGE, FLOOR + 5.0, wide, 3.0, SOOT);

    let turn = world.home.iter().filter(|&&home| home).count();
    for life in 0..LIVES {
        let at = vec2(36.0 + 29.0 * life as f32, 697.0);
        token(ink, at, coat_of(turn), life < world.lives);
    }

    let small = Style::new(17.0, SKY).weight(0.19).spread(0.04);
    let farm = format!("{}  {} OF {FARMS}", FARM_NAMES[world.farm - 1], world.farm);
    if let (Some(left), Some(clock)) = (world.clock(), world.skill.clock) {
        letters.write(ink, &farm, vec2(640.0, 675.0), &small.centred());
        let share = left / clock;
        let (corner, size) = (vec2(440.0, 698.0), vec2(400.0, 12.0));
        ink.rect(
            corner.x - 2.5,
            corner.y - 2.5,
            size.x + 5.0,
            size.y + 5.0,
            SOOT,
        );
        let hurry = left < 10.0;
        let colour = match (hurry, (time * 5.0).sin() > 0.0) {
            (false, _) => MINT,
            (true, true) => CORAL,
            (true, false) => GOLD,
        };
        ink.rect(corner.x, corner.y, size.x * share, size.y, colour);
        ink.rect(
            corner.x,
            corner.y,
            size.x * share,
            3.5,
            mix(colour, PAPER, 0.6),
        );
    } else {
        letters.write(ink, &farm, vec2(640.0, 688.0), &small.centred());
    }

    let style = Style::new(30.0, PAPER).weight(0.19).spread(0.04).right();
    let score = world.score.to_string();
    letters.write(ink, &score, vec2(1_250.0, 681.0), &style);
    let across = letters.width(&score, &style);
    let at = vec2(1_250.0 - across - 16.0, 689.0);
    letters.write(ink, "SCORE", at, &small.right());
}

/// Words across the middle of the farm, when there is something to say.
pub fn sign(ink: &mut Ink, letters: &Lettering, world: &World) {
    let (large, small) = match world.phase {
        Phase::Arriving => (FARM_NAMES[world.farm - 1], "FIVE KITTENS TO TAKE HOME"),
        Phase::FarmDone => ("ALL HOME!", "FIVE KITTENS SAFE IN BED"),
        Phase::Trouble if world.mishap == Mishap::Late => ("TOO LATE", "TIME FOR A NAP"),
        _ => return,
    };
    let size = vec2(760.0, 132.0);
    let corner = vec2((WIDTH - size.x) / 2.0, 264.0);
    panel(ink, corner, size, NIGHT);
    let write = |ink: &mut Ink, text: &str, y: f32, size: f32, colour| {
        let style = Style::new(size, colour).weight(0.2).spread(0.03).centred();
        let at: Vec2 = vec2(WIDTH / 2.0, corner.y + y);
        raised(ink, letters, text, at, &style, pressed());
    };
    write(ink, large, 27.0, 44.0, GOLD);
    write(ink, small, 88.0, 20.0, PAPER);
}
