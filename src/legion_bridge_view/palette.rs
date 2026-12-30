//! The paints of a Roman wall, and the light in each country.

use macroquad::prelude::Color;

use crate::shared::ink::hex;

/// Shows a picture as it is.
pub const PLAIN: Color = hex(0xffffff);
pub const WHITE: Color = hex(0xfffaf0);
/// Lines and words: a warm near-black.
pub const SOOT: Color = hex(0x33201c);
pub const PLASTER: Color = hex(0xf4e6c8);
pub const MARBLE: Color = hex(0xfbf4e6);
pub const TERRACOTTA: Color = hex(0xb8452f);
pub const RED: Color = hex(0xcf2f2a);
pub const GOLD: Color = hex(0xf2b632);
pub const TEAL: Color = hex(0x1f7f86);
pub const LEAF: Color = hex(0x4f8430);
pub const STONE: Color = hex(0xd8cdb8);

/// The light on people and bridges at each river: noon at Rome, clear under the Alps, a
/// golden evening in Provence, forest shade, mist, and dusk on the Tyne.
const LIGHTS: [Color; 6] = [
    PLAIN,
    hex(0xf4faff),
    hex(0xffe4cc),
    hex(0xe0eadc),
    hex(0xdde4e6),
    hex(0xd2bcd0),
];

pub fn light(bridge: usize) -> Color {
    LIGHTS[bridge.clamp(1, LIGHTS.len()) - 1]
}
