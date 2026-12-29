//! The title, the two endings and the desktop icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::cavern;
use super::crown;
use super::gems::{Gems, Pose, sparkle};
use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, IVORY, NIGHT, THEME, WHITE, tint};
use super::panels::{plate, rays};
use super::words;
use crate::gem_drop::World;
use crate::gem_drop::board::{Colour, Kind, Line};
use crate::gem_drop::levels::LEVELS;
use crate::shared::ink::{Ink, hex};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{hash, smoothstep};
use crate::shared::screens::Sheets;

/// Seconds for a gem to fall past the title.
const PASS: f32 = 9.0;

pub fn title(ink: &mut Ink, letters: &Lettering, gems: &Gems, time: f32) {
    cavern::draw(ink, gems, &tint(6), time);

    let bob = 6.0 * (time * 0.9).sin();
    let at = vec2(902.0, 336.0 + bob);
    rays(ink, at + vec2(0.0, -40.0), 380.0, time);

    // Gems drift down behind the crown.
    for i in 0..14 {
        let turn = time / PASS + hash(61, i);
        let pass = turn.fract();
        let x = 500.0 + 760.0 * hash(62, i * 31 + turn as i64);
        let size = 14.0 + 13.0 * hash(63, i);
        let pose = Pose::new(vec2(x, -40.0 + 760.0 * pass), size)
            .turned(time * (0.4 + 0.5 * hash(64, i)) + i as f32);
        gems.gem(ink, Colour::ALL[i as usize % 6], &pose, time + i as f32);
    }

    crown::draw(ink, gems, at, 192.0, LEVELS.len(), time);

    specials(ink, letters, gems, time);

    name(ink, letters, "GEM", vec2(56.0, 58.0), 124.0);
    name(ink, letters, "DROP", vec2(56.0, 206.0), 124.0);
    let shine = (time * 1.1).sin().max(0.0).powi(8);
    sparkle(ink, vec2(74.0, 72.0), 46.0 * shine, WHITE);
    let shine = (time * 1.1 + 2.0).sin().max(0.0).powi(8);
    sparkle(ink, vec2(420.0, 224.0), 40.0 * shine, WHITE);
}

/// The special gems, and what each does.
fn specials(ink: &mut Ink, letters: &Lettering, gems: &Gems, time: f32) {
    let kinds = [
        (Kind::Beam(Colour::Ruby, Line::Across), "CLEARS A LINE"),
        (Kind::Burst(Colour::Emerald), "BURSTS"),
        (Kind::Prism, "CLEARS A COLOUR"),
    ];
    plate(ink, vec2(594.0, 512.0), vec2(658.0, 78.0));
    for (i, (kind, text)) in kinds.into_iter().enumerate() {
        let at = vec2([632.0, 862.0, 1026.0][i], 551.0);
        gems.draw(ink, kind, &Pose::new(at, 25.0), time, i as u32);
        let style = Style::new(14.0, IVORY).weight(0.19).spread(0.05);
        letters.write(ink, text, at + vec2(42.0, -7.0), &style);
    }
}

/// The game's name in cast gold.
fn name(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, size: f32) {
    let passes: [(Color, f32, Vec2); 4] = [
        (NIGHT, 0.32, vec2(4.0, 9.0)),
        (GOLD_DEEP, 0.29, vec2(0.0, 4.0)),
        (GOLD, 0.25, vec2(0.0, 0.0)),
        (GOLD_PALE, 0.1, vec2(-2.0, -3.0)),
    ];
    let base = Style::new(size, GOLD).weight(0.2).centred();
    let middle = at + vec2(letters.width(text, &base) / 2.0, 0.0);
    for (colour, weight, off) in passes {
        words::layer(ink, letters, text, middle + off, &base, (colour, weight));
    }
}

pub fn end(ink: &mut Ink, letters: &Lettering, gems: &Gems, world: &World, age: f32) {
    let won = world.is_won();
    cavern::draw(ink, gems, &tint(if won { 6 } else { world.level }), age);

    let jewels = if won { LEVELS.len() } else { world.level };
    // They are set one at a time.
    let shown = ((age - 0.4).max(0.0) / 0.22) as usize;
    let at = vec2(640.0, 330.0);
    if won {
        rays(ink, at - vec2(0.0, 30.0), 340.0, age);
        for i in 0..18 {
            let pass = (age / 4.0 + hash(71, i)).fract();
            let x = 120.0 + 1040.0 * hash(72, i);
            let pose = Pose::new(vec2(x, -30.0 + 700.0 * pass), 13.0 + 9.0 * hash(73, i))
                .turned(age + i as f32);
            gems.gem(ink, Colour::ALL[i as usize % 6], &pose, age + i as f32);
        }
    }
    crown::draw(ink, gems, at, 138.0, jewels.min(shown), age);

    let text = if won {
        "THE CROWN IS WHOLE!"
    } else {
        "A GOOD START"
    };
    let over = Style::new(52.0, GOLD_PALE).weight(0.19).centred();
    words::edged(ink, letters, text, vec2(640.0, 48.0), &over);
    let small = Style::new(20.0, IVORY).weight(0.19).centred();
    let line = match (won, jewels) {
        (true, _) => "EVERY JEWEL IS BACK IN ITS PLACE".to_owned(),
        (_, 0) => "THE CROWN WILL WAIT FOR YOU".to_owned(),
        (_, 1) => "ONE JEWEL FOUND. THE REST WILL WAIT FOR YOU".to_owned(),
        (_, count) => format!("{count} JEWELS FOUND. THE REST WILL WAIT FOR YOU"),
    };
    words::edged(ink, letters, &line, vec2(640.0, 124.0), &small);

    let sheets = Sheets {
        letters,
        theme: THEME,
    };
    let counted = (world.score as f32 * smoothstep(0.3, 1.6, age)) as u32;
    let score = if age > 1.6 { world.score } else { counted };
    let corner = vec2(440.0, 496.0);
    ink.rect(corner.x - 32.0, corner.y - 4.0, 464.0, 78.0, GOLD_DARK);
    sheets.total(ink, corner, 400.0, score);
}

pub fn icon(ink: &mut Ink, gems: &Gems) {
    let back: [Vec2; 4] = [
        vec2(270.0, -10.0),
        vec2(1010.0, -10.0),
        vec2(1010.0, 730.0),
        vec2(270.0, 730.0),
    ];
    ink.convex_blend(&back, (0.0, hex(0x7a3cc0)), (720.0, hex(0x241048)));
    rays(ink, vec2(640.0, 350.0), 620.0, 0.4);
    let small = [
        (Colour::Emerald, 420.0, 190.0, -0.3),
        (Colour::Sapphire, 860.0, 186.0, 0.3),
        (Colour::Topaz, 424.0, 556.0, -0.25),
        (Colour::Amethyst, 862.0, 552.0, 0.2),
    ];
    for (colour, x, y, turn) in small {
        gems.gem(ink, colour, &Pose::new(vec2(x, y), 128.0).turned(turn), 0.0);
    }
    let pose = Pose::new(vec2(640.0, 372.0), 214.0);
    gems.gem(ink, Colour::Ruby, &pose, 0.6);
    sparkle(ink, vec2(560.0, 264.0), 120.0, WHITE);
}
