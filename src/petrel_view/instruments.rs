//! The panel of instruments, printed like the caption strip of a poster, and the
//! messages over the scene.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::effects::numeral;
use super::palette::{AMBER, INK, PAPER, PAPER_SHADE, Palette, RUST, TEAL, WHITE_HOT};
use super::petrel::{Petrel, Pose};
use super::{PANEL, SCENE, View};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::storm_petrel::aircraft::{
    EJECT_HOLD, FULL_BOMBS, FULL_FUEL, FULL_ROUNDS, Flight, LOW_FUEL, TOP_SPEED,
};
use crate::storm_petrel::course::{FINISH, Stage};
use crate::storm_petrel::world::{DECK_HEIGHT, LIVES, SOFT_SINK, SOFT_SLIDE};
use crate::storm_petrel::{Phase, World};

const SEEN: Color = RUST;
const HIDDEN: Color = hex(0x1f8a7d);
const TRACK: Color = hex(0xd6c19b);

pub struct Panel<'a> {
    pub letters: &'a Lettering,
    pub petrel: &'a Petrel,
    pub world: &'a World,
    pub best: u32,
    /// Seconds since a stage began, for its caption.
    pub caption: f32,
    /// Seconds since the aircraft was last hit.
    pub hit: f32,
}

impl Panel<'_> {
    pub fn draw(&self, ink: &mut Ink) {
        let struck = (1.0 - self.hit / 0.35).max(0.0);
        ink.rect(
            -4.0,
            SCENE,
            WIDTH + 8.0,
            PANEL + 4.0,
            mix(PAPER, RUST, struck * 0.55),
        );

        self.progress(ink);
        self.speed(ink, 26.0);
        self.height(ink, 196.0);
        self.gauges(ink, 372.0);
        self.weapons(ink, 624.0);
        self.airframe(ink, 806.0);
        self.score(ink);
    }

    fn label(&self, ink: &mut Ink, text: &str, x: f32, y: f32) {
        let style = Style::new(12.0, INK).weight(0.2).spread(0.06);
        self.letters.write(ink, text, vec2(x, y), &style);
    }

    fn number(&self, ink: &mut Ink, text: &str, x: f32, y: f32, colour: Color) {
        let style = Style::new(35.0, colour).weight(0.19);
        self.letters.write(ink, text, vec2(x, y), &style);
    }

    /// A strip in each stage's colours, with the aircraft's place along it.
    fn progress(&self, ink: &mut Ink) {
        let along = |x: f32| x / FINISH * WIDTH;
        for (i, stage) in Stage::ALL.into_iter().enumerate() {
            let from = along(stage.start());
            let to = Stage::ALL
                .get(i + 1)
                .map_or(WIDTH + 4.0, |next| along(next.start()));
            let sky = Palette::of(stage).sky;
            ink.rect(from, SCENE, to - from, 9.0, sky[3]);
            ink.rect(from, SCENE, 3.0, 9.0, PAPER);
        }

        let done = self.world.progress() * WIDTH;
        ink.rect(-4.0, SCENE, done + 4.0, 9.0, fade(INK, 0.55));
        ink.rect(-4.0, SCENE + 9.0, WIDTH + 8.0, 2.0, INK);
        let done = done.clamp(16.0, WIDTH - 24.0);
        let marker = [
            vec2(done + 13.0, SCENE + 4.5),
            vec2(done - 7.0, SCENE - 5.0),
            vec2(done - 7.0, SCENE + 14.0),
        ];
        ink.stroke(&marker, 5.0, INK, true);
        ink.convex(&marker, RUST);
    }

    fn speed(&self, ink: &mut Ink, x: f32) {
        let craft = &self.world.aircraft;
        self.label(ink, "SPEED", x, SCENE + 20.0);
        let fast = craft.vel.x > 500.0;
        self.number(
            ink,
            &format!("{:03.0}", craft.vel.x.max(0.0)),
            x,
            SCENE + 38.0,
            if fast { RUST } else { INK },
        );

        // The throttle lever's place, over a band that marks thrifty cruising.
        let width = 138.0;
        let y = SCENE + 85.0;
        ink.rect(x, y, width, 8.0, TRACK);
        ink.rect(x + width * 0.42, y, width * 0.2, 8.0, HIDDEN);
        ink.rect(x + width * 0.85, y, width * 0.15, 8.0, RUST);
        let lever = x + width * craft.throttle;
        ink.rect(lever - 3.5, y - 5.0, 7.0, 18.0, INK);

        // A bar that fills with speed itself, so throttle and speed can be compared.
        let share = (craft.vel.x / TOP_SPEED).clamp(0.0, 1.0);
        ink.rect(x, y - 4.0, width * share, 2.5, INK);
    }

    fn height(&self, ink: &mut Ink, x: f32) {
        self.label(ink, "HEIGHT", x, SCENE + 20.0);
        self.number(
            ink,
            &format!("{:03.0}", self.world.height()),
            x,
            SCENE + 38.0,
            INK,
        );

        let (text, colour) = if self.world.is_visible() {
            ("ON RADAR", SEEN)
        } else {
            ("HIDDEN", HIDDEN)
        };
        ink.rect(x, SCENE + 79.0, 136.0, 18.0, colour);
        let style = Style::new(10.5, PAPER).weight(0.21).spread(0.08).centred();
        self.letters
            .write(ink, text, vec2(x + 68.0, SCENE + 82.8), &style);
    }

    fn gauges(&self, ink: &mut Ink, x: f32) {
        let craft = &self.world.aircraft;
        let blink = self.world.time % 0.6 < 0.3;
        let width = 218.0;

        let low = craft.fuel < LOW_FUEL;
        let colour = if low { RUST } else { INK };
        // The notch is what getting home will burn at this throttle, so it moves with it.
        let need = self.world.fuel_home();
        let short = need > craft.fuel && self.world.phase == Phase::Flying;
        let label = if short { "FUEL - TOO FAST" } else { "FUEL" };
        self.label(ink, label, x, SCENE + 20.0);
        let amount = format!("{:.0}", craft.fuel);
        let style = Style::new(12.0, colour).weight(0.2).right();
        self.letters
            .write(ink, &amount, vec2(x + width, SCENE + 20.0), &style);
        let y = SCENE + 37.0;
        ink.rect(x, y, width, 18.0, TRACK);
        let colour = if low && blink { AMBER } else { colour };
        ink.rect(x, y, width * craft.fuel / FULL_FUEL, 18.0, colour);
        let notch = x + width * (need / FULL_FUEL).min(1.0);
        let mark = [
            vec2(notch - 6.0, y - 5.0),
            vec2(notch + 6.0, y - 5.0),
            vec2(notch, y + 5.0),
        ];
        let sign = if short { RUST } else { AMBER };
        ink.convex(&mark, sign);
        ink.rect(notch - 1.0, y, 2.0, 18.0, sign);

        if !self.world.skill.limits_weapons() {
            return;
        }
        self.label(
            ink,
            if craft.overheated { "TOO HOT" } else { "HEAT" },
            x,
            SCENE + 65.0,
        );
        let y = SCENE + 82.0;
        ink.rect(x, y, width, 12.0, TRACK);
        let hot = if craft.overheated && blink {
            AMBER
        } else {
            mix(INK, RUST, (craft.heat / 75.0).min(1.0))
        };
        ink.rect(x, y, width * craft.heat / 100.0, 12.0, hot);
    }

    fn weapons(&self, ink: &mut Ink, x: f32) {
        let craft = &self.world.aircraft;
        for (label, left, full, x) in [
            ("ROUNDS", craft.rounds, FULL_ROUNDS, x),
            ("BOMBS", craft.bombs, FULL_BOMBS, x + 94.0),
        ] {
            self.label(ink, label, x, SCENE + 20.0);
            let Some(left) = left else {
                endless(ink, vec2(x + 32.0, SCENE + 56.0));
                continue;
            };
            let colour = if left == 0 { RUST } else { INK };
            self.number(ink, &format!("{left:02}"), x, SCENE + 38.0, colour);

            let width = 70.0;
            ink.rect(x, SCENE + 85.0, width, 8.0, TRACK);
            let share = left as f32 / full as f32;
            ink.rect(x, SCENE + 85.0, width * share, 8.0, INK);
        }
    }

    /// Damage in four blocks, then the aircraft and pilots left.
    fn airframe(&self, ink: &mut Ink, x: f32) {
        let hull = self.world.aircraft.hull;
        self.label(ink, "AIRFRAME", x, SCENE + 20.0);
        for i in 0..4 {
            let share = ((hull - 25.0 * i as f32) / 25.0).clamp(0.0, 1.0);
            let x = x + 34.0 * i as f32;
            let colour = match hull {
                hull if hull > 50.0 => HIDDEN,
                hull if hull > 25.0 => hex(0xd9912b),
                _ => RUST,
            };
            ink.rect(x, SCENE + 38.0, 30.0, 35.0, TRACK);
            ink.rect(
                x,
                SCENE + 38.0 + 35.0 * (1.0 - share),
                30.0,
                35.0 * share,
                colour,
            );
        }

        let state = self.world.aircraft.damage() as usize;
        let words = ["SOUND", "SMOKING", "LOSING SPEED", "ON FIRE", "WRECKED"];
        let style = Style::new(10.5, if state > 1 { RUST } else { INK }).weight(0.2);
        self.letters
            .write(ink, words[state], vec2(x, SCENE + 83.0), &style);

        let x = x + 158.0;
        self.label(ink, "LIVES", x, SCENE + 20.0);
        for i in 0..LIVES {
            let at = vec2(x + 15.0, SCENE + 44.0 + 19.0 * i as f32);
            if i < self.world.airframes {
                self.petrel.draw(ink, at, 0.30, &Pose::default(), 0.0);
            }
            if i < self.world.pilots {
                pilot(ink, at + vec2(33.0, 0.0));
            }
        }
    }

    fn score(&self, ink: &mut Ink) {
        let world = self.world;
        let right = WIDTH - 26.0;
        let small = Style::new(12.0, INK).weight(0.2).spread(0.06).right();
        self.letters
            .write(ink, "SCORE", vec2(right, SCENE + 20.0), &small);
        let style = Style::new(35.0, INK).weight(0.19).right();
        self.letters.write(
            ink,
            &world.score.to_string(),
            vec2(right, SCENE + 38.0),
            &style,
        );
        let best = format!("BEST {}", self.best.max(world.score));
        let faint = Style {
            colour: mix(INK, PAPER, 0.35),
            ..small
        };
        self.letters
            .write(ink, &best, vec2(right, SCENE + 83.0), &faint);

        if world.combo > 1 {
            // The chip drains as the time to keep the run going passes.
            let at = vec2(1052.0, SCENE + 79.0);
            ink.rect(at.x, at.y, 66.0, 19.0, PAPER_SHADE);
            ink.rect(at.x, at.y, 66.0 * world.combo_left / 4.5, 19.0, AMBER);
            let style = Style::new(12.0, INK).weight(0.22).centred();
            let text = format!("X{} RUN", world.combo);
            self.letters.write(ink, &text, at + vec2(33.0, 3.5), &style);
        }
    }

    // --- over the scene ----------------------------------------------------------

    pub fn draw_messages(&self, ink: &mut Ink, view: &View) {
        let world = self.world;
        self.stage_caption(ink);

        let craft = &world.aircraft;
        if world.phase == Phase::Flying && craft.flight == Flight::Flying {
            self.bomb_sight(ink, view);
        }
        if craft.eject_held > 0.0 && world.phase == Phase::Flying {
            let at = view.place(craft.pos) - vec2(40.0, 58.0);
            ink.rect(at.x - 2.0, at.y - 2.0, 84.0, 12.0, INK);
            ink.rect(
                at.x,
                at.y,
                80.0 * (craft.eject_held / EJECT_HOLD).min(1.0),
                8.0,
                AMBER,
            );
        }

        self.warnings(ink);
        self.landing(ink, view);
    }

    fn warnings(&self, ink: &mut Ink) {
        let world = self.world;
        let craft = &world.aircraft;
        let blink = world.time % 0.4 < 0.26;

        match world.phase {
            Phase::Ready if !world.ship.home => {
                self.banner(ink, "HOLD UP TO LIFT OFF", INK, PAPER);
            }
            Phase::Flying if craft.flight == Flight::Falling => {
                if blink {
                    self.banner(ink, "HOLD E TO EJECT", RUST, WHITE_HOT);
                }
            }
            Phase::Flying if world.missile_coming() => {
                if blink {
                    self.banner(ink, "MISSILE - DODGE", RUST, WHITE_HOT);
                }
            }
            Phase::Flying if world.lock() > 0.05 => {
                self.banner(ink, "RADAR LOCK - GO LOW", AMBER, INK);
            }
            Phase::Flying if craft.fuel <= 0.0 => self.banner(ink, "NO FUEL", RUST, WHITE_HOT),
            Phase::Flying if craft.fuel < LOW_FUEL && blink => {
                self.banner(ink, "LOW FUEL", AMBER, INK);
            }
            Phase::Flying if !world.ship.home && world.over_deck() => {
                self.banner(ink, "RIGHT TO FLY FORWARD", INK, PAPER);
            }
            Phase::Lost { how, .. } => {
                let text = match how {
                    crate::storm_petrel::Loss::Ejected => "PILOT SAFE",
                    crate::storm_petrel::Loss::Crashed => "PILOT LOST",
                };
                self.banner(ink, text, INK, PAPER);
            }
            _ => {}
        }
    }

    /// A slanted strip of colour across the top, with a message on it.
    fn banner(&self, ink: &mut Ink, text: &str, paper: Color, colour: Color) {
        let style = Style::new(21.0, colour).weight(0.2).spread(0.05).centred();
        let half = self.letters.width(text, &style) / 2.0 + 32.0;
        let (middle, y) = (WIDTH / 2.0, 46.0);
        let strip = [
            vec2(middle - half + 12.0, y),
            vec2(middle + half + 12.0, y),
            vec2(middle + half - 12.0, y + 42.0),
            vec2(middle - half - 12.0, y + 42.0),
        ];
        ink.convex(&strip, paper);
        self.letters
            .write(ink, text, vec2(middle, y + 10.5), &style);
    }

    /// The stage's number and name, wiped in from the left and out again.
    fn stage_caption(&self, ink: &mut Ink) {
        const LASTS: f32 = 4.2;
        if self.caption > LASTS || self.world.phase == Phase::Ready {
            return;
        }

        let ease = |t: f32| 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
        let shown = ease(self.caption / 0.45) * ease((LASTS - self.caption) / 0.4);
        let x = 40.0 - 700.0 * (1.0 - shown);
        let y = 160.0;

        let stage = self.world.stage;
        let big = Style::new(54.0, PAPER).weight(0.2).spread(0.03);
        let small = Style::new(17.0, PAPER).weight(0.2).spread(0.2);
        let width = self.letters.width(stage.name(), &big);

        let sheet = [
            vec2(-60.0 - 700.0 * (1.0 - shown), y - 52.0),
            vec2(x + width + 62.0, y - 52.0),
            vec2(x + width + 26.0, y + 72.0),
            vec2(-60.0 - 700.0 * (1.0 - shown), y + 72.0),
        ];
        ink.convex(&sheet, INK);
        ink.line(
            sheet[3] + vec2(0.0, 8.0),
            sheet[2] + vec2(-2.4, 8.0),
            5.0,
            RUST,
        );

        let number = format!("STAGE {}", numeral(stage));
        self.letters.write(
            ink,
            &number,
            vec2(x, y - 32.0),
            &Style {
                colour: AMBER,
                ..small
            },
        );
        self.letters.write(ink, stage.name(), vec2(x, y), &big);
    }

    /// A cross where a bomb let go now would go off. It turns red, and brackets frame
    /// everything the bomb would damage.
    fn bomb_sight(&self, ink: &mut Ink, view: &View) {
        let world = self.world;
        let craft = &world.aircraft;
        let homeward = world.ship.home && world.ship.x - craft.pos.x < 2500.0;
        if craft.bombs == Some(0) || craft.vel.x < 120.0 || homeward {
            return;
        }

        let sight = world.bomb_sight();
        let on = !sight.hits.is_empty();
        for &i in &sight.hits {
            let enemy = &world.enemies[i];
            brackets(ink, view.place(enemy.pos), enemy.kind.half_size() + 12.0);
        }

        // From high up the ground is out of the picture, so it rides on the edge.
        let at = view.place(sight.at);
        let at = vec2(at.x, at.y.min(SCENE - 26.0));
        let (size, colour) = if on { (17.0, RUST) } else { (13.0, PAPER) };
        for (width, colour) in [(8.0, INK), (4.0, colour)] {
            ink.ring(at, size, width, colour);
            for way in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                ink.line(
                    at + way * (size - 5.0),
                    at + way * (size + 9.0),
                    width,
                    colour,
                );
            }
        }
        ink.circle(at, 3.5, colour);
    }

    /// On the way in: how fast it sinks and slides, and whether the deck will take it.
    fn landing(&self, ink: &mut Ink, view: &View) {
        let world = self.world;
        let craft = &world.aircraft;
        let gap = world.ship.x - craft.pos.x;
        if !world.ship.home || world.phase != Phase::Flying || !(-1500.0..2600.0).contains(&gap) {
            return;
        }

        if gap.abs() > 330.0 {
            let text = if gap > 0.0 {
                "SLOW TO A HOVER OVER THE DECK"
            } else {
                "WAIT FOR THE SHIP"
            };
            let style = Style::new(17.0, INK).weight(0.2).spread(0.05).centred();
            let half = self.letters.width(text, &style) / 2.0 + 24.0;
            ink.rect(WIDTH / 2.0 - half, SCENE - 48.0, half * 2.0, 33.0, PAPER);
            self.letters
                .write(ink, text, vec2(WIDTH / 2.0, SCENE - 40.0), &style);
            return;
        }

        let slide = craft.vel.x - world.ship.vel;
        let sink = -craft.vel.y;
        let deck = view.place(vec2(world.ship.x, DECK_HEIGHT));
        let at = vec2(deck.x.clamp(260.0, WIDTH - 260.0) + 130.0, deck.y - 176.0);
        for (i, (name, amount, most)) in [
            ("DRIFT", slide.abs(), SOFT_SLIDE),
            ("SINK", sink.max(0.0), SOFT_SINK),
        ]
        .into_iter()
        .enumerate()
        {
            let y = at.y + 34.0 * i as f32;
            let good = amount <= most;
            ink.rect(at.x, y, 196.0, 28.0, INK);
            let style = Style::new(13.0, PAPER).weight(0.2);
            self.letters
                .write(ink, name, vec2(at.x + 10.0, y + 7.5), &style);
            ink.rect(at.x + 78.0, y + 8.0, 108.0, 12.0, fade(PAPER, 0.25));
            let share = (amount / (most * 1.8)).min(1.0);
            ink.rect(
                at.x + 78.0,
                y + 8.0,
                108.0 * share,
                12.0,
                if good { TEAL } else { RUST },
            );
            ink.rect(at.x + 78.0 + 60.0, y + 5.0, 2.5, 18.0, AMBER);
        }
    }
}

