//! What happens when things on the table reach each other: bins, food, the plate, the
//! lunchbox, the mouse and the cake.

use macroquad::math::{Vec2, vec2};

use super::{Phase, World, meets};
use crate::clean_plate::LANE;
use crate::clean_plate::course::Course;
use crate::clean_plate::events::Event;
use crate::clean_plate::food::Kind;
use crate::clean_plate::mouse::Mouse;

/// How near a bin must pass a vegetable to swallow it: less than for a treat, so that a
/// close shot is forgiven.
const WASTE: Vec2 = vec2(24.0, 24.0);

/// How far above and below its middle a bin swallows a treat.
const MOUTH: f32 = 26.0;

const BOX_REACH: Vec2 = vec2(104.0, 72.0);
const MOUSE_REACH: Vec2 = vec2(78.0, 56.0);
const MOUSE_AIM: Vec2 = vec2(38.0, 30.0);
/// Seconds between mice at the banquet.
const MOUSE_TIME: f32 = 8.0;

impl World {
    /// Counts one more good shot or catch, and pays for it.
    fn earn(&mut self, worth: u32) -> u32 {
        let before = self.times();
        self.run += 1;
        if self.times() > before {
            self.events.push(Event::RunGrew {
                times: self.times(),
            });
        }
        let points = worth * self.times();
        self.score += points;
        points
    }

    pub(super) fn meet_bins(&mut self) {
        for bin in std::mem::take(&mut self.bins) {
            if !self.bin_lands(bin.pos) {
                self.bins.push(bin);
            }
        }
    }

    /// Lets a bin swallow whatever it has reached. Returns whether it is used up.
    fn bin_lands(&mut self, at: Vec2) -> bool {
        let aim = vec2(self.skill.aim, MOUTH);
        // The cake shields what it is still throwing, so nobody wastes what they cannot see.
        let shielded = self
            .cake
            .as_ref()
            .map_or(f32::MIN, |cake| cake.pos.y + 16.0);
        let hit = self
            .foods
            .iter()
            .enumerate()
            .filter(|(_, food)| {
                if food.pos.y < shielded {
                    return false;
                }
                let reach = if food.kind.is_treat() { aim } else { WASTE };
                meets(at, food.pos, reach)
            })
            .min_by(|(_, a), (_, b)| {
                let (a, b) = (a.pos.distance(at), b.pos.distance(at));
                a.total_cmp(&b)
            })
            .map(|(i, _)| i);
        if let Some(i) = hit {
            self.swallow(i);
            return true;
        }

        if let Some(mouse) = &mut self.mouse
            && (mouse.after.is_some() || mouse.carries.is_some())
            && meets(at, mouse.pos, MOUSE_AIM)
        {
            self.scare_mouse();
            return true;
        }
        self.hit_cake(at)
    }

    fn swallow(&mut self, i: usize) {
        let food = &mut self.foods[i];
        let (at, kind) = (food.pos, food.kind);
        if !kind.is_treat() {
            self.foods.swap_remove(i);
            let run = std::mem::take(&mut self.run);
            self.events.push(Event::Wasted { at, kind, run });
            return;
        }

        food.bins = food.bins.saturating_sub(1);
        if food.bins > 0 {
            self.events.push(Event::Wobbled { at });
            return;
        }
        self.foods.swap_remove(i);
        let worth = if self.cake_is_stale() {
            0
        } else {
            kind.worth()
        };
        let points = self.earn(worth);
        self.events.push(Event::Binned { at, kind, points });
    }

    fn hit_cake(&mut self, at: Vec2) -> bool {
        let Some(cake) = self.cake.as_mut().filter(|cake| cake.is_hit_by(at)) else {
            return false;
        };
        let fell = cake.hit();
        let (left, foot) = (cake.tiers.len(), cake.pos);
        self.score += 10 * self.times();
        self.events.push(Event::CakeHit { at });

        if fell {
            self.score += 250;
            self.events.push(Event::TierDown { at: foot, left });
            if left == 0 {
                self.win();
            } else if self.waves.is_some() {
                // The tier was hiding vegetables.
                for (across, kind) in [
                    (-150.0, Kind::Carrot),
                    (0.0, Kind::Broccoli),
                    (150.0, Kind::Carrot),
                ] {
                    self.serve(kind, foot - vec2(0.0, 20.0), foot.x + across);
                }
            }
        }
        true
    }

