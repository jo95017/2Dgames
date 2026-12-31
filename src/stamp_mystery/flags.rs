//! The flags, as patches of flat colour from the back to the front.
//!
//! `tools/stamp_mystery_flags.py` makes `facts/flags.bin` and says how it is laid out.

use std::sync::LazyLock;

use macroquad::color::Color;
use macroquad::math::{Vec2, vec2};

use super::facts;
use super::file::File;

#[derive(Debug, Clone)]
pub struct Flag {
    /// Its true proportions. The longer side is about 1000.
    pub size: Vec2,
    /// Each covers part of those before it. Its outline has no holes.
    pub layers: Vec<(Color, Vec<Vec2>)>,
}

/// For each country, the flag with all that can be seen when it is large, and a simpler one.
static FLAGS: LazyLock<Vec<[Flag; 2]>> = LazyLock::new(|| {
    let mut file = File(include_bytes!("facts/flags.bin"));
    let countries = facts::countries().iter();
    countries
        .map(|_| [flag(&mut file), flag(&mut file)])
        .collect()
});

fn flag(file: &mut File) -> Flag {
    let tenths = |file: &mut File| file.whole() as f32 / 10.0;
    let size = vec2(tenths(file), tenths(file));
    let layers = (0..file.whole()).map(|_| {
        let [red, green, blue] = file.bytes();
        let points = (0..file.whole()).map(|_| vec2(tenths(file), tenths(file)));
        let points = points.collect();
        (Color::from_rgba(red, green, blue, 255), points)
    });
    Flag {
        size,
        layers: layers.collect(),
    }
}

/// For a clue. Up to 4000 points.
pub fn large(country: usize) -> &'static Flag {
    &FLAGS[country][0]
}

/// For a place in the album. Up to 600 points.
pub fn small(country: usize) -> &'static Flag {
    &FLAGS[country][1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_country_has_a_flag_that_can_be_drawn_in_time() {
        for (i, country) in facts::countries().iter().enumerate() {
            for (flag, most) in [(large(i), 4000), (small(i), 600)] {
                let points: usize = flag.layers.iter().map(|(_, points)| points.len()).sum();
                assert!(points <= most, "{}: {points}", country.name);
                assert!((flag.size.max_element() - 1000.0).abs() < 2.0);
                let inside =
                    |at: &Vec2| at.min_element() >= 0.0 && (flag.size - *at).min_element() >= -0.1;
                assert!(
                    flag.layers
                        .iter()
                        .all(|(_, points)| points.iter().all(inside))
                );
            }
        }
        let layers = |code: &str| small(facts::by_code(code).unwrap()).layers.len();
        assert_eq!((layers("FR"), layers("JP"), layers("PL")), (3, 2, 2));
    }
}
