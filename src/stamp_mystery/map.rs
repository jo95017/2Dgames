//! The maps: one of the world, and nearer ones for every part of it. Each is [`WIDE`] units
//! across and [`HIGH`] down, whatever it shows.
//!
//! `tools/stamp_mystery_map.py` makes `facts/map.bin` from Natural Earth and says how it is laid out.

use std::sync::LazyLock;

use macroquad::math::{Vec2, vec2};

use super::facts;
use super::file::File;

pub const WIDE: f32 = 1000.0;
pub const HIGH: f32 = 560.0;

/// Each chart's name, the degrees east and north of its middle, and the degrees that it is
/// high. The same as in the tool, and in the same order.
const CHARTS: [(&str, f32, f32, f32); 14] = [
    ("The world", 11.0, 12.0, 168.0),
    ("Europe", 13.0, 52.5, 37.0),
    ("The Balkans and nearby", 20.0, 43.5, 13.0),
    ("The Middle East", 45.0, 28.0, 34.0),
    ("Central and South Asia", 76.0, 28.0, 58.0),
    ("East and South-East Asia", 118.0, 21.0, 66.0),
    ("North and West Africa", 2.0, 19.0, 40.0),
    ("Central and East Africa", 28.0, 3.0, 32.0),
    ("Southern Africa", 33.0, -20.0, 38.0),
    ("North America", -100.0, 42.0, 76.0),
    ("Central America", -86.0, 15.0, 18.0),
    ("The Caribbean", -68.0, 17.0, 18.0),
    ("South America", -60.0, -22.0, 74.0),
    ("Oceania", 172.0, -13.0, 70.0),
];
/// A degree east on the world's map is this much of a degree north.
const SQUEEZED: f32 = 0.8;

/// How far from its pin a country too small to hit can be pointed at.
const REACH: f32 = 12.0;

/// One stretch of land in one colour, as triangles.
#[derive(Debug, Clone)]
pub struct Land {
    /// None for land that is not one of the game's countries, such as Greenland.
    pub country: Option<usize>,
    pub points: Vec<Vec2>,
    /// Where each closed outline ends in `points`. The next begins there.
    pub ends: Vec<usize>,
    /// Places in `points`.
    pub triangles: Vec<[u16; 3]>,
}

impl Land {
    /// The coasts and borders, each a closed line. A lake or a country inside is one too.
    pub fn outlines(&self) -> impl Iterator<Item = &[Vec2]> {
        let starts = std::iter::once(0).chain(self.ends.iter().copied());
        starts
            .zip(&self.ends)
            .map(|(start, &end)| &self.points[start..end])
    }

    pub fn holds(&self, at: Vec2) -> bool {
        self.triangles.iter().any(|corners| {
            let [a, b, c] = corners.map(|i| self.points[usize::from(i)]);
            let side = |from: Vec2, to: Vec2| (to - from).perp_dot(at - from);
            let sides = [side(a, b), side(b, c), side(c, a)];
            sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
        })
    }
}

/// A country that can be asked for on a chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pin {
    pub country: usize,
    /// Well inside it.
    pub at: Vec2,
    /// Too small to hit, so that it needs a mark, and can be pointed at anywhere near its pin.
    pub small: bool,
    /// Whether it can be pointed at easily here. If not, a nearer chart is better.
    pub easy: bool,
}

#[derive(Debug, Clone)]
pub struct Chart {
    pub name: &'static str,
    pub lands: Vec<Land>,
    pub pins: Vec<Pin>,
    /// Its middle on the map of the world, and half its size there. Oceania hangs over the edge.
    pub place: (Vec2, Vec2),
    /// How many times nearer it is than the map of the world.
    pub zoom: f32,
}

struct Atlas {
    charts: Vec<Chart>,
    shapes: Vec<Land>,
}

static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    let mut file = File(include_bytes!("facts/map.bin"));
    let charts = file.whole();
    assert_eq!(
        charts,
        CHARTS.len(),
        "the map and the names of its charts differ"
    );
    Atlas {
        charts: CHARTS
            .iter()
            .map(|&(name, east, north, high)| Chart {
                name,
                place: place(east, north, high),
                zoom: CHARTS[0].3 / high,
                lands: (0..file.whole()).map(|_| file.land()).collect(),
                pins: (0..file.whole()).map(|_| file.pin()).collect(),
            })
            .collect(),
        shapes: facts::countries().iter().map(|_| file.land()).collect(),
    }
});

fn place(east: f32, north: f32, high: f32) -> (Vec2, Vec2) {
    let (_, middle, equator, whole) = CHARTS[0];
    let degree = HIGH / whole;
    let at = vec2((east - middle) * SQUEEZED, equator - north) * degree;
    let wide = high * WIDE / HIGH / north.to_radians().cos() * SQUEEZED;
    let half = if high == whole {
        vec2(WIDE, HIGH) / 2.0
    } else {
        vec2(wide, high) * degree / 2.0
    };
    (vec2(WIDE, HIGH) / 2.0 + at, half)
}

impl File {
    fn point(&mut self) -> Vec2 {
        let mut tenths = || f32::from(i16::from_le_bytes(self.bytes())) / 10.0;
        vec2(tenths(), tenths())
    }

