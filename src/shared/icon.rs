//! A game's icon while it runs, for the Mac's Dock, from the picture its package installs.

use macroquad::miniquad::conf::Icon;
use macroquad::texture::Image;

/// Shrinks a square PNG to the sizes a window takes. None if it is not a picture, or its
/// side is not a multiple of 64.
pub fn from_png(png: &[u8]) -> Option<Icon> {
    let image = Image::from_file_with_format(png, None).ok()?;
    let side = image.width();
    if side == 0 || side != image.height() || !side.is_multiple_of(64) {
        return None;
    }
    Some(Icon {
        small: shrink(&image, 16),
        medium: shrink(&image, 32),
        big: shrink(&image, 64),
    })
}

/// Each new dot is the average of the block of dots it stands for.
fn shrink<const BYTES: usize>(image: &Image, side: usize) -> [u8; BYTES] {
    let block = image.width() / side;
    let mut small = [0; BYTES];
    for (i, dot) in small.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (left, top) = (i % side * block, i / side * block);
        let mut sums = [0_u32; 4];
        for y in top..top + block {
            for x in left..left + block {
                let from = (y * image.width() + x) * 4;
                let alpha = u32::from(image.bytes[from + 3]);
                // Clear dots must not tint the corners.
                for (sum, &part) in sums.iter_mut().zip(&image.bytes[from..from + 3]) {
                    *sum += u32::from(part) * alpha;
                }
                sums[3] += alpha;
            }
        }
        for (part, sum) in dot.iter_mut().zip(sums).take(3) {
            *part = sum.checked_div(sums[3]).unwrap_or(0) as u8;
        }
        dot[3] = (sums[3] / (block * block) as u32) as u8;
    }
    small
}
