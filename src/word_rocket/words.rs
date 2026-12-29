//! Every word, by skill. British spelling; no names, nothing scary, rude or obscure.
//!
//! A word is in capitals and appears once in its skill. Skill 1 needs a picture for each
//! word, drawn in `word_rocket_view::pictures`. Tests check all of this.

/// What the player is told about a word.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Clue {
    /// A picture of the thing itself.
    Picture,
    /// What sort of thing it is.
    Kind(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Word {
    pub text: &'static str,
    pub clue: Clue,
}

/// Words that share a clue.
type Group = (Clue, &'static [&'static str]);

/// The words of a skill, from 1 to 5.
pub fn of(level: u8) -> impl Iterator<Item = Word> {
    let groups = SKILLS[usize::from(level.clamp(1, 5) - 1)];
    groups
        .iter()
        .flat_map(|&(clue, texts)| texts.iter().map(move |&text| Word { text, clue }))
}

const SKILLS: [&[Group]; 5] = [READY, STEADY, BRIGHT, CLEVER, GENIUS];

/// Three or four letters, for a reader of 6 or 7.
#[rustfmt::skip]
const READY: &[Group] = &[
    (Clue::Picture, &[
        "BALL", "BEAR", "BED", "BEE", "BELL", "BOAT", "BOOK", "BOX", "BUS", "CAKE",
        "CAR", "CAT", "COW", "CRAB", "CUP", "DOG", "DOOR", "DRUM", "DUCK", "EGG",
        "EYE", "FISH", "FLAG", "FORK", "FROG", "HAND", "HAT", "KEY", "KITE", "LAMP",
        "LEAF", "LION", "MOON", "NEST", "OWL", "PEAR", "PIG", "RAIN", "RING", "SHOE",
        "SOCK", "STAR", "SUN", "TENT", "TREE", "WEB",
    ]),
];

/// Four or five letters.
#[rustfmt::skip]
const STEADY: &[Group] = &[
    (Clue::Kind("AN ANIMAL"), &[
        "GOAT", "HORSE", "MOUSE", "SHEEP", "SNAKE", "TIGER", "WHALE", "ZEBRA",
    ]),
    (Clue::Kind("FOOD"), &[
        "APPLE", "BREAD", "LEMON", "PEACH", "PIZZA", "RICE", "SOUP", "TOAST",
    ]),
    (Clue::Kind("AT HOME"), &[
        "BATH", "CHAIR", "CLOCK", "PHONE", "PLATE", "SOFA", "SPOON", "TABLE",
    ]),
    (Clue::Kind("OUTDOORS"), &[
        "BEACH", "CLOUD", "GRASS", "HILL", "POND", "RIVER", "SNOW", "STONE",
    ]),
    (Clue::Kind("A COLOUR"), &[
        "BLACK", "BLUE", "BROWN", "GREEN", "PINK", "WHITE",
    ]),
    (Clue::Kind("TO WEAR"), &[
        "BOOTS", "COAT", "DRESS", "GLOVE", "SCARF", "SHIRT",
    ]),
];

/// Five to seven letters.
#[rustfmt::skip]
const BRIGHT: &[Group] = &[
    (Clue::Kind("AN ANIMAL"), &[
        "DONKEY", "GIRAFFE", "MONKEY", "PARROT", "PENGUIN", "RABBIT", "SPIDER", "TURTLE",
    ]),
    (Clue::Kind("FOOD"), &[
        "BANANA", "BISCUIT", "CARROT", "CHEESE", "CHERRY", "PANCAKE", "POTATO", "TOMATO",
    ]),
    (Clue::Kind("AT SCHOOL"), &[
        "CRAYON", "LESSON", "LIBRARY", "PENCIL", "PUPIL", "READING", "RULER", "TEACHER",
    ]),
    (Clue::Kind("A PLACE"), &[
        "BRIDGE", "CASTLE", "FOREST", "GARDEN", "HARBOUR", "ISLAND", "MARKET", "STATION",
    ]),
    (Clue::Kind("A JOB"), &[
        "BAKER", "BUILDER", "DENTIST", "DOCTOR", "FARMER", "PAINTER", "PILOT", "SAILOR",
    ]),
    (Clue::Kind("IN SPACE"), &[
        "COMET", "CRATER", "GALAXY", "METEOR", "ORBIT", "PLANET", "ROCKET",
    ]),
];

