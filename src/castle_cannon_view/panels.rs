//! The strip along the bottom: the angle, the power, the wind and what is left to fire. And
//! the words over the landscape.

use std::f32::consts::FRAC_PI_2;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::gun::{self, pumpkin};
use super::palette::{BARK, CREAM, GOLD, LEAF, ORANGE, RED, WHITE};
use super::paper::{card, cut, words};
use crate::castle_cannon::{Aim, CASTLES, LAND_NAMES, Phase, Pumpkin, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::{HEIGHT, WIDTH};

/// Top of the strip. The ground carries on behind it.
pub const STRIP: f32 = 628.0;

pub struct Panels<'a> {
    pub letters: &'a Lettering,
    pub world: &'a World,
    /// How the last shot was aimed.
    pub last: Option<Aim>,
    pub time: f32,
}

impl Panels<'_> {
    pub fn draw(&self, ink: &mut Ink) {
        ink.rect(-12.0, STRIP - 6.0, WIDTH + 24.0, 8.0, fade(BARK, 0.2));
        ink.rect(-12.0, STRIP, WIDTH + 24.0, HEIGHT - STRIP + 12.0, CREAM);
        ink.rect(-12.0, STRIP, WIDTH + 24.0, 4.0, ORANGE);

        self.angle(ink);
        self.power(ink);
        self.wind(ink);
        self.pumpkins(ink);
        self.carts(ink);
        self.heading(ink);
        self.banner(ink);
    }

    fn label(&self, ink: &mut Ink, text: &str, at: Vec2) {
        let style = Style::new(13.0, mix(BARK, CREAM, 0.25))
            .weight(0.2)
            .spread(0.1);
        self.letters.write(ink, text, at, &style);
    }

    fn number(&self, ink: &mut Ink, value: f32, at: Vec2) {
        let style = Style::new(34.0, BARK).weight(0.19);
        self.letters.write(ink, &format!("{value:.0}"), at, &style);
    }

    /// A quarter of a circle, with a needle that points as the barrel does.
    fn angle(&self, ink: &mut Ink) {
        let corner = vec2(30.0, 708.0);
        let radius = 64.0;
        let on = |degrees: f32, reach: f32| {
            let angle = degrees.to_radians();
            corner + vec2(angle.cos(), -angle.sin()) * reach
        };
        let mut slice = vec![corner];
        slice.extend((0..=18).map(|k| on(5.0 * k as f32, radius)));
        cut(ink, &slice, WHITE);

        let mut lit = vec![corner];
        lit.extend((0..=18).map(|k| on(self.world.aim.angle * k as f32 / 18.0, radius)));
        ink.convex(&lit, fade(GOLD, 0.55));
        for k in 0..=6 {
            let degrees = 15.0 * k as f32;
            let long = if k % 3 == 0 { 15.0 } else { 9.0 };
            ink.line(
                on(degrees, radius - long),
                on(degrees, radius),
                2.4,
                fade(BARK, 0.6),
            );
        }
        if let Some(last) = self.last {
            ink.line(
                on(last.angle, 20.0),
                on(last.angle, radius + 6.0),
                3.0,
                fade(RED, 0.55),
            );
        }
        let tip = on(self.world.aim.angle, radius + 4.0);
        ink.line(corner, tip, 5.0, BARK);
        ink.circle(corner, 7.0, BARK);

        self.label(ink, "ANGLE", vec2(112.0, 644.0));
        self.number(ink, self.world.aim.angle, vec2(112.0, 667.0));
    }

    fn power(&self, ink: &mut Ink) {
        const FROM: f32 = 308.0;
        const WIDE: f32 = 236.0;
        self.label(ink, "POWER", vec2(220.0, 644.0));
        self.number(ink, self.world.aim.power, vec2(220.0, 667.0));

        let place = |power: f32| FROM + WIDE * power / 100.0;
        card(
            ink,
            vec2(FROM + WIDE / 2.0, 677.0),
            vec2(WIDE / 2.0, 14.0),
            0.0,
            WHITE,
        );
        // It widens and reddens as it fills.
        for k in 0..20 {
            let upto = 5.0 * (k + 1) as f32;
            let t = k as f32 / 19.0;
            let colour = mix(GOLD, RED, t);
            let share = ((self.world.aim.power - upto) / 5.0 + 1.0).clamp(0.0, 1.0);
            let tall = 8.0 + 16.0 * t;
            ink.rect(
                place(upto - 5.0) + 1.0,
                677.0 - tall / 2.0,
                (WIDE / 20.0 - 2.0) * share,
                tall,
                colour,
            );
        }
        if let Some(last) = self.last {
            let x = place(last.power);
            ink.convex(
                &[vec2(x - 7.0, 699.0), vec2(x, 688.0), vec2(x + 7.0, 699.0)],
                fade(RED, 0.75),
            );
        }
    }

    fn wind(&self, ink: &mut Ink) {
        let wind = self.world.wind;
        self.label(ink, "WIND", vec2(588.0, 644.0));
        if wind == 0 {
            let style = Style::new(18.0, LEAF).weight(0.19);
            self.letters.write(ink, "NONE", vec2(588.0, 674.0), &style);
            return;
        }
        self.number(ink, wind.abs() as f32, vec2(588.0, 667.0));
        let way = wind.signum() as f32;
        let long = 12.0 + 7.0 * wind.abs() as f32;
        let sway = 3.0 * (self.time * 4.0).sin();
        let at = vec2(672.0 + sway, 684.0);
        let tip = at + vec2(way * (long + 16.0), 0.0);
        let neck = at.x + way * long;
        let colour = mix(LEAF, RED, wind.abs() as f32 / 5.0);
        ink.line(at - vec2(way * long, 0.0), vec2(neck, at.y), 9.0, colour);
        ink.convex(
            &[vec2(neck, at.y - 14.0), tip, vec2(neck, at.y + 14.0)],
            colour,
        );
    }

    fn pumpkins(&self, ink: &mut Ink) {
        self.label(ink, "PUMPKINS", vec2(760.0, 644.0));
        for (k, &kind) in self.world.waiting.iter().enumerate() {
            let next = k == 0 && self.world.phase == Phase::Aiming;
            let hop = if next {
                3.0 * (self.time * 6.0).sin().abs()
            } else {
                0.0
            };
            let size = if k == 0 { 15.0 } else { 11.5 };
            pumpkin(
                ink,
                vec2(776.0 + 31.0 * k as f32, 690.0 - hop),
                size,
                0.0,
                kind,
            );
        }
    }

    fn carts(&self, ink: &mut Ink) {
        self.label(ink, "SPARE CARTS", vec2(1_076.0, 644.0));
        for k in 0..self.world.carts {
            let at = vec2(1_096.0 + 47.0 * k as f32, 708.0);
            gun::cart(ink, at, 0.52, &[Pumpkin::Plain; 7], 0.0);
        }
    }

    fn heading(&self, ink: &mut Ink) {
        let castle = self.world.castle;
        let style = Style::new(20.0, WHITE).weight(0.2).spread(0.06);
        let name = format!("{castle}/{CASTLES} {}", LAND_NAMES[castle - 1]);
        words(ink, self.letters, &name, vec2(26.0, 22.0), &style, BARK);
        let style = Style::new(30.0, WHITE).weight(0.2).right();
        let score = self.world.score.to_string();
        words(
            ink,
            self.letters,
            &score,
            vec2(WIDTH - 26.0, 20.0),
            &style,
            BARK,
        );
    }

    fn banner(&self, ink: &mut Ink) {
        let world = self.world;
        let since = world.phase_time;
        let special = world.waiting.first().copied();
        let (text, clear, colour): (&str, f32, Color) = match world.phase {
            Phase::Arriving => (
                LAND_NAMES[world.castle - 1],
                (since * 4.0).min((1.6 - since) * 4.0),
                GOLD,
            ),
            Phase::Falling => ("CASTLE DOWN!", (since * 5.0).min((3.0 - since) * 3.0), GOLD),
            Phase::Restocking => (
                "ANOTHER CART!",
                (since * 4.0).min((2.2 - since) * 4.0),
                WHITE,
            ),
            Phase::Won => ("EVERY CASTLE DOWN!", since * 3.0, GOLD),
            Phase::Lost => ("NO PUMPKINS LEFT", since * 3.0, WHITE),
            Phase::Aiming if special == Some(Pumpkin::Bouncing) && since < 2.4 => {
                ("THIS ONE BOUNCES", (2.4 - since) * 3.0, WHITE)
            }
            Phase::Aiming if special == Some(Pumpkin::Splitting) && since < 2.4 => {
                ("THIS ONE SPLITS IN THREE", (2.4 - since) * 3.0, WHITE)
            }
            _ => return,
        };
        let clear = clear.clamp(0.0, 1.0);
        let style = Style::new(50.0, fade(colour, clear))
            .weight(0.2)
            .spread(0.05)
            .centred();
        words(
            ink,
            self.letters,
            text,
            vec2(640.0, 110.0),
            &style,
            fade(BARK, clear),
        );
    }
}

/// Shows where a pumpkin is while it is above the picture.
pub fn overhead(ink: &mut Ink, x: f32) {
    let x = x.clamp(20.0, WIDTH - 20.0);
    cut(
        ink,
        &[vec2(x - 14.0, 34.0), vec2(x, 10.0), vec2(x + 14.0, 34.0)],
        ORANGE,
    );
}

/// The angle a mouse pulled from `from` to `to` sets, and the power. None for too short a
/// pull to mean anything.
pub fn pulled(from: Vec2, to: Vec2) -> Option<Aim> {
    const LEAST: f32 = 24.0;
    /// Points of power for each unit of the pull.
    const GAIN: f32 = 0.4;
    let pull = from - to;
    if pull.length() < LEAST {
        return None;
    }
    let up = (-pull.y).atan2(pull.x);
    // Straight down is as good as straight up to a barrel that cannot turn round.
    let up = if up < -FRAC_PI_2 { FRAC_PI_2 } else { up };
    Some(Aim {
        angle: up.to_degrees(),
        power: pull.length() * GAIN,
    })
}
