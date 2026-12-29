//! Beside the court: the score, the run and the gifts at work on the left; the walls and
//! the balls left on the right. And the words across the court.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::bricks::pane;
use super::gifts::Pictures;
use super::palette::{self, NIGHT, PALE, Palette, WHITE};
use super::words::neon;
use crate::brick_bounce::{
    BAT_Y, GiftKind, LEFT, MAGNET_CATCHES, Phase, RIGHT, RUSH_TIME, SLOW_TIME, WALL_NAMES, WALLS,
    WIDE_TIME, World,
};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::{HEIGHT, WIDTH};

/// Rungs on the ladder of a run: as many as raise a brick's worth.
const RUNGS: u32 = 10;

/// The middle of each panel.
const LEFT_MIDDLE: f32 = (LEFT - 12.0) / 2.0;
const RIGHT_MIDDLE: f32 = (RIGHT + 12.0 + WIDTH) / 2.0;

pub struct Panels<'a> {
    pub letters: &'a Lettering,
    pub pictures: &'a Pictures,
    pub palette: &'a Palette,
    pub world: &'a World,
    /// The run as shown: it stays lit for a moment after the ball meets the bat.
    pub run: u32,
    pub run_glow: f32,
    /// Whether no ball has been launched at this wall yet.
    pub fresh: bool,
    pub time: f32,
}

