//! The pictures for each skill, easiest first, as the orders that draw them: F4 is four steps
//! forward, L90 and R90 are turns, and [3 ...] is a Repeat. The snail starts facing up.

use super::order::Order;

type Entry = (&'static str, &'static str);

const QUARTERS: &[Entry] = &[
    ("STEP", "F4 R90 F4"),
    ("GATE", "F4 R90 F6 R90 F4"),
    ("FLAG", "F8 R90 F5 R90 F3 R90 F5"),
    ("SQUARE", "F5 R90 F5 R90 F5 R90 F5"),
    ("LETTERBOX", "F3 R90 F8 R90 F3 R90 F8"),
    ("CHAIR", "F4 L90 F4 R90 F4 R90 R90 F8"),
    ("STAIRS", "F2 R90 F3 L90 F2 R90 F3 L90 F2 R90 F3"),
    ("SNAKE", "F2 R90 F8 L90 F3 L90 F8 R90 F3 R90 F8"),
    ("WINDOW", "F6 R90 F6 R90 F6 R90 F6 R90 F3 R90 F6"),
    ("TOP HAT", "R90 F2 L90 F5 R90 F5 R90 F5 L90 F2"),
    (
        "WATCH SPRING",
        "F7 R90 F7 R90 F6 R90 F5 R90 F4 R90 F3 R90 F2",
    ),
    ("MAZE", "F8 R90 F8 R90 F8 R90 F6 R90 F6 R90 F4 R90 F4"),
    ("CASTLE", "F5 R90 F2 R90 F2 L90 F2 L90 F2 R90 F2 R90 F5"),
    (
        "SOFA",
        "F5 R90 F2 R90 F2 L90 F5 L90 F2 R90 F2 R90 F5 R90 F9",
    ),
];

const EIGHTHS: &[Entry] = &[
    ("TENT", "R45 F7 R90 F7"),
    ("DIAMOND", "R45 F5 R90 F5 R90 F5 R90 F5"),
    ("LIGHTNING", "L135 F5 L135 F4 R135 F5"),
    ("BOWL", "R135 F3 L45 F5 L45 F3"),
    ("TWIG", "F4 L45 F5 R90 R90 F5 L90 F5"),
    ("PENCIL", "F6 R45 F2 R90 F2 R45 F6"),
    ("MOUNTAINS", "R45 F5 R90 F3 L90 F3 R90 F5"),
    ("ARROW", "F8 R135 F4 R90 R90 F4 L90 F4"),
    ("KITE", "F3 L45 F4 R90 F4 R90 F4 R90 F4"),
    (
        "DRAGON'S TEETH",
        "R45 F3 R90 F3 L90 F3 R90 F3 L90 F3 R90 F3",
    ),
    ("CROWN", "F6 R135 F4 L90 F3 R90 F3 L90 F4 R135 F6"),
    (
        "COIN",
        "F3 R45 F3 R45 F3 R45 F3 R45 F3 R45 F3 R45 F3 R45 F3",
    ),
    ("FISH", "L45 F4 L90 F4 L90 F4 L90 F7 R90 R90 F3 L90 F3"),
    (
        "SHELL",
        "F4 R45 F4 R45 F3 R45 F3 R45 F3 R45 F2 R45 F2 R45 F2 R45 F1",
    ),
];

