//! The rules of Brick Bounce. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units: 1280 across and 720 down, with y pointing down.

pub mod autopilot;
mod ball;
mod bricks;
mod events;
mod gifts;
mod skill;
mod walls;
mod world;

pub use ball::{BALL, Ball};
pub use bricks::{Brick, Kind, Motion, Shape};
pub use events::Event;
pub use gifts::{Gift, GiftKind, MAGNET_CATCHES, RUSH_TIME, SLOW_TIME, WIDE_TIME};
pub use skill::{NAMES, Skill};
pub use walls::{VAULT, WALL_NAMES, WALLS};
pub use world::{BAT_TALL, Bat, Input, NET_Y, Phase, World};

/// The edges of the court. The bottom is open.
pub const LEFT: f32 = 170.0;
pub const RIGHT: f32 = 1110.0;
pub const TOP: f32 = 44.0;
pub const BOTTOM: f32 = 720.0;

/// The top of the bat, which the ball bounces on.
pub const BAT_Y: f32 = 650.0;
