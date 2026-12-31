//! Flags, drawn once and kept.

use macroquad::math::Vec2;

use crate::shared::ink::{Ink, Place, Print, Shape};
use crate::stamp_mystery::flags::Flag;

/// A flag about the origin, as large as fits in `room` in its own proportions. Nepal's is not
/// a rectangle, and whatever is behind it shows.
pub fn print(flag: &Flag, room: Vec2, render_scale: f32) -> Print {
    Print::new(render_scale, |ink| draw(ink, flag, Vec2::ZERO, room))
}

/// The same with its middle here, on another picture.
pub fn draw(ink: &mut Ink, flag: &Flag, middle: Vec2, room: Vec2) {
    let scale = (room / flag.size).min_element();
    // A flag's points run down from its top, and a shape's run up.
    let place = Place::new(middle - flag.size * scale / 2.0).scaled(scale, -scale);
    for (colour, points) in &flag.layers {
        let points: Vec<_> = points.iter().map(|point| (point.x, point.y)).collect();
        ink.shape(&Shape::new(&points), &place, *colour);
    }
}