    fn land(&mut self) -> Land {
        let country = self.whole();
        Land {
            country: (country < facts::countries().len()).then_some(country),
            points: (0..self.whole()).map(|_| self.point()).collect(),
            ends: (0..self.whole()).map(|_| self.whole()).collect(),
            triangles: (0..self.whole())
                .map(|_| [(); 3].map(|()| u16::from_le_bytes(self.bytes())))
                .collect(),
        }
    }

    fn pin(&mut self) -> Pin {
        let country = self.whole();
        let at = self.point();
        let [small, easy] = self.bytes();
        Pin {
            country,
            at,
            small: small == 1,
            easy: easy == 1,
        }
    }
}

/// The first is the whole world.
pub fn charts() -> &'static [Chart] {
    &ATLAS.charts
}

/// A country by itself, about the middle of a square that is [`WIDE`] across. Far-off islands
/// are left out.
pub fn shape(country: usize) -> &'static Land {
    &ATLAS.shapes[country]
}

/// Whether a country is too small for the map to know its true shape. It is better shown as a dot.
pub fn is_speck(country: usize) -> bool {
    shape(country).points.len() < 8
}

/// A number from 0 to 5 for each country, never the same for two that touch, to colour a map by.
pub fn tint(country: usize) -> usize {
    static TINTS: LazyLock<Vec<usize>> = LazyLock::new(|| {
        let all = facts::countries();
        // Those with the most neighbours choose first, while there is most to choose from.
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(all[i].neighbours.len()));
        let mut tints = vec![None; all.len()];
        for i in order {
            let taken = |tint: &usize| all[i].neighbours.iter().any(|&n| tints[n] == Some(*tint));
            // Beginning at a different one each time uses all the colours about equally.
            tints[i] = (0..6).map(|step| (i + step) % 6).find(|tint| !taken(tint));
        }
        tints.into_iter().map(Option::unwrap_or_default).collect()
    });
    TINTS[country]
}

/// Where a country's pin is on a chart, if it can be asked for there.
pub fn pin(chart: usize, country: usize) -> Option<Vec2> {
    let mut pins = charts()[chart].pins.iter();
    pins.find(|pin| pin.country == country).map(|pin| pin.at)
}

/// The country that is pointed at. A small one nearby comes before the large one around it.
pub fn pick(chart: usize, at: Vec2) -> Option<usize> {
    let chart = &charts()[chart];
    let near = |pin: &&Pin| pin.small && pin.at.distance(at) <= REACH;
    let small = chart
        .pins
        .iter()
        .filter(near)
        .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
    small.map(|pin| pin.country).or_else(|| {
        let land = chart.lands.iter().find(|land| land.holds(at))?;
        land.country
            .filter(|&country| chart.pins.iter().any(|pin| pin.country == country))
    })
}

/// The chart that shows a country best: near, not at its edge, and where it is easy to point at.
pub fn best_chart(country: usize) -> usize {
    let worth = |chart: usize| {
        let mut pins = charts()[chart].pins.iter();
        let pin = pins.find(|pin| pin.country == country && pin.easy)?;
        let room = pin.at.min(vec2(WIDE, HIGH) - pin.at).min_element();
        Some((chart, charts()[chart].zoom * room))
    };
    (1..charts().len())
        .filter_map(worth)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(chart, _)| chart)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_differ_in_colour_and_every_country_has_a_shape() {
        for (i, country) in facts::countries().iter().enumerate() {
            assert!(
                country.neighbours.iter().all(|&n| tint(n) != tint(i)),
                "{}",
                country.name
            );
            assert!(!shape(i).triangles.is_empty(), "{}", country.name);
            assert_eq!(shape(i).country, Some(i));
        }
    }

    #[test]
    fn a_countrys_best_chart_is_near_and_picks_it() {
        for i in 0..facts::countries().len() {
            let chart = best_chart(i);
            assert!(chart > 0 && pick(chart, pin(chart, i).unwrap()) == Some(i));
        }
        let near = |code: &str| charts()[best_chart(facts::by_code(code).unwrap())].name;
        assert_eq!(near("VA"), "The Balkans and nearby");
        assert_eq!(near("LC"), "The Caribbean");
        assert_eq!(near("TV"), "Oceania");
    }

    #[test]
    fn charts_lie_where_they_should_on_the_map_of_the_world() {
        for chart in &charts()[1..] {
            let (at, half) = chart.place;
            // The pin of a large country can be in a different part of it on each.
            let pins = chart.pins.iter().filter(|pin| pin.easy && pin.small);
            for pin in pins {
                let here = super::pin(0, pin.country).unwrap();
                let far = (here - at).abs();
                // Beyond the edge of the world's map, a place comes in again at the other side.
                let round = vec2(
                    far.x
                        .min((far.x - 360.0 * SQUEEZED * HIGH / CHARTS[0].3).abs()),
                    far.y,
                );
                assert!(
                    (round - half).max_element() < 12.0,
                    "{} {}",
                    chart.name,
                    facts::countries()[pin.country].name
                );
            }
        }
    }
}
