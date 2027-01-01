//! Where a place on the mountain is in the picture. We look up the slope from in front, so
//! the way ahead is below the kittens, and the ground is foreshortened.

use macroquad::math::{Vec2, vec2};

use crate::shared::stage::{HEIGHT, WIDTH};
use crate::tea_tray_derby::Course;

/// Picture units to one of the mountain's, across it.
pub const ACROSS: f32 = 1.25;
/// How far the ground is tipped away from us: 1 would be seen from straight above.
pub const TILT: f32 = 0.62;
const DOWN: f32 = ACROSS * TILT;
/// Where the player's tray is, from the top of the picture.
const RIDER: f32 = 236.0;
/// How far down the course the player sees beyond the tray.
pub const AHEAD: f32 = (HEIGHT - RIDER) / DOWN;
const BEHIND: f32 = RIDER / DOWN;

#[derive(Debug, Clone, Copy)]
pub struct View {
    centre: f32,
    along: f32,
}

impl View {
    /// Depends on nothing but how far down the player is, so it glides and never jumps.
    pub fn new(course: &Course, along: f32) -> Self {
        const LOOKS: usize = 12;
        let sum: f32 = (0..LOOKS)
            .map(|k| {
                let share = (k as f32 + 0.5) / LOOKS as f32;
                course.middle(along - BEHIND + (AHEAD + BEHIND) * share)
            })
            .sum();
        Self {
            centre: sum / LOOKS as f32,
            along,
        }
    }

    pub fn at(&self, x: f32, along: f32) -> Vec2 {
        vec2(
            WIDTH / 2.0 + (x - self.centre) * ACROSS,
            RIDER + (along - self.along) * DOWN,
        )
    }

    /// The same for something in the air.
    pub fn above(&self, x: f32, along: f32, high: f32) -> Vec2 {
        self.at(x, along) - vec2(0.0, high * ACROSS)
    }

    /// The stretch of the mountain that is in the picture, from top to bottom.
    pub fn stretch(&self) -> (f32, f32) {
        (self.along - BEHIND, self.along + AHEAD)
    }

    /// Whether something that stands here, and is this tall and wide, is in the picture.
    pub fn shows(&self, x: f32, along: f32, size: f32) -> bool {
        let at = self.at(x, along);
        at.y > -14.0 && at.y < HEIGHT + size + 20.0 && (-size..WIDTH + size).contains(&at.x)
    }

    /// The size in the picture of a circle on the ground.
    pub fn flat(radius: f32) -> Vec2 {
        vec2(radius * ACROSS, radius * DOWN)
    }
}
