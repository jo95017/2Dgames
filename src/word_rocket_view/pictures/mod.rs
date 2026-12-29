//! A picture for every word of skill 1, each about 200 units across and drawn round its
//! own middle.

mod creatures;
mod kitchen;
mod outdoors;
mod things;

pub use outdoors::{cloud, five_points};

use super::pen::Pen;

pub type Drawing = fn(&mut Pen);

/// The picture for a word, if it has one.
pub fn drawing(word: &str) -> Option<Drawing> {
    let drawing: Drawing = match word {
        "BEAR" => creatures::bear,
        "BEE" => creatures::bee,
        "CAT" => creatures::cat,
        "COW" => creatures::cow,
        "CRAB" => creatures::crab,
        "DOG" => creatures::dog,
        "DUCK" => creatures::duck,
        "FISH" => creatures::fish,
        "FROG" => creatures::frog,
        "LION" => creatures::lion,
        "OWL" => creatures::owl,
        "PIG" => creatures::pig,

        "BOAT" => outdoors::boat,
        "BUS" => outdoors::bus,
        "CAR" => outdoors::car,
        "FLAG" => outdoors::flag,
        "KITE" => outdoors::kite,
        "LEAF" => outdoors::leaf,
        "MOON" => outdoors::moon,
        "NEST" => outdoors::nest,
        "RAIN" => outdoors::rain,
        "STAR" => outdoors::star,
        "SUN" => outdoors::sun,
        "TENT" => outdoors::tent,
        "TREE" => outdoors::tree,
        "WEB" => outdoors::web,

        "BALL" => things::ball,
        "BED" => things::bed,
        "BELL" => things::bell,
        "BOOK" => things::book,
        "BOX" => things::cardboard_box,
        "CAKE" => kitchen::cake,
        "CUP" => kitchen::cup,
        "DOOR" => things::door,
        "DRUM" => things::drum,
        "EGG" => kitchen::egg,
        "EYE" => things::eye,
        "FORK" => kitchen::fork,
        "HAND" => things::hand,
        "HAT" => things::hat,
        "KEY" => things::key,
        "LAMP" => things::lamp,
        "PEAR" => kitchen::pear,
        "RING" => things::ring,
        "SHOE" => things::shoe,
        "SOCK" => things::sock,
        _ => return None,
    };
    Some(drawing)
}
