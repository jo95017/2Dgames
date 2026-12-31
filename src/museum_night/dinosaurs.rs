//! The eight dinosaurs, and what the museum says about each.
//!
//! The facts come from the English Wikipedia, in our own words. `revision` is the version of
//! the article that was read, on 31 December 2026.

/// The bones of a dinosaur. Every hall hides one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Skull,
    Neck,
    Back,
    Ribs,
    FrontLegs,
    BackLegs,
    Tail,
}

pub const PARTS: [Part; 7] = [
    Part::Skull,
    Part::Neck,
    Part::Back,
    Part::Ribs,
    Part::FrontLegs,
    Part::BackLegs,
    Part::Tail,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dinosaur {
    pub name: &'static str,
    pub fact: &'static str,
    /// The Wikipedia article that says so.
    pub article: &'static str,
    pub revision: u64,
}

/// One for each hall, in order.
pub const DINOSAURS: [Dinosaur; 8] = [
    Dinosaur {
        name: "Triceratops",
        fact: "Its name means three-horned face. Tyrannosaurus rex most likely hunted it.",
        article: "Triceratops",
        revision: 1_393_336_874,
    },
    Dinosaur {
        name: "Stegosaurus",
        fact: "The spikes on its tail were most likely for defence. The plates on its back may \
               have been mainly for show.",
        article: "Stegosaurus",
        revision: 1_393_466_949,
    },
    Dinosaur {
        name: "Velociraptor",
        fact: "The real one had feathers, and was only about the size of a turkey.",
        article: "Velociraptor",
        revision: 1_392_665_823,
    },
    Dinosaur {
        name: "Iguanodon",
        fact: "It had a big spike for a thumb. It was the second dinosaur ever to be given a \
               scientific name, in 1825.",
        article: "Iguanodon",
        revision: 1_393_455_207,
    },
    Dinosaur {
        name: "Ankylosaurus",
        fact: "It was covered in plates of armour, and had a large club on the end of its tail.",
        article: "Ankylosaurus",
        revision: 1_393_066_971,
    },
    Dinosaur {
        name: "Spinosaurus",
        fact: "The spines on its back grew more than one and a half metres long, and probably \
               held up a sail of skin.",
        article: "Spinosaurus",
        revision: 1_392_644_546,
    },
    Dinosaur {
        name: "Diplodocus",
        fact: "Its name means double beam, after the unusual bones on the underside of its tail.",
        article: "Diplodocus",
        revision: 1_391_975_321,
    },
    Dinosaur {
        name: "Tyrannosaurus",
        fact: "Its bite is thought to be the strongest of any land animal. Its arms were short, \
               but unusually strong for their size.",
        article: "Tyrannosaurus",
        revision: 1_393_872_050,
    },
];