/// Six to nine letters.
#[rustfmt::skip]
const CLEVER: &[Group] = &[
    (Clue::Kind("AN ANIMAL"), &[
        "CROCODILE", "DOLPHIN", "ELEPHANT", "FLAMINGO", "HEDGEHOG", "KANGAROO", "OCTOPUS",
        "SQUIRREL",
    ]),
    (Clue::Kind("FOOD"), &[
        "BROCCOLI", "CHOCOLATE", "CUCUMBER", "OMELETTE", "PINEAPPLE", "PORRIDGE", "SANDWICH",
        "SPAGHETTI",
    ]),
    (Clue::Kind("WEATHER"), &[
        "BLIZZARD", "BREEZE", "DRIZZLE", "HEATWAVE", "LIGHTNING", "RAINBOW", "SNOWFLAKE",
        "SUNSHINE",
    ]),
    (Clue::Kind("MUSIC"), &[
        "CONCERT", "GUITAR", "KEYBOARD", "MELODY", "ORCHESTRA", "RECORDER", "TRUMPET", "VIOLIN",
    ]),
    (Clue::Kind("TRANSPORT"), &[
        "AEROPLANE", "AMBULANCE", "BICYCLE", "CARAVAN", "LIFEBOAT", "SCOOTER", "SUBMARINE",
        "TRACTOR",
    ]),
    (Clue::Kind("A FEELING"), &[
        "CHEERFUL", "CURIOUS", "EXCITED", "GRUMPY", "HOPEFUL", "JEALOUS", "NERVOUS", "SURPRISED",
    ]),
];

/// Six to eleven letters, with odd spellings and rare letters.
#[rustfmt::skip]
const GENIUS: &[Group] = &[
    (Clue::Kind("AN ANIMAL"), &[
        "AARDVARK", "ARMADILLO", "CHAMELEON", "CHIMPANZEE", "HUMMINGBIRD", "JELLYFISH",
        "OSTRICH", "PORCUPINE", "RHINOCEROS",
    ]),
    (Clue::Kind("FOOD"), &[
        "AUBERGINE", "CAULIFLOWER", "CROISSANT", "GUACAMOLE", "LIQUORICE", "MAYONNAISE",
        "RASPBERRY", "YOGHURT",
    ]),
    (Clue::Kind("SCIENCE"), &[
        "CHEMISTRY", "ELECTRICITY", "EXPERIMENT", "GRAVITY", "LABORATORY", "MAGNETISM",
        "MICROSCOPE", "OXYGEN",
    ]),
    (Clue::Kind("A PLACE"), &[
        "AQUARIUM", "CATHEDRAL", "GREENHOUSE", "GYMNASIUM", "LIGHTHOUSE", "OBSERVATORY",
        "PENINSULA", "PLANETARIUM",
    ]),
    (Clue::Kind("SPORTS AND GAMES"), &[
        "ARCHERY", "BADMINTON", "CROQUET", "DOMINOES", "GYMNASTICS", "JIGSAW", "SKATEBOARD",
        "VOLLEYBALL",
    ]),
    (Clue::Kind("LANGUAGE"), &[
        "ADJECTIVE", "ALPHABET", "APOSTROPHE", "CROSSWORD", "PROVERB", "PUNCTUATION", "QUESTION",
        "VOCABULARY",
    ]),
    (Clue::Kind("AT HOME"), &[
        "CHANDELIER", "CORKSCREW", "CUPBOARD", "ENVELOPE", "SCISSORS", "THERMOMETER", "WARDROBE",
    ]),
];