impl Panels<'_> {
    pub fn draw(&self, ink: &mut Ink) {
        for (from, to) in [(-12.0, LEFT - 12.0), (RIGHT + 12.0, WIDTH + 12.0)] {
            let corners = [
                vec2(from, -12.0),
                vec2(to, -12.0),
                vec2(to, HEIGHT + 12.0),
                vec2(from, HEIGHT + 12.0),
            ];
            let top = mix(self.palette.top, NIGHT, 0.3);
            let low = mix(self.palette.low, self.palette.top, 0.35);
            ink.convex_blend(&corners, (0.0, top), (HEIGHT, low));
        }
        self.score(ink);
        self.ladder(ink);
        self.gifts(ink);
        self.walls(ink);
        self.balls(ink);
        self.words(ink);
    }

    fn label(&self, ink: &mut Ink, text: &str, at: Vec2) {
        let style = Style::new(14.0, mix(self.palette.neon, WHITE, 0.4))
            .weight(0.2)
            .spread(0.12)
            .centred();
        self.letters.write(ink, text, at, &style);
    }

    fn score(&self, ink: &mut Ink) {
        self.label(ink, "SCORE", vec2(LEFT_MIDDLE, 34.0));
        let text = self.world.score.to_string();
        let mut style = Style::new(32.0, WHITE).weight(0.18).centred();
        // A great score is written smaller, to fit.
        style.size *= (130.0 / self.letters.width(&text, &style)).min(1.0);
        self.letters
            .write(ink, &text, vec2(LEFT_MIDDLE, 60.0), &style);
    }

    /// A ladder that lights rung by rung as a run grows.
    fn ladder(&self, ink: &mut Ink) {
        self.label(ink, "RUN", vec2(LEFT_MIDDLE, 130.0));
        for rung in 0..RUNGS {
            let y = 388.0 - 25.0 * rung as f32;
            let half = vec2(26.0 + 2.6 * rung as f32, 9.0);
            let at = vec2(LEFT_MIDDLE, y);
            if rung < self.run {
                let t = rung as f32 / (RUNGS - 1) as f32;
                let glass = mix(self.palette.glass[1], self.palette.neon, t);
                pane(ink, at, half, glass, 0.5 * self.run_glow);
            } else {
                let corner = at - half;
                let size = half * 2.0;
                ink.rect(corner.x, corner.y, size.x, size.y, fade(NIGHT, 0.4));
            }
        }
        if self.run > 1 {
            let style = Style::new(24.0 + 6.0 * self.run_glow, WHITE)
                .weight(0.2)
                .centred();
            let text = format!("X{}", self.run);
            self.letters
                .write(ink, &text, vec2(LEFT_MIDDLE, 408.0), &style);
        }
    }

    fn gifts(&self, ink: &mut Ink) {
        let world = self.world;
        let active = [
            (GiftKind::Wide, world.wide / WIDE_TIME),
            (GiftKind::Slow, world.slow / SLOW_TIME),
            (
                GiftKind::Magnet,
                world.magnet as f32 / MAGNET_CATCHES as f32,
            ),
            (GiftKind::Rush, world.rush / RUSH_TIME),
        ];
        let shown = active.into_iter().filter(|(_, left)| *left > 0.0);
        for (i, (kind, left)) in shown.enumerate() {
            let y = 476.0 + 62.0 * i as f32;
            // A medal blinks when its gift has nearly run out.
            let low = left < 0.2 && (self.time * 5.0).sin() < 0.0;
            let size = if low { 0.8 } else { 0.95 };
            self.pictures.medal(ink, kind, vec2(44.0, y), size);
            ink.rect(76.0, y - 6.0, 66.0, 12.0, fade(NIGHT, 0.5));
            let colour = mix(palette::of_gift(kind), WHITE, 0.3);
            ink.rect(78.0, y - 4.0, 62.0 * left.min(1.0), 8.0, colour);
        }
    }

    /// The nine walls as a stack of panes, lit from the bottom as they are cleared.
    fn walls(&self, ink: &mut Ink) {
        let wall = self.world.wall;
        self.label(ink, "WALL", vec2(RIGHT_MIDDLE, 34.0));
        let style = Style::new(32.0, WHITE).weight(0.18).centred();
        let text = format!("{wall}/{WALLS}");
        self.letters
            .write(ink, &text, vec2(RIGHT_MIDDLE, 60.0), &style);

        for k in 1..=WALLS {
            let at = vec2(RIGHT_MIDDLE, 388.0 - 29.0 * (k - 1) as f32);
            let half = vec2(if k == WALLS { 46.0 } else { 38.0 }, 10.5);
            let glass = palette::of_wall(k).glass[1];
            let cleared = k < wall || self.world.phase == Phase::Won;
            if cleared {
                pane(ink, at, half, glass, 0.0);
            } else {
                let corner = at - half;
                let size = half * 2.0;
                ink.rect(corner.x, corner.y, size.x, size.y, fade(NIGHT, 0.4));
                if k == wall {
                    let throb = 0.65 + 0.35 * (self.time * 4.0).sin();
                    let outline = [
                        corner,
                        corner + vec2(size.x, 0.0),
                        corner + size,
                        corner + vec2(0.0, size.y),
                    ];
                    ink.stroke(&outline, 3.0, fade(mix(glass, WHITE, 0.4), throb), true);
                }
            }
        }
    }

    fn balls(&self, ink: &mut Ink) {
        self.label(ink, "BALLS", vec2(RIGHT_MIDDLE, 440.0));
        // The ball in play is one of them.
        for k in 0..self.world.skill.lives.max(self.world.lives) {
            let at = vec2(
                RIGHT_MIDDLE + if k % 2 == 0 { -22.0 } else { 22.0 },
                484.0 + 44.0 * (k / 2) as f32,
            );
            ink.circle(at + vec2(2.0, 4.0), 14.0, fade(NIGHT, 0.4));
            if k < self.world.lives {
                ink.circle(at, 18.0, fade(self.palette.neon, 0.2));
                ink.circle(at, 13.0, mix(self.palette.neon, WHITE, 0.55));
                ink.circle(at - vec2(2.0, 2.4), 8.6, WHITE);
            } else {
                ink.ring(at, 12.0, 2.4, fade(PALE, 0.35));
            }
        }
    }

    // --- words across the court ----------------------------------------------------

    fn words(&self, ink: &mut Ink) {
        let world = self.world;
        let since = world.phase_time;
        match world.phase {
            Phase::Serve => {
                if self.fresh && since < 2.6 {
                    let alpha = (since * 5.0).min((2.6 - since) * 3.0).clamp(0.0, 1.0);
                    self.banner(ink, WALL_NAMES[world.wall - 1], alpha);
                } else {
                    self.how_to_launch(ink, since);
                }
            }
            Phase::Cleared => {
                let alpha = (since * 6.0).min(1.0);
                self.banner(ink, "WALL CLEARED", alpha);
            }
            Phase::Won => {
                let alpha = (since * 2.0 - 1.0).clamp(0.0, 1.0);
                self.banner(ink, "THE VAULT OPENS", alpha);
            }
            Phase::Lost => self.banner(ink, "NO BALLS LEFT", (since * 3.0).min(1.0)),
            Phase::Play => {
                if world.balls.iter().any(|ball| ball.resting.is_some()) {
                    self.how_to_launch(ink, 1.0);
                }
            }
        }
    }

    fn banner(&self, ink: &mut Ink, text: &str, alpha: f32) {
        let colour = fade(self.palette.neon, alpha);
        neon(ink, self.letters, text, vec2(640.0, 508.0), 48.0, colour);
    }

    /// Pictures of the keys and the mouse, with arrows from the ball.
    fn how_to_launch(&self, ink: &mut Ink, since: f32) {
        let alpha = ((since - 0.3) * 4.0).clamp(0.0, 1.0);
        let press = (self.time * 5.0).sin().max(0.0) * 4.0;
        for ball in self.world.balls.iter().filter(|b| b.resting.is_some()) {
            for k in 0..3 {
                let climb = (self.time * 1.6 + k as f32 / 3.0) % 1.0;
                let at = vec2(ball.at.x, BAT_Y - 40.0 - 50.0 * climb);
                let faint = fade(WHITE, alpha * (1.0 - climb) * 0.9);
                let chevron = [at + vec2(-9.0, 7.0), at, at + vec2(9.0, 7.0)];
                ink.stroke(&chevron, 4.0, faint, false);
            }
        }

        let y = 512.0;
        let cap = |ink: &mut Ink, x: f32, half: f32, text: &str| {
            let corner = vec2(x - half, y + press);
            ink.rect(
                corner.x,
                y + 7.0,
                half * 2.0,
                34.0,
                fade(NIGHT, 0.7 * alpha),
            );
            ink.rect(corner.x, corner.y, half * 2.0, 34.0, fade(PALE, alpha));
            let style = Style::new(15.0, fade(NIGHT, alpha))
                .weight(0.2)
                .spread(0.06);
            self.letters
                .write(ink, text, corner + vec2(half, 9.5), &style.centred());
        };
        cap(ink, 580.0, 62.0, "SPACE");
        mouse(ink, vec2(690.0, y + 20.0), press > 1.0, alpha);
    }
}

/// A mouse, with its button lit when it is pressed.
fn mouse(ink: &mut Ink, at: Vec2, pressed: bool, alpha: f32) {
    let night: Color = fade(NIGHT, alpha);
    ink.ellipse(at, vec2(19.0, 26.0), night);
    ink.ellipse(at, vec2(16.5, 23.5), fade(PALE, alpha));
    let button = [
        vec2(-15.0, -5.0),
        vec2(-13.6, -12.0),
        vec2(-9.0, -18.8),
        vec2(-1.0, -22.6),
        vec2(-1.0, -5.0),
    ]
    .map(|corner| at + corner);
    let lit = palette::of_gift(GiftKind::Magnet);
    ink.convex(
        &button,
        if pressed {
            fade(lit, alpha)
        } else {
            fade(NIGHT, 0.35 * alpha)
        },
    );
    ink.line(at + vec2(-16.0, -4.0), at + vec2(16.0, -4.0), 2.4, night);
    ink.line(at + vec2(0.0, -23.0), at + vec2(0.0, -4.0), 2.4, night);
}
