//! A game's pictures: a sheet of small ones, and scenes that fill the width of the screen.
//!
//! They are read when something is first drawn, because a texture needs a window. If a file
//! is missing or damaged the game says so once and plays on, with plain shapes instead.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::{Color, FilterMode, Image, ImageFormat, Texture2D};

use super::ink::{Ink, Sheet, fade, hex};
use super::stage::WIDTH;

/// Stands in for a picture that could not be read.
const BLANK: Color = hex(0xd8cdb8);
/// How far a scene goes past the sides of the screen, to cover them when it shakes.
const EDGE: f32 = 14.0;

/// Where one picture is on the sheet, in pixels, and where it goes, in the game's units from
/// the point it is drawn at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub from: Rect,
    pub to: Rect,
}

/// Reads a list of pictures: on each line a name, then four numbers for `from` and for `to`.
pub fn read_places(text: &str) -> Result<HashMap<String, Place>, String> {
    text.lines()
        .map(|line| {
            let bad = || format!("this line is not a picture: {line}");
            let mut words = line.split_whitespace();
            let name = words.next().ok_or_else(bad)?;
            let numbers: Vec<f32> = words
                .map(str::parse)
                .collect::<Result<_, _>>()
                .map_err(|_| bad())?;
            let &[a, b, c, d, e, f, g, h] = numbers.as_slice() else {
                return Err(bad());
            };
            let place = Place {
                from: Rect::new(a, b, c, d),
                to: Rect::new(e, f, g, h),
            };
            Ok((name.to_owned(), place))
        })
        .collect()
}

#[derive(Default)]
struct Loaded {
    sheet: Option<Sheet>,
    places: HashMap<String, Place>,
    scenes: HashMap<&'static str, Sheet>,
}

pub struct Pictures {
    folder: PathBuf,
    scenes: &'static [&'static str],
    loaded: OnceCell<Loaded>,
}

impl Pictures {
    /// Pictures from the `pictures` folder of a game's assets. Each scene has a file.
    pub fn new(game: &str, scenes: &'static [&'static str]) -> Self {
        Self {
            folder: super::assets_dir(game).join("pictures"),
            scenes,
            loaded: OnceCell::new(),
        }
    }

    fn loaded(&self) -> &Loaded {
        self.loaded.get_or_init(|| {
            let mut loaded = Loaded::default();
            // Unpacking them is slow on a Raspberry Pi, so each has a thread of its own.
            let images: Vec<Result<Image, String>> = std::thread::scope(|scope| {
                let jobs: Vec<_> = std::iter::once(&"sheet")
                    .chain(self.scenes)
                    .map(|name| {
                        let file = self.folder.join(format!("{name}.png"));
                        scope.spawn(move || read_image(&file))
                    })
                    .collect();
                jobs.into_iter()
                    .map(|job| {
                        job.join()
                            .unwrap_or_else(|_| Err("a picture could not be unpacked".into()))
                    })
                    .collect()
            });
            let mut images = images.into_iter();
            if let Some(sheet) = images.next() {
                match sheet.and_then(|image| self.places(image)) {
                    Ok((sheet, places)) => {
                        loaded.sheet = Some(sheet);
                        loaded.places = places;
                    }
                    Err(error) => eprintln!("{error}"),
                }
            }
            for (name, image) in self.scenes.iter().zip(images) {
                match image {
                    Ok(image) => {
                        loaded.scenes.insert(name, sheet_of(&image, None));
                    }
                    Err(error) => eprintln!("{error}"),
                }
            }
            loaded
        })
    }

    fn places(&self, image: Image) -> Result<(Sheet, HashMap<String, Place>), String> {
        let file = self.folder.join("pictures.txt");
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        let places = read_places(&text).map_err(|error| format!("{}: {error}", file.display()))?;
        let size = vec2(f32::from(image.width), f32::from(image.height));
        let white = places.get("white").map(|place| place.from.center() / size);
        Ok((sheet_of(&image, white), places))
    }

    /// Draws a picture at a point. A negative scale turns it round. `tint` multiplies it.
    pub fn put(&self, ink: &mut Ink, name: &str, at: Vec2, scale: Vec2, tint: Color) {
        self.slice(ink, name, at, scale, 1.0, tint);
    }

    /// Draws the left part of a picture: `share` of its width.
    pub fn slice(&self, ink: &mut Ink, name: &str, at: Vec2, scale: Vec2, share: f32, tint: Color) {
        let loaded = self.loaded();
        let (Some(sheet), Some(place)) = (&loaded.sheet, loaded.places.get(name)) else {
            ink.circle(at, 6.0, fade(BLANK, tint.a));
            return;
        };
        let size = sheet.texture.size();
        ink.picture(sheet, (1, 1), |knot| {
            let knot = vec2(knot.x * share, knot.y);
            (
                at + (place.to.point() + place.to.size() * knot) * scale,
                (place.from.point() + place.from.size() * knot) / size,
                tint,
            )
        });
    }

    /// Fills the width of the screen with a scene, down from the top. `sway` moves what is
    /// seen at each place, for water.
    pub fn scene(&self, ink: &mut Ink, name: &str, sway: impl Fn(Vec2) -> Vec2) {
        let Some(sheet) = self.loaded().scenes.get(name) else {
            ink.rect(-EDGE, -EDGE, WIDTH + EDGE * 2.0, WIDTH, BLANK);
            return;
        };
        let size = vec2(
            WIDTH,
            WIDTH * sheet.texture.height() / sheet.texture.width(),
        );
        ink.picture(sheet, (64, 48), |knot| {
            let at = vec2(knot.x * (size.x + EDGE * 2.0) - EDGE, {
                knot.y * (size.y + EDGE) - EDGE
            });
            (at, (at + sway(at)) / size, Color::new(1.0, 1.0, 1.0, 1.0))
        });
    }
}

fn read_image(file: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(file).map_err(|error| format!("{}: {error}", file.display()))?;
    Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
        .map_err(|error| format!("{}: {error}", file.display()))
}

fn sheet_of(image: &Image, white: Option<Vec2>) -> Sheet {
    let texture = Texture2D::from_image(image);
    texture.set_filter(FilterMode::Linear);
    Sheet { texture, white }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_of_pictures_is_read_and_a_bad_one_refused() {
        let places = read_places("apple 1 2 30 40 -10 -20.5 20 26.5\n").unwrap();
        assert_eq!(
            places["apple"],
            Place {
                from: Rect::new(1.0, 2.0, 30.0, 40.0),
                to: Rect::new(-10.0, -20.5, 20.0, 26.5),
            }
        );
        for bad in ["apple 1 2 3", "apple 1 2 3 4 5 6 7 x", "\n"] {
            assert!(read_places(bad).is_err(), "{bad}");
        }
    }
}
