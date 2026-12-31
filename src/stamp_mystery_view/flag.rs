//! Flags, drawn once and kept.

use macroquad::math::Vec2;

use crate::shared::ink::{Ink, Place, Print, Shape};
use crate::stamp_mystery::flags::Flag;

/// A flag about the origin, as large as fits in `room` in its own proportions. Nepal's is not
/// a rectangle, and whatever is behind it shows.
pub fn print(flag: &Flag, room: Vec2, render_scale: f32) -> Print {
    let scale = (room / flag.size).min_element();
    let place = Place::new(-flag.size * scale / 2.0).scaled(scale, scale);
    Print::new(render_scale, |ink: &mut Ink| {
        for (colour, points) in &flag.layers {
            let points: Vec<_> = points.iter().map(|point| (point.x, point.y)).collect();
            ink.shape(&Shape::new(&points), &place, *colour);
        }
    })
}
