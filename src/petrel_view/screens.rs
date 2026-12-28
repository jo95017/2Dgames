//! The title, the high scores, the pause sheet, and the two ends of a game.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::backdrop;
use super::machines::Machines;
use super::palette::{AMBER, INK, PAPER, PAPER_SHADE, Palette, RUST, WHITE_HOT};
use super::petrel::{Petrel, Pose};
use super::{LOWEST, PANEL, SCENE, View};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::storm_petrel::World;
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::random::noise;
use crate::storm_petrel::scores::Table;
use crate::storm_petrel::skill;
use crate::storm_petrel::world::{DECK_HEIGHT, SHIP_SPEED, Ship};

pub const MENU: [&str; 4] = ["FLY", "SKILL", "HIGH SCORES", "QUIT"];

const KEYS: [(&str, &str); 8] = [
    ("ARROWS / WASD", "FLY"),
    ("SPACE", "CANNON"),
    ("X / CTRL", "ROCKET"),
    ("C / SHIFT", "BOMB"),
    ("E - HOLD", "EJECT"),
    ("P / ESC", "PAUSE"),
    ("M", "MUTE"),
    ("F11", "FULL SCREEN"),
];

/// Everything the screens draw with.
pub struct Kit<'a> {
    pub letters: &'a Lettering,
    pub petrel: &'a Petrel,
    pub machines: &'a Machines,
}

/// A name being entered into the high scores.
#[derive(Debug, Clone, Copy)]
pub struct Signature {
    pub letters: [u8; 3],
    pub cursor: usize,
}

