//! How fast everyone goes, and where the player's keys and the others' minds take them.

use super::{Input, World};
use crate::playground_tag::child::Nature;
use crate::playground_tag::{CHILDREN, Event, PLAYER};

const DASH: f32 = 0.5;
pub const DASH_REST: f32 = 5.0;
const DASH_PACE: f32 = 1.7;

const TREAT_PACE: f32 = 1.45;

impl World {
    /// Whether the player is running faster than usual.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    /// How fast a child runs now, in squares a second.
    pub(super) fn pace(&self, who: usize) -> f32 {
        if who == PLAYER {
            self.player_pace()
        } else {
            self.other_pace(who)
        }
    }

    fn player_pace(&self) -> f32 {
        let help = if self.dash > 0.0 {
            DASH_PACE
        } else if self.boost > 0.0 {
            TREAT_PACE
        } else {
            1.0
        };
        self.skill.player_pace * help
    }

    fn other_pace(&self, who: usize) -> f32 {
        let skill = &self.skill;
        let child = &self.children[who];
        let base = if who == self.it {
            skill.chase_pace
        } else if child.mind.calm {
            skill.flee_pace * 0.75
        } else if self.it == PLAYER {
            // They tire, so that the player is not it for ever.
            skill.flee_pace * (1.0 - skill.tiring * self.it_time / skill.patience)
        } else {
            skill.flee_pace
        };
        let puff = if child.mind.sprint > 0.0 {
            1.45
        } else if child.mind.puffed > 0.0 {
            0.55
        } else {
            1.0
        };
        let bent = match child.nature {
            Some(Nature::Careful) => 0.96,
            Some(Nature::Dreamer) => 0.93,
            _ => 1.0,
        };
        base * puff * bent
    }

    /// Whether a child must stand and count.
    fn stands(&self, who: usize) -> bool {
        who == self.it && self.count > 0.0
    }

    pub(super) fn run_player(&mut self, input: &Input, dt: f32) {
        let way = input.want.try_normalize().filter(|_| !self.stands(PLAYER));
        if way.is_some() && input.dash && self.dash_rest <= 0.0 {
            self.dash = DASH;
            self.dash_rest = DASH_REST;
            self.events.push(Event::Dash);
        }
        let distance = self.pace(PLAYER) * dt;
        self.children[PLAYER].run(&self.yard, way, distance);
    }

    pub(super) fn run_others(&mut self, dt: f32) {
        for who in 1..CHILDREN {
            if self.stands(who) {
                self.children[who].heading = None;
                continue;
            }
            let distance = self.pace(who) * dt;
            let mut child = self.children[who].clone();
            let mut random = self.random.clone();
            let scene = self.scene();
            let way = scene.decide(who, &mut child, &mut random);
            child.run(scene.yard, way, distance);
            self.children[who] = child;
            self.random = random;
        }
    }
}
