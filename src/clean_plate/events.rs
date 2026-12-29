//! Things that happened during a step, for the drawing and sound code to show.

use macroquad::math::Vec2;

use super::course::Course;
use super::food::Kind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    CourseBegan(Course),
    Fired {
        at: Vec2,
    },
    Caught {
        at: Vec2,
        kind: Kind,
        points: u32,
    },
    Binned {
        at: Vec2,
        kind: Kind,
        points: u32,
    },
    /// A bin bounced off a jelly, which needs another.
    Wobbled {
        at: Vec2,
    },
    /// A bin swallowed a vegetable.
    Wasted {
        at: Vec2,
        kind: Kind,
        /// The run it ended.
        run: u32,
    },
    /// The run of good shots and catches has raised what everything is worth.
    RunGrew {
        times: u32,
    },
    /// A treat broke the plate.
    Cracked {
        at: Vec2,
        kind: Kind,
        spilt: usize,
    },
    /// The pile swayed too far.
    Toppled {
        spilt: usize,
    },
    Banked {
        at: Vec2,
        count: usize,
        points: u32,
    },
    PodBurst {
        at: Vec2,
    },
    /// Ice cream left a puddle.
    Melted {
        at: Vec2,
    },
    Slipped,
    MouseCame {
        at: Vec2,
    },
    MouseStole {
        at: Vec2,
    },
    /// The mouse dropped what it had taken, or ran before it could take anything.
    MouseScared {
        at: Vec2,
        points: u32,
    },
    /// A whole plate replaces one that was lost.
    PlateMended,
    CakeArrived,
    CakeHit {
        at: Vec2,
    },
    TierDown {
        at: Vec2,
        left: usize,
    },
    Won,
    Lost,
}