impl Kit<'_> {
    pub fn title(&self, ink: &mut Ink, time: f32, item: usize, level: u8, scores: Option<&Table>) {
        let palette = Palette::of(Stage::Caldera);
        let view = View {
            corner: vec2(Stage::Caldera.start() + 1500.0 + time * 26.0, LOWEST + 4.0),
        };
        backdrop::draw(ink, &view, &palette, time, 0.0);

        self.hero(ink, time);

        if let Some(table) = scores {
            self.table(ink, table);
        } else {
            self.name(ink);
            self.menu(ink, time, item, level);
        }
        self.keys(ink);
    }

    /// The Petrel, large, climbing across the sun on a ribbon of its own colours.
    fn hero(&self, ink: &mut Ink, time: f32) {
        let bob = vec2((time * 0.7).sin() * 7.0, (time * 1.1).sin() * 9.0);
        let at = vec2(905.0, 262.0) + bob;

        for (i, colour) in [RUST, AMBER, PAPER].into_iter().enumerate() {
            let points: Vec<Vec2> = (0..=26)
                .map(|k| {
                    let back = k as f32 * 38.0;
                    let sway = noise(700, time * 0.5 - back / 330.0) * back * 0.05;
                    let fall = back * 0.16 + (back / 100.0).powi(2) * 2.6;
                    at + vec2(-118.0 - back, 2.0 + 13.0 * i as f32 + fall + sway)
                })
                .collect();
            ink.ribbon(&points, |k| (12.5 * (1.0 - k as f32 / 34.0), colour));
        }

        let pose = Pose {
            pitch: 0.20 + 0.03 * (time * 0.9).sin(),
            roll: 0.42 + 0.10 * (time * 0.8).sin(),
            thrust: 0.72,
            ..Pose::default()
        };
        self.petrel.draw(ink, at, 3.2, &pose, time);
    }

    fn name(&self, ink: &mut Ink) {
        let shadow = Style::new(108.0, INK).weight(0.215).spread(0.02);
        let face = Style {
            colour: PAPER,
            ..shadow
        };
        for (style, off) in [(shadow, 6.0), (face, 0.0)] {
            self.letters
                .write(ink, "STORM", vec2(54.0 + off, 56.0 + off), &style);
            self.letters
                .write(ink, "PETREL", vec2(54.0 + off, 184.0 + off), &style);
        }
        let line = Style::new(17.0, INK).weight(0.2).spread(0.14);
        let width = self.letters.width("OVER THE CINDER ISLES", &line);
        ink.rect(54.0, 314.0, width + 28.0, 33.0, PAPER);
        self.letters
            .write(ink, "OVER THE CINDER ISLES", vec2(68.0, 322.0), &line);
    }

    fn menu(&self, ink: &mut Ink, time: f32, item: usize, level: u8) {
        for (i, name) in MENU.into_iter().enumerate() {
            let y = 384.0 + 53.0 * i as f32;
            let chosen = i == item;
            let nudge = if chosen {
                5.0 + 3.0 * (time * 5.0).sin()
            } else {
                0.0
            };
            let strip = [
                vec2(54.0, y),
                vec2(410.0 + nudge, y),
                vec2(396.0 + nudge, y + 43.0),
                vec2(54.0, y + 43.0),
            ];
            ink.convex(&strip, if chosen { RUST } else { INK });

            let style = Style::new(22.0, if chosen { WHITE_HOT } else { PAPER })
                .weight(0.19)
                .spread(0.05);
            self.letters.write(ink, name, vec2(74.0, y + 10.5), &style);

            if name == "SKILL" {
                let small = Style::new(14.0, style.colour).weight(0.2).right();
                let text = skill::NAMES[usize::from(level.clamp(1, 5) - 1)];
                self.letters.write(ink, text, vec2(382.0, y + 14.5), &small);
                for k in 0..5 {
                    let lit = k < level;
                    let x = 180.0 + 15.0 * f32::from(k);
                    let colour = if lit { AMBER } else { fade(PAPER, 0.25) };
                    ink.rect(x, y + 11.0, 10.0, 21.0, colour);
                }
            }
        }
    }

    /// The controls, along the bottom like a poster's small print.
    fn keys(&self, ink: &mut Ink) {
        ink.rect(-4.0, SCENE, WIDTH + 8.0, PANEL + 4.0, PAPER);
        ink.rect(-4.0, SCENE, WIDTH + 8.0, 5.0, INK);

        let key = Style::new(12.0, PAPER).weight(0.2).spread(0.04);
        let job = Style::new(14.0, INK).weight(0.19).spread(0.05);
        for (i, (cap, what)) in KEYS.into_iter().enumerate() {
            let at = vec2(
                30.0 + 311.0 * (i % 4) as f32,
                SCENE + 20.0 + 40.0 * (i / 4) as f32,
            );
            let wide = self.letters.width(cap, &key) + 20.0;
            ink.rect(at.x, at.y, wide, 28.0, INK);
            self.letters.write(ink, cap, at + vec2(10.0, 8.0), &key);
            self.letters
                .write(ink, what, at + vec2(wide + 11.0, 7.0), &job);
        }
    }

    /// A sheet of paper with a rust edge, for words that need a calm background.
    fn sheet(&self, ink: &mut Ink, corner: Vec2, size: Vec2, heading: &str) {
        ink.rect(
            corner.x + 8.0,
            corner.y + 8.0,
            size.x,
            size.y,
            fade(INK, 0.55),
        );
        ink.rect(corner.x, corner.y, size.x, size.y, PAPER);
        ink.rect(corner.x, corner.y, size.x, 58.0, INK);
        ink.rect(corner.x, corner.y + 58.0, size.x, 5.0, RUST);
        let style = Style::new(28.0, PAPER).weight(0.2).spread(0.06);
        self.letters
            .write(ink, heading, corner + vec2(28.0, 15.0), &style);
    }

    fn table(&self, ink: &mut Ink, table: &Table) {
        let corner = vec2(54.0, 52.0);
        self.sheet(ink, corner, vec2(520.0, 506.0), "HIGH SCORES");
        self.entries(ink, table, corner + vec2(28.0, 86.0), 464.0, 49.0, None);
        if table.entries.is_empty() {
            let style = Style::new(18.0, INK).weight(0.18).spread(0.05);
            self.letters.write(
                ink,
                "NOBODY HAS COME HOME YET",
                corner + vec2(28.0, 96.0),
                &style,
            );
        }
    }

    fn entries(
        &self,
        ink: &mut Ink,
        table: &Table,
        at: Vec2,
        width: f32,
        pitch: f32,
        ours: Option<usize>,
    ) {
        let size = pitch * 0.46;
        for (i, entry) in table.entries.iter().enumerate() {
            let y = at.y + pitch * i as f32;
            if ours == Some(i) {
                ink.rect(at.x - 10.0, y - size * 0.4, width + 20.0, size * 1.8, AMBER);
            }
            let style = Style::new(size, INK).weight(0.18).spread(0.04);
            let faint = Style {
                colour: mix(INK, PAPER, 0.35),
                ..style
            };
            self.letters
                .write(ink, &(i + 1).to_string(), vec2(at.x, y), &faint);
            self.letters
                .write(ink, &entry.name, vec2(at.x + size * 2.0, y), &style);
            for k in 0..entry.skill {
                let x = at.x + size * 5.4 + size * 0.5 * f32::from(k);
                ink.rect(x, y + size * 0.15, size * 0.3, size * 0.7, RUST);
            }
            self.letters.write(
                ink,
                &entry.score.to_string(),
                vec2(at.x + width, y),
                &style.right(),
            );
        }
    }

    pub fn pause(&self, ink: &mut Ink, item: usize) {
        let corner = vec2(WIDTH / 2.0 - 220.0, 150.0);
        self.sheet(ink, corner, vec2(440.0, 260.0), "PAUSED");
        for (i, name) in ["CARRY ON", "START AGAIN", "LEAVE"].into_iter().enumerate() {
            let y = corner.y + 88.0 + 52.0 * i as f32;
            let chosen = i == item;
            if chosen {
                ink.rect(corner.x + 20.0, y - 10.0, 400.0, 42.0, RUST);
            }
            let style = Style::new(21.0, if chosen { WHITE_HOT } else { INK })
                .weight(0.19)
                .spread(0.05);
            self.letters
                .write(ink, name, vec2(corner.x + 38.0, y), &style);
        }
    }

    /// Home on the deck: what was done, and what it was worth. `age` counts seconds
    /// since the screen opened, and lines appear one by one.
    pub fn debrief(&self, ink: &mut Ink, world: &World, age: f32) {
        let palette = Palette::home();
        let ship = Ship {
            x: 1_000.0 + age * SHIP_SPEED,
            vel: SHIP_SPEED,
            home: true,
        };
        let view = View {
            corner: vec2(ship.x - 940.0, LOWEST - 40.0),
        };
        backdrop::draw(ink, &view, &palette, age, 0.0);
        self.machines.draw_ship(ink, &view, &ship, age, &palette);
        let parked = Pose {
            wheels: 1.0,
            ..Pose::default()
        };
        let deck = view.place(vec2(ship.x + 40.0, DECK_HEIGHT));
        self.petrel
            .draw(ink, deck - vec2(0.0, 21.0), 1.25, &parked, age);
        near_sea(ink, &view, &palette, age);

        let corner = vec2(54.0, 40.0);
        self.sheet(ink, corner, vec2(548.0, 556.0), "MISSION COMPLETE");

        let tally = &world.tally;
        let done = [
            ("ENEMIES DESTROYED", tally.kills.to_string()),
            ("FUEL DOMES", format!("{} / 3", tally.domes)),
            (
                "RADAR MASTS",
                format!("{} / {}", tally.masts, world.masts_total),
            ),
            ("NEAR MISSES", tally.near_misses.to_string()),
            ("BEST RUN", format!("X{}", tally.best_combo)),
        ];
        let earned = tally
            .bonuses
            .iter()
            .map(|(name, points)| (*name, format!("+{points}")));
        let lines = done.into_iter().chain(earned);

        let mut y = corner.y + 84.0;
        for (i, (name, value)) in lines.enumerate() {
            if age < 0.35 + 0.16 * i as f32 {
                return;
            }
            let bonus = value.starts_with('+');
            let style = Style::new(16.0, if bonus { RUST } else { INK })
                .weight(0.19)
                .spread(0.05);
            self.letters
                .write(ink, name, vec2(corner.x + 28.0, y), &style);
            self.letters
                .write(ink, &value, vec2(corner.x + 520.0, y), &style.right());
            ink.rect(corner.x + 28.0, y + 23.0, 492.0, 1.5, PAPER_SHADE);
            y += 33.0;
        }
        self.total(ink, corner + vec2(28.0, 486.0), 492.0, world.score);
    }

    /// The end of a game that was lost.
    pub fn game_over(&self, ink: &mut Ink, world: &World, age: f32) {
        let palette = Palette::of(Stage::Storm);
        let view = View {
            corner: vec2(Stage::Storm.start() + 6_000.0 + age * 20.0, LOWEST),
        };
        backdrop::draw(ink, &view, &palette, age, 0.0);

        // A tail fin going under, which is all that is left.
        let sway = (age * 0.8).sin() * 0.05;
        let sink = 30.0 * (1.0 - (-age * 0.15).exp());
        let pose = Pose {
            pitch: -1.02 + sway,
            scorched: true,
            ..Pose::default()
        };
        self.petrel
            .draw(ink, vec2(925.0, SCENE - 82.0 + sink), 2.3, &pose, age);
        near_sea(ink, &view, &palette, age);
        backdrop::weather(ink, &view, &palette, age, 120.0);

        let corner = vec2(54.0, 96.0);
        self.sheet(ink, corner, vec2(548.0, 392.0), "NO AIRCRAFT LEFT");
        let lines = [
            ("REACHED", world.stage.name().to_owned()),
            ("DISTANCE", format!("{:.0} / 100", world.progress() * 100.0)),
            ("ENEMIES DESTROYED", world.tally.kills.to_string()),
            ("FUEL DOMES", format!("{} / 3", world.tally.domes)),
            ("PILOTS SAVED", format!("{} / 3", world.pilots)),
        ];
        for (i, (name, value)) in lines.into_iter().enumerate() {
            let y = corner.y + 90.0 + 41.0 * i as f32;
            let style = Style::new(17.0, INK).weight(0.19).spread(0.05);
            self.letters
                .write(ink, name, vec2(corner.x + 28.0, y), &style);
            self.letters
                .write(ink, &value, vec2(corner.x + 520.0, y), &style.right());
            ink.rect(corner.x + 28.0, y + 27.0, 492.0, 1.5, PAPER_SHADE);
        }
        self.total(ink, corner + vec2(28.0, 318.0), 492.0, world.score);
    }

    fn total(&self, ink: &mut Ink, at: Vec2, width: f32, score: u32) {
        ink.rect(at.x - 28.0, at.y, width + 56.0, 70.0, INK);
        let label = Style::new(20.0, AMBER).weight(0.2).spread(0.08);
        self.letters
            .write(ink, "SCORE", at + vec2(0.0, 25.0), &label);
        let number = Style::new(40.0, PAPER).weight(0.19).right();
        self.letters
            .write(ink, &score.to_string(), at + vec2(width, 15.0), &number);
    }

    /// Along the bottom of both ends: the name to sign with, or where the score came.
    pub fn sign(
        &self,
        ink: &mut Ink,
        signature: Option<&Signature>,
        place: Option<usize>,
        time: f32,
    ) {
        ink.rect(-4.0, SCENE, WIDTH + 8.0, PANEL + 4.0, PAPER);
        ink.rect(-4.0, SCENE, WIDTH + 8.0, 5.0, INK);
        let style = Style::new(18.0, INK).weight(0.19).spread(0.06);
        let y = SCENE + 45.0;

        let Some(signature) = signature else {
            let text = match place {
                Some(place) => format!("PLACE {} IN THE HIGH SCORES", place + 1),
                None => "NOT A HIGH SCORE THIS TIME".to_owned(),
            };
            self.letters.write(ink, &text, vec2(54.0, y), &style);
            self.letters
                .write(ink, "ENTER - TITLE", vec2(WIDTH - 54.0, y), &style.right());
            return;
        };

        self.letters
            .write(ink, "A HIGH SCORE. SIGN HERE", vec2(54.0, y), &style);
        for (i, letter) in signature.letters.iter().enumerate() {
            let x = 470.0 + 74.0 * i as f32;
            let chosen = i == signature.cursor;
            let paper: Color = if chosen { RUST } else { INK };
            ink.rect(x, SCENE + 20.0, 62.0, 68.0, paper);
            if chosen && time % 0.6 < 0.4 {
                ink.rect(x + 8.0, SCENE + 80.0, 46.0, 4.0, AMBER);
            }
            let style = Style::new(40.0, PAPER).weight(0.19).centred();
            let text = char::from(*letter).to_string();
            self.letters
                .write(ink, &text, vec2(x + 31.0, SCENE + 32.0), &style);
        }
        let hint = Style {
            size: 14.0,
            ..style
        }
        .right();
        self.letters.write(
            ink,
            "TYPE, OR USE THE ARROWS",
            vec2(WIDTH - 54.0, SCENE + 33.0),
            &hint,
        );
        self.letters
            .write(ink, "ENTER - DONE", vec2(WIDTH - 54.0, SCENE + 62.0), &hint);
    }
}

/// Darker water across the bottom of an end screen, in front of what floats in it.
fn near_sea(ink: &mut Ink, view: &View, palette: &Palette, time: f32) {
    let level = view.place(Vec2::ZERO).y;
    let left = -20.0;
    for (drop, colour) in [
        (0.0, mix(palette.sea_near, palette.sea_far, 0.3)),
        (18.0, mix(palette.sea_near, palette.sea_far, 0.12)),
        (40.0, palette.sea_near),
    ] {
        let tops: Vec<f32> = (0..=((WIDTH + 40.0) / 10.0) as usize)
            .map(|i| {
                let phase = (view.corner.x + i as f32 * 10.0 + time * 40.0 + drop * 7.0) / 84.0;
                level + drop + (phase * std::f32::consts::PI).sin().abs() * 7.0
            })
            .collect();
        ink.skyline(left, 10.0, &tops, |_| (HEIGHT, colour, colour));
    }
}
