//! Everything there is to read, along a mossy log at the foot of the picture.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GLOW, GOLD, MOSS, NIGHT, PAPER, SOOT, STEEL, WHITE};
use super::villages::NAMES;
use crate::fairy_lights::{Phase, VILLAGES, World};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{button, pressed, raised};
use crate::shared::stage::{HEIGHT, WIDTH};

/// Top of the log.
pub const LOG: f32 = 616.0;

/// The hint button, and how big it is.
const HINT: Vec2 = vec2(1_158.0, 630.0);
const HINT_SIZE: Vec2 = vec2(104.0, 74.0);

const FUSES: u32 = 3;

pub fn on_hint(point: Vec2) -> bool {
    let off = point - HINT;
    off.cmpge(Vec2::ZERO).all() && off.cmple(HINT_SIZE).all()
}

/// The log, and the keys carved along its foot.
pub fn log(letters: &Lettering) -> Print {
    Print::new(1.5, |ink| {
        let bark = mix(NIGHT, SOOT, 0.35);
        ink.rect(-20.0, LOG, WIDTH + 40.0, HEIGHT - LOG + 20.0, bark);
        ink.rect(
            -20.0,
            LOG + 76.0,
            WIDTH + 40.0,
            60.0,
            mix(NIGHT, SOOT, 0.62),
        );
        // Moss hangs over the edge of it.
        let moss = mix(MOSS, NIGHT, 0.42);
        ink.rect(-20.0, LOG - 5.0, WIDTH + 40.0, 9.0, moss);
        for k in 0..33 {
            let x = 40.0 * k as f32;
            let drop = 5.0 + 6.0 * ((k * 7 % 5) as f32 / 4.0);
            let tuft = [
                vec2(x, LOG + 2.0),
                vec2(x + 40.0, LOG + 2.0),
                vec2(x + 27.0, LOG + 4.0 + drop),
                vec2(x + 12.0, LOG + 4.0 + drop),
            ];
            ink.convex(&tuft, moss);
        }
        ink.rect(-20.0, LOG - 5.0, WIDTH + 40.0, 2.6, mix(MOSS, GOLD, 0.25));

        const HELP: [(&str, &str); 5] = [
            ("MOUSE", "DRAG A LAMP"),
            ("ARROWS", "CHOOSE, CARRY"),
            ("SPACE", "PICK UP, PUT DOWN"),
            ("P", "PAUSE"),
            ("M", "SOUND"),
        ];
        let cap = Style::new(10.0, NIGHT).weight(0.2).light().spread(0.05);
        let job = Style::new(11.5, PAPER).weight(0.19).light().spread(0.05);
        let mut x = 162.0;
        for (key, what) in HELP {
            let wide = letters.width(key, &cap) + 14.0;
            ink.rect(x, LOG + 81.0, wide, 17.0, PAPER);
            letters.write(ink, key, vec2(x + 7.0, LOG + 84.5), &cap);
            x += wide + 8.0;
            x += letters.write(ink, what, vec2(x, LOG + 84.0), &job) + 26.0;
        }
    })
}

pub struct Gauges<'a> {
    pub letters: &'a Lettering,
    pub world: &'a World,
    pub time: f32,
}