const TWELFTHS: &[Entry] = &[
    ("TRIANGLE", "R30 F7 R120 F7 R120 F7"),
    ("BRIDGE", "R30 F4 R60 F4 R60 F4"),
    ("HOUSE", "F4 R30 F4 R120 F4 R30 F4 R90 F4"),
    ("ICE CREAM", "L30 F6 R60 F3 R60 F3 R60 F3 R60 F6"),
    ("LEANING BOX", "R30 F5 R60 F6 R120 F5 R60 F6"),
    ("HONEYCOMB", "F4 R60 F4 R60 F4 R60 F4 R60 F4 R60 F4"),
    ("PENNANT", "R30 F8 L120 F8 L120 F8"),
    ("PEAKS", "R30 F7 R120 F3 L120 F3 R120 F7"),
    ("HOURGLASS", "R30 F8 L120 F4 L120 F8 R120 F4"),
    ("FIR TREE", "F2 L90 F3 R120 F6 R120 F6 R120 F3"),
    ("GEMSTONE", "L30 F6 R60 F1 R60 F5 R60 F1 R60 F6"),
    (
        "SAILING BOAT",
        "R150 F2 L60 F6 L60 F2 L120 F8 R90 R90 F4 L90 F6",
    ),
    (
        "CAT",
        "F4 R30 F2 R120 F2 L60 F2 L60 F2 R120 F2 R30 F4 R90 F6",
    ),
    (
        "ICE CUBE",
        "F4 R60 F4 R60 F4 R60 F4 R60 F4 R60 F4 R120 F4 L60 F4 R90 R90 F4 L60 F4",
    ),
];

const REPEATS: &[Entry] = &[
    ("SQUARE", "[4 F6 R90]"),
    ("HONEYCOMB", "[6 F4 R60]"),
    ("COIN", "[8 F3 R45]"),
    ("CLOCK FACE", "[12 F2 R30]"),
    ("STAIRS", "[4 F2 R90 F3 L90]"),
    ("DRAGON'S TEETH", "R45 [3 F3 R90 F3 L90]"),
    ("PEAKS", "R30 [4 F3 R120 F3 L120]"),
    ("FENCE", "[5 F5 R90 R90 F5 L90 F2 L90]"),
    ("CASTLE WALL", "[3 F3 R90 F2 R90 F3 L90 F2 L90]"),
    ("CROSS", "[4 F3 R90 F3 R90 F3 L90]"),
    ("SNOW STAR", "R30 [6 F2 L60 F2 R120]"),
    ("WINDMILL", "[4 F4 R90 F2 R90 F4 R90 F2]"),
    ("PIZZA", "[6 F4 R120 F4 R120 F4 R120 R60]"),
    ("FLOWER", "[6 F2 R60 F2 R120 F2 R60 F2 R120 R60]"),
];

const NESTS: &[Entry] = &[
    ("PENTAGON", "[5 F5 R72]"),
    ("STARFISH", "R18 [5 F8 R144]"),
    ("MOON", "[24 F1 R15]"),
    ("THISTLE", "[9 F8 R160]"),
    ("FOUR PANES", "[4 [4 F4 R90] R90]"),
    ("PAPER STAR", "R18 [5 F3 L72 F3 R144]"),
    ("PAVING", "[4 [4 F2 R90] F2 R90 F2 L90]"),
    ("PINWHEEL", "[8 [3 F4 R120] R45]"),
    ("BEEHIVE", "[6 [6 F2 R60] R60]"),
    ("PANSY", "[5 [5 F3 R72] R72]"),
    ("SUNFLOWER", "[8 [4 F2 L90] F2 R45]"),
    ("ROSE", "[12 [4 F3 R90] R30]"),
    ("DAISY", "[6 [12 F1 R30] R60]"),
];

pub fn of(level: u8) -> &'static [Entry] {
    match level {
        1 => QUARTERS,
        2 => EIGHTHS,
        3 => TWELFTHS,
        4 => REPEATS,
        _ => NESTS,
    }
}

/// The orders that a line of the tables above stands for.
pub fn read(text: &str) -> Vec<Order> {
    text.replace(']', " ]")
        .split_whitespace()
        .map(|word| {
            let (kind, number) = word.split_at(1);
            let number = || number.parse::<u16>().expect("a number in the table");
            match kind {
                "F" => Order::Forward(number() as u8),
                "L" => Order::Left(number()),
                "R" => Order::Right(number()),
                "[" => Order::Repeat(number() as u8),
                "]" => Order::End,
                other => panic!("{other} in the table of pictures"),
            }
        })
        .collect()
}
