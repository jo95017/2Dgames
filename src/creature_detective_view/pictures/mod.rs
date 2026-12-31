//! The portraits. To add an animal, write a function in the file of its group, and name it
//! in [`PICTURES`] with a colour for the paper behind it. See [`kit`] for what to draw with.

mod birds;
mod fish;
pub mod kit;
mod mammals;
mod reptiles;
mod small;
mod stranger;

use std::cell::OnceCell;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::creature_detective::facts;
use crate::shared::ink::{Ink, Place, Print, hex, mix};
use kit::{Eye, Gaze, LAMP, Sketch, draw_eye};

type Draw = fn(&mut Sketch);

/// The jewel colours of the papers. Choose one that the animal stands out from.
const INDIGO: Color = hex(0x2c2c94);
const TEAL: Color = hex(0x0c6c80);
const PLUM: Color = hex(0x6c1c70);
const EMERALD: Color = hex(0x0c7050);
const GARNET: Color = hex(0x8c1c48);
const SAPPHIRE: Color = hex(0x1c50b8);
const AMETHYST: Color = hex(0x5c38b0);

/// Every animal that has a portrait, by the name of its species.
pub const PICTURES: &[(&str, Draw, Color)] = &[
    ("lion", mammals::lion, INDIGO),
    ("giraffe", mammals::giraffe, SAPPHIRE),
    ("African bush elephant", mammals::african_elephant, EMERALD),
    ("European hedgehog", mammals::hedgehog, EMERALD),
    (
        "common bottlenose dolphin",
        mammals::bottlenose_dolphin,
        INDIGO,
    ),
    ("common pipistrelle", mammals::pipistrelle, AMETHYST),
    ("red kangaroo", mammals::red_kangaroo, TEAL),
    ("giant panda", mammals::giant_panda, GARNET),
    ("barn owl", birds::barn_owl, INDIGO),
    ("emperor penguin", birds::emperor_penguin, SAPPHIRE),
    ("scarlet macaw", birds::scarlet_macaw, EMERALD),
    ("greater flamingo", birds::greater_flamingo, AMETHYST),
    ("Nile crocodile", reptiles::nile_crocodile, PLUM),
    ("adder", reptiles::adder, PLUM),
    ("Aldabra giant tortoise", reptiles::aldabra_tortoise, TEAL),
    ("common frog", reptiles::common_frog, INDIGO),
    ("great white shark", fish::great_white, INDIGO),
    (
        "long-snouted seahorse",
        fish::long_snouted_seahorse,
        SAPPHIRE,
    ),
    ("western honey bee", small::honey_bee, EMERALD),
    ("red admiral", small::red_admiral, TEAL),
    ("giant house spider", small::giant_house_spider, INDIGO),
    ("edible crab", small::edible_crab, TEAL),
    ("common octopus", small::common_octopus, INDIGO),
    ("garden snail", small::garden_snail, EMERALD),
    ("moon jellyfish", small::moon_jellyfish, INDIGO),
];

/// Half the side of the square that a picture is drawn in.
const HALF: f32 = 100.0;

/// A picture at one size, with its eyes apart.
pub struct Portrait {
    print: Print,
    eyes: Vec<Eye>,
    pub wide: f32,
}

impl Portrait {
    /// `wide` is the side of its square in the picture, in canvas units. A drawing with too
    /// many corners for that size is made again, a little more simply.
    pub fn new(animal: usize, wide: f32) -> Self {
        let mut coarse = 1.0;
        loop {
            let portrait = Self::drawn(animal, wide, coarse);
            if portrait.corners() <= most_corners(wide) || coarse > 2.0 {
                return portrait;
            }
            coarse *= 1.12;
        }
    }

    fn drawn(animal: usize, wide: f32, coarse: f32) -> Self {
        let mut eyes = Vec::new();
        let animal = &facts::animals()[animal];
        let drawn = PICTURES.iter().find(|(name, ..)| *name == animal.species);
        let print = Print::new(1.5, |ink| {
            let mut sketch = Sketch {
                ink,
                eyes: &mut eyes,
                place: Place::new(Vec2::splat(wide / 2.0))
                    .scaled(wide / 2.0 / HALF, wide / 2.0 / HALF),
                coarse,
            };
            match drawn {
                Some((_, draw, paper)) => {
                    backdrop(&mut sketch, *paper);
                    draw(&mut sketch);
                }
                None => {
                    backdrop(&mut sketch, stranger::paper(animal.group));
                    stranger::stranger(&mut sketch, animal.group);
                }
            }
        });
        for eye in &mut eyes {
            eye.at -= wide / 2.0;
        }
        Self {
            print: print
                .without_hidden(wide)
                .piece(Vec2::ZERO, Vec2::splat(wide)),
            eyes,
            wide,
        }
    }

    pub fn corners(&self) -> usize {
        self.print.corners()
    }

    /// Shows it with its middle at `card`. `salt`, from 0 to 1, keeps a wall of animals from
    /// blinking all together.
    pub fn show(&self, ink: &mut Ink, card: &Place, gaze: Option<&Gaze>, salt: f32) {
        let half = self.wide / 2.0;
        ink.print_by(&self.print, |at| card.apply(vec2(at.x - half, half - at.y)));
        if let Some(gaze) = gaze {
            for eye in &self.eyes {
                draw_eye(ink, card, eye, gaze, salt);
            }
        }
    }
}

/// How many corners a portrait may have at a size. There can be 40 of the smallest at once.
pub fn most_corners(wide: f32) -> usize {
    match wide {
        wide if wide < 85.0 => 310,
        wide if wide < 100.0 => 400,
        wide if wide < 130.0 => 950,
        wide if wide < 160.0 => 1_250,
        wide if wide < 200.0 => 1_000,
        _ => 1_500,
    }
}

/// Coloured paper with a pool of lamplight on it.
fn backdrop(p: &mut Sketch, paper: Color) {
    let square = |s: f32| [(-s, -s), (s, -s), (s, s), (-s, s)];
    p.chip(&square(HALF + 4.0), paper);
    if p.scale() > 0.5 {
        p.dot((0.0, 4.0), 92.0, 92.0, mix(paper, LAMP.sun, 0.09));
    }
    p.dot((-6.0, 12.0), 70.0, 70.0, mix(paper, LAMP.sun, 0.2));
}

/// The side of the square on the large card, and in the detective's hand.
pub const LARGE: f32 = 420.0;
pub const HELD: f32 = 168.0;

/// Every portrait at every size, each made when it is first wanted.
pub struct Album {
    pages: Vec<(f32, Vec<OnceCell<Portrait>>)>,
}

impl Album {
    pub fn new(sizes: &[f32]) -> Self {
        let blank = || facts::animals().iter().map(|_| OnceCell::new()).collect();
        Self {
            pages: sizes.iter().map(|&wide| (wide, blank())).collect(),
        }
    }

    /// The portrait made for the size nearest to this.
    pub fn at(&self, animal: usize, wide: f32) -> &Portrait {
        let page = self
            .pages
            .iter()
            .min_by(|a, b| (a.0 - wide).abs().total_cmp(&(b.0 - wide).abs()));
        let (made, page) = page.expect("an album has pages");
        page[animal].get_or_init(|| Portrait::new(animal, *made))
    }
}
