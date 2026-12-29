//! How the bat and the balls move, and what the balls meet.

use macroquad::math::{Vec2, vec2};

use super::super::ball::{BALL, sent};
use super::super::events::Event;
use super::super::{BAT_Y, BOTTOM, LEFT, RIGHT, TOP};
use super::{BAT_TALL, Ball, Input, NET_Y, Phase, World};

/// The furthest a ball moves before it is looked at again: well under its own radius.
const STRIDE: f32 = 4.0;

/// The bat's top speed by key, how quickly it gets there and how quickly it stops.
const KEY_SPEED: f32 = 1_150.0;
const KEY_PULL: f32 = 6_500.0;
const KEY_STOP: f32 = 18_000.0;

/// The bat's top speed after the mouse.
const MOUSE_SPEED: f32 = 4_200.0;

impl World {
    pub(super) fn move_bat(&mut self, input: &Input, dt: f32) {
        let steer = if input.steer.is_finite() {
            input.steer.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let wide = if self.wide > 0.0 { 1.45 } else { 1.0 };
        let bat = &mut self.bat;
        bat.half += (self.skill.bat * wide - bat.half) * (dt * 9.0).min(1.0);

        // A held key wins, so that a knock to the desk cannot snatch the bat away.
        if steer != 0.0 {
            bat.target = None;
        } else if let Some(x) = input.pointer.filter(|x| x.is_finite()) {
            bat.target = Some(x);
        }

        let from = bat.x;
        if let Some(target) = bat.target {
            let most = MOUSE_SPEED * dt;
            bat.x += (target - bat.x).clamp(-most, most);
            if bat.x == target {
                bat.target = None;
            }
        } else {
            let wanted = steer * KEY_SPEED;
            let slowing = wanted == 0.0 || wanted * bat.vel < 0.0;
            let most = if slowing { KEY_STOP } else { KEY_PULL } * dt;
            bat.vel += (wanted - bat.vel).clamp(-most, most);
            bat.x += bat.vel * dt;
        }

        let x = bat.x.clamp(LEFT + bat.half, RIGHT - bat.half);
        if x != bat.x {
            bat.x = x;
            bat.target = None;
        }
        bat.vel = if bat.target.is_some() || steer == 0.0 && input.pointer.is_some() {
            // The mouse leaves no glide behind it.
            0.0
        } else if x == LEFT + bat.half || x == RIGHT - bat.half {
            (x - from) / dt
        } else {
            bat.vel
        };
    }

    /// Where a ball sits on the bat.
    pub(super) fn seat(&self, off: f32) -> Vec2 {
        vec2(self.bat.x + off, BAT_Y - BALL)
    }

    pub(super) fn launch(&mut self) {
        let speed = self.ball_speed();
        let half = self.bat.half;
        for ball in &mut self.balls {
            if let Some(off) = ball.resting.take() {
                ball.vel = sent(off / half, 1.0) * speed;
                ball.quiet = 0.0;
                self.events.push(Event::Launched { at: ball.at });
            }
        }
        if self.phase == Phase::Serve {
            self.enter(Phase::Play);
        }
    }

    // --- the balls ---------------------------------------------------------------

    pub(super) fn move_balls(&mut self, bat_from: f32, dt: f32) {
        self.pace += (self.wanted_pace() - self.pace) * (dt * 6.0).min(1.0);
        let speed = self.ball_speed();
        let bend = self.bend() * dt;

        let mut balls = std::mem::take(&mut self.balls);
        for ball in &mut balls {
            if let Some(off) = ball.resting {
                let off = off.clamp(-self.bat.half, self.bat.half);
                ball.at = self.seat(off);
                continue;
            }
            ball.tire(dt);
            if bend > 0.0
                && let Some(target) = self.nearest(ball.at)
            {
                ball.lean_to(target, bend);
            }
            ball.settle(speed);
            self.fly(ball, bat_from, dt);
        }
        balls.retain(|ball| {
            let lost = ball.at.y > BOTTOM + BALL;
            if lost {
                self.events.push(Event::BallLost { at: ball.at });
            }
            !lost
        });
        self.balls = balls;
    }

    fn wanted_pace(&self) -> f32 {
        let slow = if self.slow > 0.0 { 0.66 } else { 1.0 };
        let rush = if self.rush > 0.0 { 1.22 } else { 1.0 };
        slow * rush
    }

    /// How quickly a ball bends towards the last few bricks: more, the longer they last.
    fn bend(&self) -> f32 {
        if !self.is_ending() || self.idle < self.skill.patience {
            return 0.0;
        }
        self.skill.bend * (1.0 + (self.idle - self.skill.patience) * 0.12)
    }

    fn nearest(&self, at: Vec2) -> Option<Vec2> {
        self.bricks
            .iter()
            .filter(|brick| brick.is_open())
            .map(|brick| brick.at)
            .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)))
    }

    /// Moves one ball for a step, in strides too short to pass through anything.
    fn fly(&mut self, ball: &mut Ball, bat_from: f32, dt: f32) {
        let strides = (ball.vel.length() * dt / STRIDE).ceil().max(1.0) as u32;
        for stride in 1..=strides {
            ball.at += ball.vel * dt / strides as f32;
            self.meet_edges(ball);
            self.meet_bricks(ball);

            let part = stride as f32 / strides as f32;
            let bat = bat_from + (self.bat.x - bat_from) * part;
            self.meet_bat(ball, bat);
            if ball.resting.is_some() {
                return;
            }
        }
    }

    fn meet_edges(&mut self, ball: &mut Ball) {
        let speed = ball.vel.length();
        let normal = if ball.at.x < LEFT + BALL {
            Vec2::X
        } else if ball.at.x > RIGHT - BALL {
            Vec2::NEG_X
        } else if ball.at.y < TOP + BALL {
            Vec2::Y
        } else {
            return;
        };
        ball.at.x = ball.at.x.clamp(LEFT + BALL, RIGHT - BALL);
        ball.at.y = ball.at.y.max(TOP + BALL);
        if ball.vel.dot(normal) < 0.0 {
            ball.bounce(normal, Vec2::ZERO, speed, &mut self.random);
            self.events.push(Event::EdgeHit {
                at: ball.at - normal * BALL,
            });
        }
    }

    fn meet_bricks(&mut self, ball: &mut Ball) {
        let touched = self
            .bricks
            .iter()
            .enumerate()
            .filter(|(_, brick)| brick.hits > 0 && !ball.slips_through(brick))
            .filter_map(|(i, brick)| {
                let (normal, depth) = brick.touch(ball.at, BALL, ball.vel)?;
                Some((i, normal, depth))
            })
            .max_by(|a, b| a.2.total_cmp(&b.2));
        let Some((i, normal, depth)) = touched else {
            return;
        };

        ball.at += normal * depth;
        // A moving brick may push a ball, but never out of the court.
        ball.at.x = ball.at.x.clamp(LEFT + BALL, RIGHT - BALL);
        ball.at.y = ball.at.y.max(TOP + BALL);

        let brick = &self.bricks[i];
        let (moving, open) = (brick.vel, brick.is_open());
        if (ball.vel - moving).dot(normal) >= 0.0 {
            return;
        }
        if open {
            ball.quiet = 0.0;
        }
        let speed = ball.vel.length();
        ball.bounce(normal, moving, speed, &mut self.random);
        if open {
            self.damage(i);
        } else {
            let (at, id) = (ball.at - normal * BALL, brick.id);
            self.events.push(Event::Clang { at, id });
        }
    }

    fn meet_bat(&mut self, ball: &mut Ball, bat: f32) {
        let off = ball.at.x - bat;
        let level = ball.at.y + BALL >= BAT_Y && ball.at.y < BAT_Y + BAT_TALL;
        if ball.vel.y > 0.0 && level && off.abs() <= self.bat.half + BALL * 0.8 {
            let off = off / (self.bat.half + BALL);
            ball.at.y = BAT_Y - BALL;
            self.returns += 1;
            self.run = 0;
            ball.quiet = 0.0;
            if self.magnet > 0 {
                self.magnet -= 1;
                ball.resting = Some(off * self.bat.half);
                ball.vel = Vec2::ZERO;
                self.events.push(Event::Stuck { at: ball.at });
                return;
            }
            self.quickness = (self.quickness + self.skill.rise).min(self.skill.quickest);
            ball.vel = sent(off, ball.vel.x) * ball.vel.length();
            self.events.push(Event::BatHit { at: ball.at, off });
        } else if self.net > 0 && ball.vel.y > 0.0 && ball.at.y + BALL >= NET_Y {
            self.net -= 1;
            ball.at.y = NET_Y - BALL;
            ball.quiet = 0.0;
            // Nearly straight up, so that the bat has time to get under it.
            ball.vel = sent(0.2_f32.copysign(ball.vel.x), 0.0) * ball.vel.length();
            self.events.push(Event::NetCaught { at: ball.at });
        }
    }
}
