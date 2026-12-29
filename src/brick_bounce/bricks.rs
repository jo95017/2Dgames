//! One brick: its shape, what it is made of and how it moves.

use macroquad::math::{Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Glass,
    /// Cracks before it breaks.
    Tough,
    /// Goes off, and takes its neighbours with it.
    Burst,
    /// Never breaks.
    Solid,
    /// The heart of the vault.
    Core,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Box,
    /// `half.x` is the radius.
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Motion {
    Still,
    /// Back and forth about `home`, as far as `span` each way. `phase` is in turns.
    Slide {
        home: Vec2,
        span: Vec2,
        period: f32,
        phase: f32,
    },
    /// Round a circle, at `rate` radians a second.
    Orbit {
        centre: Vec2,
        radius: f32,
        rate: f32,
        angle: f32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Brick {
    /// Its number in the wall, which never changes.
    pub id: usize,
    pub at: Vec2,
    pub vel: Vec2,
    pub half: Vec2,
    pub shape: Shape,
    pub kind: Kind,
    /// Hits left, and hits when new.
    pub hits: u8,
    pub full: u8,
    /// Which of the wall's four glasses it is made of.
    pub colour: u8,
    pub motion: Motion,
    /// The ring of the vault it is locked in. 0 is free.
    pub lock: u8,
    /// Seconds until it goes off, once a neighbour has.
    pub fuse: Option<f32>,
}

impl Brick {
    pub fn new(at: Vec2, half: Vec2, colour: u8) -> Self {
        Self {
            id: 0,
            at,
            vel: Vec2::ZERO,
            half,
            shape: Shape::Box,
            kind: Kind::Glass,
            hits: 1,
            full: 1,
            colour,
            motion: Motion::Still,
            lock: 0,
            fuse: None,
        }
    }

    pub fn round(at: Vec2, radius: f32, colour: u8) -> Self {
        Self {
            shape: Shape::Round,
            ..Self::new(at, vec2(radius, radius), colour)
        }
    }

    pub fn kind(self, kind: Kind, hits: u8) -> Self {
        Self {
            kind,
            hits,
            full: hits,
            ..self
        }
    }

    /// Slides about where it is now.
    pub fn sliding(self, span: Vec2, period: f32, phase: f32) -> Self {
        let motion = Motion::Slide {
            home: self.at,
            span,
            period,
            phase,
        };
        Self { motion, ..self }.placed()
    }

    pub fn orbiting(self, centre: Vec2, radius: f32, rate: f32, angle: f32) -> Self {
        let motion = Motion::Orbit {
            centre,
            radius,
            rate,
            angle,
        };
        Self { motion, ..self }.placed()
    }

    fn placed(mut self) -> Self {
        self.at = self.place(0.0);
        self
    }

    pub fn moves(&self) -> bool {
        self.motion != Motion::Still
    }

    pub fn is_breakable(&self) -> bool {
        self.kind != Kind::Solid
    }

    /// Whether a ball can hurt it now.
    pub fn is_open(&self) -> bool {
        self.is_breakable() && self.lock == 0
    }

    fn place(&self, time: f32) -> Vec2 {
        match self.motion {
            Motion::Still => self.at,
            Motion::Slide {
                home,
                span,
                period,
                phase,
            } => home + span * ((time / period + phase) * std::f32::consts::TAU).sin(),
            Motion::Orbit {
                centre,
                radius,
                rate,
                angle,
            } => centre + Vec2::from_angle(angle + rate * time) * radius,
        }
    }

    pub fn move_to(&mut self, time: f32, dt: f32) {
        let next = self.place(time);
        self.vel = (next - self.at) / dt;
        self.at = next;
    }

    /// How a ball at `ball` touches this brick: the way out, and how far.
    pub fn touch(&self, ball: Vec2, radius: f32, vel: Vec2) -> Option<(Vec2, f32)> {
        let off = ball - self.at;
        if self.shape == Shape::Round {
            let far = off.length();
            let depth = radius + self.half.x - far;
            return (depth > 0.0).then(|| (off.normalize_or(Vec2::NEG_Y), depth));
        }

        let near = off.clamp(-self.half, self.half);
        let gap = off - near;
        if gap.length_squared() >= radius * radius {
            return None;
        }

        // A box turns the ball by one of its faces even at a corner, so that a ball
        // skimming a row of bricks is not thrown aside by the joints between them.
        let over = self.half + Vec2::splat(radius) - off.abs();
        let side = vec2(off.x.signum(), 0.0);
        let face = vec2(0.0, off.y.signum());
        let coming = vel - self.vel;
        let sideways = if gap == Vec2::ZERO {
            over.x < over.y
        } else if gap.x == 0.0 || gap.y == 0.0 {
            gap.y == 0.0
        } else if coming.dot(side) < 0.0 && coming.dot(face) < 0.0 {
            gap.x.abs() > gap.y.abs()
        } else {
            coming.dot(side) < 0.0
        };
        Some(if sideways {
            (side, over.x)
        } else {
            (face, over.y)
        })
    }
}
