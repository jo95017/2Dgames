//! What falls from broken bricks, and what it does when the bat catches it.

use macroquad::math::{Vec2, vec2};

use super::super::ball::Ball;
use super::super::events::Event;
use super::super::gifts::{Gift, GiftKind};
use super::super::{BAT_Y, BOTTOM};
use super::{BAT_TALL, World};

const GIFT_SPEED: f32 = 150.0;
const WIDE_TIME: f32 = 16.0;
const SLOW_TIME: f32 = 11.0;
const RUSH_TIME: f32 = 12.0;
const MAGNET_CATCHES: u32 = 4;
const NET_MOST: u32 = 5;

/// The most balls in play.
const MOST_BALLS: usize = 9;

impl World {
    pub(super) fn drop_gift(&mut self, at: Vec2) {
        self.until_gift = self.until_gift.saturating_sub(1);
        if self.until_gift > 0 || self.gifts.len() > 1 {
            return;
        }
        self.until_gift = self.skill.gift_every;
        let kind = self.bag.draw(&mut self.random);
        self.gifts.push(Gift { kind, at, age: 0.0 });
        self.events.push(Event::GiftDropped { at });
    }

    pub(super) fn move_gifts(&mut self, dt: f32) {
        let (bat, reach) = (self.bat.x, self.bat.half + 20.0);
        let mut taken = Vec::new();
        self.gifts.retain_mut(|gift| {
            gift.age += dt;
            gift.at.y += GIFT_SPEED * dt;
            let caught = (gift.at.x - bat).abs() < reach
                && (BAT_Y - 18.0..BAT_Y + BAT_TALL + 18.0).contains(&gift.at.y);
            if caught {
                taken.push(gift.clone());
            }
            !caught && gift.at.y < BOTTOM + 30.0
        });
        for gift in taken {
            self.take(&gift);
        }
    }

    fn take(&mut self, gift: &Gift) {
        self.score += self.skill.points() * 2;
        self.events.push(Event::GiftTaken {
            at: gift.at,
            kind: gift.kind,
        });
        match gift.kind {
            GiftKind::Wide => self.wide = WIDE_TIME,
            GiftKind::Slow => {
                self.slow = SLOW_TIME;
                self.quickness = 1.0;
            }
            GiftKind::Rush => self.rush = RUSH_TIME,
            GiftKind::Magnet => self.magnet = MAGNET_CATCHES,
            GiftKind::Net => self.net = (self.net + 1).min(NET_MOST),
            GiftKind::Three => self.split(),
        }
    }

    /// Splits a flying ball in three, or throws two more from the bat.
    fn split(&mut self) {
        let speed = self.ball_speed();
        let flying = self.balls.iter().find(|ball| ball.resting.is_none());
        let (at, vel) = match flying {
            Some(ball) => (ball.at, ball.vel),
            None => (self.seat(0.0), vec2(0.0, -speed)),
        };
        for turn in [-0.4, 0.4] {
            if self.balls.len() < MOST_BALLS {
                let mut ball = Ball {
                    at,
                    vel: Vec2::from_angle(turn).rotate(vel),
                    resting: None,
                    quiet: 0.0,
                };
                ball.settle(speed);
                self.balls.push(ball);
            }
        }
    }
}
