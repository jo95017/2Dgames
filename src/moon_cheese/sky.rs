//! A sky that joins up at its edges.

use macroquad::math::{Vec2, vec2};

use crate::shared::stage;

pub const WIDTH: f32 = stage::WIDTH;
pub const HEIGHT: f32 = stage::HEIGHT;

/// The same place, inside the picture.
pub fn wrap(at: Vec2) -> Vec2 {
    vec2(at.x.rem_euclid(WIDTH), at.y.rem_euclid(HEIGHT))
}

/// The shortest way from one place to another, over the edges if that is nearer.
pub fn apart(from: Vec2, to: Vec2) -> Vec2 {
    let nearest = |d: f32, size: f32| d - (d / size).round() * size;
    vec2(
        nearest(to.x - from.x, WIDTH),
        nearest(to.y - from.y, HEIGHT),
    )
}

/// How near two things come within some seconds, if neither turns. `to` is the way from one to
/// the other, and `closing` how fast that changes. Returns the distance and when.
pub fn nearest(to: Vec2, closing: Vec2, within: f32) -> (f32, f32) {
    let speed = closing.length_squared();
    let when = if speed > 0.0 {
        (-to.dot(closing) / speed).clamp(0.0, within)
    } else {
        0.0
    };
    ((to + closing * when).length(), when)
}
