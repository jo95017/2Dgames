//! The bones to be found: each on a dark disc in a ring of gold petals, so that nothing else
//! looks like one.

use macroquad::math::{Vec2, vec2};

use super::carve::{JOINTS, Rig};
use super::dinosaurs::{BREEDS, Breed};
use super::figure::{Figure, Rim};
use super::paint::{GOLD, INK, Slim, flower};
use crate::museum_night::{PARTS, Part};
use crate::shared::ink::{Ink, Place, hex};

/// The most that a bone is across, and high.
const ROOM: Vec2 = vec2(46.0, 35.0);

fn figures(breed: &Breed, place: Place, part: Part) -> Vec<Figure> {
    let mut rig = Rig::new(place, false, breed.coat, breed.hot);
    rig.stout = true;
    (breed.build)(&mut rig);
    let [bones, ..] = [rig.bones];
    JOINTS
        .into_iter()
        .zip(bones)
        .filter(|(joint, figure)| joint.part() == part && !figure.is_empty())
        .map(|(_, figure)| figure)
        .collect()
}

fn pickup(ink: &mut Ink, at: Vec2, breed: &Breed, part: Part) {
    flower(ink, at, 29.0, 14, 0.1, hex(0xe85c14));
    flower(ink, at, 25.5, 14, 0.1 + 0.22, GOLD);
    ink.circle(at, 19.0, INK);

    // One that is long and thin goes from corner to corner.
    let tilt = match part {
        Part::Neck | Part::Tail | Part::Back => 0.42,
        _ => 0.0,
    };
    let round = |scale: f32, at: Vec2| Place::new(at).turned(tilt).scaled(scale, scale);
    let whole = figures(breed, round(1.0, Vec2::ZERO), part);
    let bounds = whole
        .iter()
        .filter_map(Figure::bounds)
        .reduce(|(low, high), (a, b)| (low.min(a), high.max(b)));
    let Some((low, high)) = bounds else {
        return;
    };
    let size = high - low;
    let scale = (ROOM / size).min_element();
    let middle = (low + high) / 2.0 * scale;
    let line = Rim {
        dark: 2.0,
        glow: 0.0,
        colour: INK,
    };
    let parts = figures(breed, round(scale, at - middle), part);
    for figure in &parts {
        figure.draw_rim(ink, line);
    }
    for figure in &parts {
        figure.draw(ink, Rim { dark: 0.0, ..line }, 0.0);
    }
}

/// For each hall, in the order of [`PARTS`].
pub fn all() -> Vec<Vec<Slim>> {
    BREEDS
        .iter()
        .map(|breed| {
            PARTS
                .iter()
                .map(|&part| {
                    Slim::new(80.0, Vec2::splat(40.0), |ink, at| {
                        pickup(ink, at, breed, part)
                    })
                })
                .collect()
        })
        .collect()
}