    fn win(&mut self) {
        self.phase = Phase::Won;
        self.cake = None;
        self.foods.clear();
        self.puddles.clear();
        self.mouse = None;
        // Nothing carried to the end is wasted.
        self.score += self.pile_worth() + 500 * self.plates;
        self.events.push(Event::Won);
    }

    pub(super) fn meet_plate(&mut self) {
        let plate = self.plate.pos;
        let mut i = 0;
        while i < self.foods.len() {
            let food = &self.foods[i];
            let (at, kind) = (food.pos, food.kind);
            if kind.is_treat() {
                if self.plate.shielded == 0.0 && self.would_crack(plate, food) {
                    self.foods.swap_remove(i);
                    self.crack(at, kind);
                    if self.phase == Phase::Lost {
                        return;
                    }
                    continue;
                }
            } else if meets(plate, at, self.skill.reach) {
                self.foods.swap_remove(i);
                self.catch(at, kind);
                continue;
            }
            i += 1;
        }

        if !self.plate.pile.is_empty()
            && let Some(lunchbox) = &mut self.lunchbox
            && lunchbox.full.is_none()
            && meets(plate, lunchbox.pos, BOX_REACH)
        {
            lunchbox.full = Some(0.0);
            let at = lunchbox.pos;
            let points = self.pile_worth();
            let count = std::mem::take(&mut self.plate.pile).len();
            self.score += points;
            self.events.push(Event::Banked { at, count, points });
        }
    }

    fn catch(&mut self, at: Vec2, kind: Kind) {
        if kind == Kind::PeaPod {
            for _ in 0..3 {
                self.plate.add(Kind::Pea);
            }
        } else {
            self.plate.add(kind);
        }
        let points = self.earn(kind.worth());
        self.events.push(Event::Caught { at, kind, points });
    }

    fn crack(&mut self, at: Vec2, kind: Kind) {
        let spilt = self.plate.spill();
        self.plates = self.plates.saturating_sub(1);
        self.plate.shielded = self.skill.shield;
        self.events.push(Event::Cracked { at, kind, spilt });
        if self.plates == 0 {
            self.phase = Phase::Lost;
            self.events.push(Event::Lost);
        }
    }

    pub(super) fn run_mouse(&mut self, dt: f32) {
        let fall = self.fall_speed();
        if let Some(mouse) = &mut self.mouse {
            if let Some(serial) = mouse.run(&self.foods, fall, dt) {
                self.foods.retain(|food| food.serial != serial);
                self.events.push(Event::MouseStole { at: mouse.pos });
            }
            let at = mouse.pos;
            if mouse.carries.is_some() && meets(at, self.plate.pos, MOUSE_REACH) {
                self.scare_mouse();
            }
            return;
        }

        self.until_mouse -= dt;
        if self.course != Course::Banquet || self.phase != Phase::Serving || self.until_mouse > 0.0
        {
            return;
        }
        if let Some(food) = self.foods.iter().find(|food| Mouse::fancies(food)) {
            let mouse = Mouse::after(food);
            self.events.push(Event::MouseCame { at: mouse.pos });
            self.mouse = Some(mouse);
            self.until_mouse = MOUSE_TIME;
        }
    }

    /// Sends the mouse running, without whatever it was carrying.
    fn scare_mouse(&mut self) {
        let Some(mouse) = &mut self.mouse else {
            return;
        };
        let at = mouse.pos;
        let dropped = mouse.carries.take();
        mouse.flee();
        let points = self.earn(20);
        if let Some(kind) = dropped {
            self.put(
                kind,
                at.x.clamp(LANE.0 + 40.0, LANE.1 - 40.0),
                at.y.min(self.plate.pos.y),
            );
        }
        self.events.push(Event::MouseScared { at, points });
    }
}
