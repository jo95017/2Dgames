//! Roman numerals.

use crate::shared::random::Random;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeral {
    pub text: String,
    pub value: u32,
}

impl Numeral {
    pub fn new(value: u32) -> Self {
        const PARTS: [(u32, &str); 13] = [
            (1_000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];
        let mut text = String::new();
        let mut left = value;
        for (size, letters) in PARTS {
            while left >= size {
                left -= size;
                text.push_str(letters);
            }
        }
        Self { text, value }
    }

    /// One from `low` to `high`, short enough to read.
    pub fn draw((low, high): (u32, u32), random: &mut Random) -> Self {
        const LONGEST: usize = 9;
        loop {
            let value = random.range(low as f32, high as f32 + 1.0) as u32;
            let numeral = Self::new(value.clamp(low, high));
            if numeral.text.len() <= LONGEST {
                return numeral;
            }
        }
    }
}