impl Gauges<'_> {
    fn label(&self, ink: &mut Ink, text: &str, at: Vec2) {
        let style = Style::new(14.0, GOLD).weight(0.2).light().spread(0.07);
        self.letters.write(ink, text, at, &style);
    }

    fn figure(&self, ink: &mut Ink, number: u32, at: Vec2, colour: Color) {
        let style = Style::new(33.0, colour).weight(0.2).light().spread(0.03);
        raised(
            ink,
            self.letters,
            &number.to_string(),
            at,
            &style,
            pressed(),
        );
    }

    pub fn draw(&self, ink: &mut Ink, log: &Print) {
        let world = self.world;
        ink.print(log);
        let name = Style::new(21.0, WHITE).weight(0.2).light().spread(0.05);
        self.letters
            .write(ink, NAMES[world.number - 1], vec2(162.0, LOG + 15.0), &name);
        for k in 1..=VILLAGES {
            self.pip(ink, vec2(174.0 + 27.0 * (k - 1) as f32, LOG + 60.0), k);
        }
        let count = format!("{} OF {VILLAGES}", world.number);
        self.label(ink, &count, vec2(392.0, LOG + 51.0));

        self.label(ink, "SCORE", vec2(530.0, LOG + 15.0));
        self.figure(ink, world.score, vec2(530.0, LOG + 37.0), WHITE);

        let (words, count, short) = match world.moves_left() {
            Some(left) => ("MOVES LEFT", left, left <= 3),
            None => ("MOVES", world.moves, false),
        };
        self.label(ink, words, vec2(706.0, LOG + 15.0));
        let alarm = mix(CORAL, WHITE, 0.3 + 0.3 * (self.time * 6.0).sin());
        self.figure(
            ink,
            count,
            vec2(706.0, LOG + 37.0),
            if short { alarm } else { WHITE },
        );

        if world.allowed().is_some() {
            self.label(ink, "FUSES", vec2(896.0, LOG + 15.0));
            for k in 0..FUSES {
                fuse(
                    ink,
                    vec2(916.0 + 52.0 * k as f32, LOG + 54.0),
                    k < world.fuses,
                );
            }
        }
        self.hint(ink);
    }

    /// A lantern for each village: lit, being lit, or still to come.
    fn pip(&self, ink: &mut Ink, at: Vec2, village: usize) {
        let now = self.world.number;
        let done =
            village < now || village == now && matches!(self.world.phase, Phase::Lit | Phase::Won);
        if done {
            ink.circle(at, 12.0, fade(GOLD, 0.35));
        }
        let (rim, glass) = match village {
            _ if done => (WHITE, GLOW),
            _ if village == now => (WHITE, CORAL),
            _ => (mix(NIGHT, WHITE, 0.32), mix(NIGHT, SOOT, 0.3)),
        };
        ink.rect(at.x - 3.4, at.y - 12.0, 6.8, 5.0, rim);
        ink.circle(at, 8.6, rim);
        ink.circle(at, 6.0, glass);
    }

    fn hint(&self, ink: &mut Ink) {
        let world = self.world;
        let lit = world.hint.is_some();
        button(
            ink,
            HINT,
            HINT_SIZE,
            if lit { GOLD } else { hex(0x0f8f58) },
            lit,
        );
        let sunk = if lit { 4.0 } else { 0.0 };
        let paint = if lit { SOOT } else { WHITE };
        let cost = match world.skill.hint_cost * world.skill.points() {
            0 => "FREE".to_string(),
            points => format!("COSTS {points}"),
        };
        for (text, y, size) in [("H", 9.0, 27.0), ("HINT", 42.0, 12.5), (&cost, 58.0, 10.5)] {
            let style = Style::new(size, paint)
                .weight(0.21)
                .light()
                .spread(0.05)
                .centred();
            let at = HINT + vec2(HINT_SIZE.x / 2.0, y + sunk);
            self.letters.write(ink, text, at, &style);
        }
    }
}

/// A glass fuse with its wire whole, or with the wire gone and the glass black.
fn fuse(ink: &mut Ink, at: Vec2, whole: bool) {
    let metal = if whole {
        STEEL
    } else {
        mix(STEEL, NIGHT, 0.62)
    };
    let glass = if whole {
        hex(0x6cc4f0)
    } else {
        mix(NIGHT, SOOT, 0.75)
    };
    ink.rect(at.x - 11.0, at.y - 9.0, 22.0, 18.0, glass);
    if whole {
        ink.rect(at.x - 11.0, at.y - 9.0, 22.0, 5.0, WHITE);
        ink.line(at - vec2(11.0, 0.0), at + vec2(11.0, 0.0), 3.4, GOLD);
    } else {
        for way in [-1.0, 1.0] {
            let arm = vec2(8.0, 8.0 * way);
            ink.line(at - arm, at + arm, 4.0, CORAL);
        }
    }
    for x in [-20.0, 10.0] {
        ink.rect(at.x + x, at.y - 11.0, 10.0, 22.0, metal);
        ink.rect(at.x + x, at.y - 11.0, 10.0, 5.0, mix(metal, WHITE, 0.55));
    }
}
