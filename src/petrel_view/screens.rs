//! The title and the two ends of a game.

use macroquad::math::{Vec2, vec2};

use super::backdrop;
use super::machines::Machines;
use super::palette::{AMBER, INK, PAPER, PAPER_SHADE, Palette, RUST, WHITE_HOT};
use super::petrel::{Petrel, Pose};
use super::{LOWEST, SCENE, View};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::noise;
use crate::shared::scores::Table;
use crate::shared::screens::{Sheets, Theme};
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::storm_petrel::World;
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::skill;
use crate::storm_petrel::world::{DECK_HEIGHT, SHIP_SPEED, Ship};

pub const MENU: [&str; 4] = ["FLY", "SKILL", "HIGH SCORES", "QUIT"];

const KEYS: [(&str, &str); 7] = [
    ("ARROWS / WASD", "FLY"),
    ("SPACE", "CANNON"),
    ("B / SHIFT", "BOMB"),
    ("E - HOLD", "EJECT"),
    ("P / ESC", "PAUSE"),
    ("M", "MUTE"),
    ("F11", "FULL SCREEN"),
];

const THEME: Theme = Theme {
    ink: INK,
    paper: PAPER,
    shade: PAPER_SHADE,
    accent: RUST,
    lit: AMBER,
    bright: WHITE_HOT,
};

/// Everything the screens draw with.
pub struct Kit<'a> {
    pub letters: &'a Lettering,
    pub petrel: &'a Petrel,
    pub machines: &'a Machines,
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
            self.sheets().table(ink, table, "NOBODY HAS COME HOME YET");
        } else {
            self.name(ink);
            self.sheets()
                .menu(ink, &MENU, &skill::NAMES, time, item, level);
        }
        self.sheets().keys(ink, &KEYS);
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
        self.sheets()
            .sheet(ink, corner, vec2(548.0, 556.0), "MISSION COMPLETE");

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
        self.sheets()
            .total(ink, corner + vec2(28.0, 486.0), 492.0, world.score);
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
        self.sheets()
            .sheet(ink, corner, vec2(548.0, 392.0), "NO AIRCRAFT LEFT");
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
        self.sheets()
            .total(ink, corner + vec2(28.0, 318.0), 492.0, world.score);
    }

    /// The parts every game's screens share, in this one's colours.
    pub fn sheets(&self) -> Sheets<'_> {
        Sheets {
            letters: self.letters,
            theme: THEME,
        }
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
