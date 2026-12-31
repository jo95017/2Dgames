//! The eight dinosaurs of each museum, and what the museum says about each.
//!
//! The facts come from the English Wikipedia, in our own words. `revision` is the version of
//! the article that was read, on 31 December 2026.

use super::halls::{HALLS, MUSEUMS};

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

/// Those of the first museum, one for each hall, in order.
pub const DINOSAURS: [Dinosaur; HALLS] = [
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

/// Those of the second.
const SECOND: [Dinosaur; HALLS] = [
    Dinosaur {
        name: "Compsognathus",
        fact: "The first one found was about as big as a chicken. Both skeletons had \
               lizards in their bellies.",
        article: "Compsognathus",
        revision: 1_394_138_382,
    },
    Dinosaur {
        name: "Oviraptor",
        fact: "Its name means egg thief, but it was no thief. The eggs it was found with \
               were most likely its own.",
        article: "Oviraptor",
        revision: 1_388_489_628,
    },
    Dinosaur {
        name: "Pachycephalosaurus",
        fact: "The dome of bone on top of its head was up to 25 centimetres thick.",
        article: "Pachycephalosaurus",
        revision: 1_393_389_087,
    },
    Dinosaur {
        name: "Parasaurolophus",
        fact: "The long crest on its head was a tube. It may have been used to make \
               deep, booming calls.",
        article: "Parasaurolophus",
        revision: 1_391_019_260,
    },
    Dinosaur {
        name: "Kentrosaurus",
        fact: "It had small plates along its neck and back, spikes along its tail, and a \
               long spike on each shoulder.",
        article: "Kentrosaurus",
        revision: 1_380_979_988,
    },
    Dinosaur {
        name: "Baryonyx",
        fact: "It was found in a clay pit in Surrey, in England. There were fish scales \
               where its stomach had been.",
        article: "Baryonyx",
        revision: 1_390_211_038,
    },
    Dinosaur {
        name: "Allosaurus",
        fact: "Its name means different lizard. It was a top hunter, with dozens of \
               sharp teeth.",
        article: "Allosaurus",
        revision: 1_393_797_990,
    },
    Dinosaur {
        name: "Brachiosaurus",
        fact: "Its front legs were longer than its back legs. It may have eaten leaves \
               nine metres up.",
        article: "Brachiosaurus",
        revision: 1_393_846_737,
    },
];

/// Those of the third.
const THIRD: [Dinosaur; HALLS] = [
    Dinosaur {
        name: "Styracosaurus",
        fact: "Its name means spiked lizard. It had a horn on its nose, and four to six \
               long spikes on its frill.",
        article: "Styracosaurus",
        revision: 1_383_322_592,
    },
    Dinosaur {
        name: "Gallimimus",
        fact: "Its name means chicken mimic. It had a beak with no teeth, and was a very \
               fast runner.",
        article: "Gallimimus",
        revision: 1_385_841_958,
    },
    Dinosaur {
        name: "Deinonychus",
        fact: "Its name means terrible claw, after the big curved claw on each of its \
               back feet.",
        article: "Deinonychus",
        revision: 1_392_279_850,
    },
    Dinosaur {
        name: "Plateosaurus",
        fact: "More than 100 skeletons of it have been found. Some grown-ups were twice \
               as long as others.",
        article: "Plateosaurus",
        revision: 1_382_848_004,
    },
    Dinosaur {
        name: "Carnotaurus",
        fact: "It had tiny arms, and two thick horns above its eyes. No other \
               meat-eating dinosaur had horns like them.",
        article: "Carnotaurus",
        revision: 1_392_072_263,
    },
    Dinosaur {
        name: "Therizinosaurus",
        fact: "Its claws were more than half a metre long, the longest known of any land \
               animal. It probably ate plants.",
        article: "Therizinosaurus",
        revision: 1_391_337_181,
    },
    Dinosaur {
        name: "Giganotosaurus",
        fact: "Its name means giant southern lizard. It was one of the largest \
               meat-eaters ever known on land.",
        article: "Giganotosaurus",
        revision: 1_373_798_838,
    },
    Dinosaur {
        name: "Argentinosaurus",
        fact: "It was one of the largest land animals of all time. A farmer found the \
               first of its bones in 1987.",
        article: "Argentinosaurus",
        revision: 1_383_583_761,
    },
];

/// Those of any museum. `museum` counts from 1.
pub fn dinosaurs(museum: usize) -> &'static [Dinosaur; HALLS] {
    static ALL: [[Dinosaur; HALLS]; MUSEUMS] = [DINOSAURS, SECOND, THIRD];
    &ALL[museum.clamp(1, MUSEUMS) - 1]
}
