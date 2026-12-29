//! What arrives, row by row. Food comes in small figures that ask for a choice: a carrot
//! between two chocolates, or a broccoli with ice cream close behind it.
//!
//! One place in every row is kept free of treats, and it moves at most one place from a
//! row to the next, so there is always a way through.

use std::collections::VecDeque;

use super::LANE;
use super::course::Course;
use super::food::Kind;
use super::skill::Skill;
use crate::shared::random::Random;

/// Places across the table.
const PLACES: usize = 6;

/// Seconds between lunchboxes.
const BOX_TIME: f32 = 15.0;

/// Seconds of rest between courses.
const REST: f32 = 1.5;

fn place(at: usize) -> f32 {
    let width = (LANE.1 - LANE.0) / PLACES as f32;
    LANE.0 + width * (at as f32 + 0.5)
}

/// Food side by side, each as its place across and its kind.
type Row = Vec<(usize, Kind)>;

#[derive(Debug, Clone, PartialEq)]
pub enum Arrival {
    Food {
        kind: Kind,
        x: f32,
        /// The ends of a doughnut's roll.
        roll: Option<(f32, f32)>,
    },
    Lunchbox {
        x: f32,
    },
}

#[derive(Debug, Clone)]
pub struct Waves {
    random: Random,
    rows: VecDeque<Row>,
    /// The place kept free of treats.
    free: usize,
    until_row: f32,
    until_box: f32,
    figures: u32,
}

impl Waves {
    pub fn new(seed: u64) -> Self {
        Self {
            random: Random::new(seed ^ 0x000C_1EA4_B17E),
            rows: VecDeque::new(),
            free: 2,
            until_row: 0.0,
            until_box: BOX_TIME * 0.8,
            figures: 0,
        }
    }

    /// Opens a course by showing its newcomer alone.
    pub fn begin(&mut self, course: Course) {
        self.rows.clear();
        self.figures = 0;
        if course == Course::Breakfast {
            let free = self.free;
            self.rows.extend([
                vec![(free, Kind::Carrot)],
                vec![(free + 1, Kind::Chocolate)],
                vec![(free, Kind::Broccoli)],
                vec![(free + 1, Kind::IceCream), (free - 1, Kind::Carrot)],
            ]);
        } else {
            self.until_row += REST;
        }
        if let Some(kind) = course.newcomer() {
            let at = self.place_for(kind);
            self.rows.push_back(vec![(at, kind)]);
        }
    }

    /// Sends what is due, if anything. An empty plate has nothing to bank, so while it is
    /// `hungry` the lunchbox waits.
    pub fn step(&mut self, dt: f32, skill: &Skill, course: Course, hungry: bool) -> Vec<Arrival> {
        self.until_row -= dt;
        self.until_box -= dt;
        if self.until_row > 0.0 {
            return Vec::new();
        }
        self.until_row += skill.gap;

        if self.until_box <= 0.0 && !hungry {
            self.until_box = BOX_TIME;
            self.wander();
            return vec![Arrival::Lunchbox {
                x: place(self.free),
            }];
        }

        if self.rows.is_empty() {
            self.compose(skill, course);
        }
        let row = self.rows.pop_front().unwrap_or_default();
        row.into_iter()
            .map(|(at, kind)| Arrival::Food {
                kind,
                x: place(at),
                roll: (kind == Kind::Doughnut).then(|| self.roll()),
            })
            .collect()
    }

    /// Moves the free place by one, or not at all.
    fn wander(&mut self) {
        let step = self.random.unit();
        if step < 0.4 {
            self.free = self.free.saturating_sub(1);
        } else if step > 0.6 {
            self.free = (self.free + 1).min(PLACES - 1);
        }
    }

    /// A place next to the free one, inwards when the free one is at the edge.
    fn beside(&mut self) -> usize {
        if self.free == 0 || (self.free < PLACES - 1 && self.random.unit() < 0.5) {
            self.free + 1
        } else {
            self.free - 1
        }
    }

    fn place_for(&mut self, kind: Kind) -> usize {
        if kind.is_treat() {
            self.beside()
        } else {
            self.free
        }
    }

    /// A doughnut rolls over the wider side of the table, clear of the free place.
    fn roll(&self) -> (f32, f32) {
        let free = place(self.free);
        if self.free < PLACES / 2 {
            (free + 120.0, LANE.1 - 40.0)
        } else {
            (LANE.0 + 40.0, free - 120.0)
        }
    }

    fn vegetable(&mut self) -> Kind {
        if self.random.unit() < 0.5 {
            Kind::Broccoli
        } else {
            Kind::Carrot
        }
    }

    fn treat(&mut self, course: Course) -> Kind {
        if course as u8 > Course::Party as u8 && self.random.unit() < 0.14 {
            Kind::Jelly
        } else if self.random.unit() < 0.5 {
            Kind::Chocolate
        } else {
            Kind::IceCream
        }
    }