/// The sign for a stock that never runs out, as tall as the numbers beside it.
fn endless(ink: &mut Ink, at: Vec2) {
    let loops: Vec<Vec2> = (0..40)
        .map(|i| {
            let turn = i as f32 / 40.0 * std::f32::consts::TAU;
            at + vec2(26.0 * turn.cos(), 11.0 * (turn * 2.0).sin())
        })
        .collect();
    ink.stroke(&loops, 6.5, INK, true);
}

/// Four corners round something about to be hit.
fn brackets(ink: &mut Ink, at: Vec2, half: Vec2) {
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = at + half * vec2(x, y);
        let points = [
            corner - vec2(x * 14.0, 0.0),
            corner,
            corner - vec2(0.0, y * 14.0),
        ];
        ink.stroke(&points, 7.0, INK, false);
        ink.stroke(&points, 3.5, WHITE_HOT, false);
    }
}

/// A pilot's helmet.
fn pilot(ink: &mut Ink, at: Vec2) {
    ink.circle(at, 7.0, INK);
    ink.rect(at.x + 0.5, at.y - 2.5, 7.0, 5.0, AMBER);
}

/// A thin paper frame around the scene.
pub fn frame(ink: &mut Ink) {
    let edge = 7.0;
    ink.rect(-4.0, -4.0, WIDTH + 8.0, edge + 4.0, PAPER);
    ink.rect(-4.0, 0.0, edge + 4.0, HEIGHT, PAPER);
    ink.rect(WIDTH - edge, 0.0, edge + 4.0, HEIGHT, PAPER);
}
