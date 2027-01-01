//! Bulbs, the wires between them, and how a tangle is made: an untangled layout is drawn
//! first, and then its loose bulbs are scattered.

use macroquad::math::{Vec2, vec2};

use super::advice;
use super::skill::Skill;
use crate::shared::random::Random;

/// How wide and how high the field is.
pub const FIELD: Vec2 = vec2(1120.0, 540.0);
/// A bulb's radius. A wire this near to the middle of one that is not its own is touching it.
pub const BULB: f32 = 16.0;
/// The nearest that the middles of two bulbs can be.
pub const APART: f32 = 46.0;

/// In the first layout, how far wires are from the bulbs that are not theirs, and bulbs from
/// the field's edge.
const ROOM: f32 = 30.0;
const MARGIN: f32 = 34.0;

/// Layouts and scatterings tried before starting again.
const TRIES: u32 = 60;

/// The bulbs at its two ends.
pub type Wire = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bulb {
    pub at: Vec2,
    /// Its place in the layout that the tangle was made from.
    pub(super) home: Vec2,
    pub nailed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tangle {
    pub bulbs: Vec<Bulb>,
    pub wires: Vec<Wire>,
}

/// Which side of the line from `a` to `b` a point is on.
fn side(a: Vec2, b: Vec2, point: Vec2) -> f64 {
    let (a, b, point) = (a.as_dvec2(), b.as_dvec2(), point.as_dvec2());
    (b - a).perp_dot(point - a)
}

/// How far a point is from the nearest part of a straight wire.
pub fn from_wire(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let long = (b - a).length_squared();
    let along = if long > 0.0 {
        ((point - a).dot(b - a) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    point.distance(a + (b - a) * along)
}

/// Whether two wires cross, or an end of one is within `near` of the other. Wires that share a
/// bulb meet there without crossing.
pub fn cross(at: impl Fn(usize) -> Vec2, one: Wire, two: Wire, near: f32) -> bool {
    let ((a, b), (c, d)) = (one, two);
    let touches =
        |end: usize, (p, q): Wire| end != p && end != q && from_wire(at(end), at(p), at(q)) < near;
    if touches(a, two) || touches(b, two) || touches(c, one) || touches(d, one) {
        return true;
    }
    let shared = a == c || a == d || b == c || b == d;
    !shared
        && side(at(a), at(b), at(c)) * side(at(a), at(b), at(d)) < 0.0
        && side(at(c), at(d), at(a)) * side(at(c), at(d), at(b)) < 0.0
}

impl Tangle {
    pub fn new(skill: &Skill, bulbs: usize, random: &mut Random) -> Self {
        loop {
            let Some(mut tangle) = layout(skill, bulbs, random) else {
                continue;
            };
            for _ in 0..TRIES {
                if tangle.scatter(random)
                    && tangle.crossings().len() >= skill.crossings
                    && advice::moves_needed(&tangle) >= skill.needs
                {
                    return tangle;
                }
            }
        }
    }

    pub fn at(&self, bulb: usize) -> Vec2 {
        self.bulbs[bulb].at
    }

    /// Pairs of wires that cross.
    pub fn crossings(&self) -> Vec<(usize, usize)> {
        let wires = &self.wires;
        (0..wires.len())
            .flat_map(|one| (0..one).map(move |two| (one, two)))
            .filter(|&(one, two)| cross(|k| self.at(k), wires[one], wires[two], BULB))
            .collect()
    }

    /// Whether a bulb could be put here without sitting on another.
    pub fn is_free(&self, bulb: usize, place: Vec2) -> bool {
        self.bulbs
            .iter()
            .enumerate()
            .all(|(k, other)| k == bulb || other.at.distance(place) >= APART)
    }

    /// The nearest place to this one, on the field, where a bulb can be put down.
    pub fn nearest_free(&self, bulb: usize, place: Vec2) -> Vec2 {
        let on_field = |place: Vec2| place.clamp(Vec2::ZERO, FIELD);
        let place = on_field(place);
        if self.is_free(bulb, place) {
            return place;
        }
        // Rings round the place, each a little wider than the last. The field is far larger
        // than all the bulbs, so one is always found.
        (1..)
            .flat_map(|ring| {
                let count = 8 + ring * 4;
                (0..count).map(move |k| {
                    let angle = k as f32 / count as f32 * std::f32::consts::TAU;
                    place + Vec2::from_angle(angle) * ring as f32 * 6.0
                })
            })
            .map(on_field)
            .find(|&near| self.is_free(bulb, near))
            .unwrap_or(place)
    }

    /// Puts the loose bulbs anywhere but near a home, so that every home is empty to begin
    /// with. False if there was no room.
    fn scatter(&mut self, random: &mut Random) -> bool {
        let homes: Vec<Vec2> = self.bulbs.iter().map(|bulb| bulb.home).collect();
        let mut taken: Vec<Vec2> = Vec::new();
        for bulb in self.bulbs.iter_mut().filter(|bulb| !bulb.nailed) {
            let clear = |place: Vec2| {
                homes.iter().all(|home| home.distance(place) >= APART)
                    && taken
                        .iter()
                        .all(|other| other.distance(place) >= 1.6 * APART)
            };
            let Some(place) = (0..TRIES).map(|_| anywhere(random)).find(|&at| clear(at)) else {
                return false;
            };
            taken.push(place);
            bulb.at = place;
        }
        true
    }
}

fn anywhere(random: &mut Random) -> Vec2 {
    vec2(
        random.range(MARGIN, FIELD.x - MARGIN),
        random.range(MARGIN, FIELD.y - MARGIN),
    )
}

/// Bulbs spread over the field, joined by wires that do not cross. None if they could not be.
fn layout(skill: &Skill, count: usize, random: &mut Random) -> Option<Tangle> {
    let spread = 0.62 * (FIELD.x * FIELD.y / count as f32).sqrt();
    let mut places: Vec<Vec2> = Vec::new();
    while places.len() < count {
        let place = (0..TRIES)
            .map(|_| anywhere(random))
            .find(|place| places.iter().all(|other| other.distance(*place) >= spread))?;
        places.push(place);
    }

    let mut pairs: Vec<Wire> = (0..count)
        .flat_map(|a| (0..a).map(move |b| (b, a)))
        .collect();
    let long = |&(a, b): &Wire| places[a].distance(places[b]);
    pairs.sort_by(|one, two| long(one).total_cmp(&long(two)));

    let fits = |wires: &[Wire], pair: Wire| {
        let clear = |k: usize| {
            k == pair.0
                || k == pair.1
                || from_wire(places[k], places[pair.0], places[pair.1]) >= ROOM
        };
        (0..count).all(clear)
            && wires
                .iter()
                .all(|&wire| !cross(|k| places[k], wire, pair, ROOM))
    };

    // The shortest wires that hold everything together come first.
    let mut group: Vec<usize> = (0..count).collect();
    let mut wires: Vec<Wire> = Vec::new();
    for &pair in &pairs {
        let (one, two) = (group[pair.0], group[pair.1]);
        if one != two && fits(&wires, pair) {
            wires.push(pair);
            for member in &mut group {
                if *member == two {
                    *member = one;
                }
            }
        }
    }
    if group.iter().any(|&member| member != group[0]) {
        return None;
    }

    // Then whatever gives each bulb a second wire, then any others that fit.
    let wanted = (count as f32 * skill.wires).round() as usize;
    for only_the_needy in [true, false] {
        for &pair in &pairs {
            let ends = |bulb: usize| wires.iter().filter(|w| w.0 == bulb || w.1 == bulb).count();
            let needy = ends(pair.0) < 2 || ends(pair.1) < 2;
            let wants = if only_the_needy {
                needy
            } else {
                wires.len() < wanted
            };
            if wants && !wires.contains(&pair) && fits(&wires, pair) {
                wires.push(pair);
            }
        }
    }
    let ends = |bulb: usize| wires.iter().filter(|w| w.0 == bulb || w.1 == bulb).count();
    if wires.len() < wanted || (0..count).any(|bulb| ends(bulb) < 2) {
        return None;
    }

    let bulbs = places
        .iter()
        .enumerate()
        .map(|(k, &at)| Bulb {
            at,
            home: at,
            nailed: k < skill.nailed,
        })
        .collect();
    Some(Tangle { bulbs, wires })
}