    fn compose(&mut self, skill: &Skill, course: Course) {
        self.figures += 1;
        let guest = match course.newcomer() {
            // A course serves its newcomer often, and later courses now and then.
            Some(kind) if self.figures.is_multiple_of(3) => Some(kind),
            _ if self.figures % 5 == 4 => self.old_friend(course),
            _ => None,
        };
        if let Some(kind) = guest {
            self.wander();
            let mut row = vec![(self.place_for(kind), kind)];
            if kind.is_treat() {
                row.push((self.free, self.vegetable()));
            }
            self.send(row, skill, course);
            return;
        }

        match (self.random.unit() * 6.0) as u32 {
            0 => self.gate(skill, course),
            1 => self.cover(skill, course),
            2 => self.decoy(skill, course),
            3 => self.slalom(skill, course),
            4 => self.wall(skill, course),
            _ => self.pair(skill, course),
        }
    }

    /// Something an earlier course brought.
    fn old_friend(&mut self, course: Course) -> Option<Kind> {
        let known: Vec<Kind> = Course::ALL[..course as usize]
            .iter()
            .filter_map(|course| course.newcomer())
            .collect();
        let pick = (self.random.unit() * known.len() as f32) as usize;
        known.get(pick).copied()
    }

    /// A vegetable with a treat on each side.
    fn gate(&mut self, skill: &Skill, course: Course) {
        self.wander();
        let mut row = vec![(self.free, self.vegetable())];
        if self.free > 0 {
            row.push((self.free - 1, self.treat(course)));
        }
        row.push((self.free + 1, self.treat(course)));
        self.send(row, skill, course);
    }

    /// A treat hides a vegetable: shoot, then catch.
    fn cover(&mut self, skill: &Skill, course: Course) {
        self.wander();
        let at = self.beside();
        let treat = self.treat(course);
        self.send(vec![(at, treat)], skill, course);
        let vegetable = self.vegetable();
        self.send(vec![(at, vegetable)], skill, course);
    }

    /// A vegetable hides a treat: catch, then shoot.
    fn decoy(&mut self, skill: &Skill, course: Course) {
        self.wander();
        let at = self.beside();
        let vegetable = self.vegetable();
        self.send(vec![(at, vegetable)], skill, course);
        let treat = self.treat(course);
        self.send(vec![(at, treat)], skill, course);
    }

    /// Vegetables on a slant, with treats across from them.
    fn slalom(&mut self, skill: &Skill, course: Course) {
        let right = self.free < PLACES / 2;
        for _ in 0..3 {
            self.free = if right {
                self.free + 1
            } else {
                self.free.saturating_sub(1)
            };
            let row = vec![
                (self.free, self.vegetable()),
                (PLACES - 1 - self.free, self.treat(course)),
            ];
            self.send(row, skill, course);
        }
    }

    /// Treats almost all the way across, with a vegetable in the gap.
    fn wall(&mut self, skill: &Skill, course: Course) {
        self.wander();
        let mut row = vec![(self.free, self.vegetable())];
        for near in 1..PLACES {
            for at in [self.free.checked_sub(near), Some(self.free + near)] {
                if let Some(at) = at.filter(|at| *at < PLACES) {
                    row.push((at, self.treat(course)));
                }
            }
        }
        row.truncate(1 + skill.treats);
        self.send(row, skill, course);
    }

    /// One to catch and one to shoot.
    fn pair(&mut self, skill: &Skill, course: Course) {
        self.wander();
        let across = (self.free + 2 + (self.random.unit() * 3.0) as usize) % PLACES;
        let (near, far) = if self.random.unit() < 0.5 {
            (self.vegetable(), self.treat(course))
        } else {
            (self.treat(course), self.vegetable())
        };
        let at = self.place_for(near);
        self.send(vec![(at, near), (across, far)], skill, course);
    }

    /// Fills a row out to suit the skill, and drops whatever would close the way through.
    fn send(&mut self, mut row: Row, skill: &Skill, course: Course) {
        // Nothing sits where a doughnut may roll through it.
        let rolling = row.iter().any(|(_, kind)| *kind == Kind::Doughnut);
        for at in 0..PLACES {
            let taken = row.iter().any(|(other, _)| *other == at);
            if !taken && !rolling && self.random.unit() < skill.crowd * 0.5 {
                row.push((at, self.treat(course)));
            }
        }

        let mut treats = 0;
        let mut used = [false; PLACES];
        row.retain(|&(at, kind)| {
            if at >= PLACES || used[at] {
                return false;
            }
            if kind.is_treat() {
                if at == self.free || treats == skill.treats {
                    return false;
                }
                treats += 1;
            }
            used[at] = true;
            true
        });
        self.rows.push_back(row);
    }
}
