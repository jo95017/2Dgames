//! The invaders, the cannon and the rest, as blocks of light. Each is drawn by its left
//! half and mirrored, and cut into a few large oblongs once, when the game starts.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{Paint, WHITE};
use crate::moon_guard::Kind;
use crate::shared::ink::{Ink, mix};

/// Width of one block of an invader.
pub const BLOCK: f32 = 4.0;

/// `#` is the body, `o` an eye or a light, `w` a pupil and `+` a spark.
type Plan = &'static [&'static str];

const DRONE: [Plan; 2] = [
    &[
        "##.....", "###....", "#######", "#######", "#oooo##", "#######", "..#####", "..##..#",
        ".##....", "##.....",
    ],
    &[
        "##.....", "###....", "#######", "#######", "#oooo##", "#######", "..#####", "...##.#",
        "...##..", "...###.",
    ],
];
const WASP: [Plan; 2] = [
    &[
        "....#..", ".....##", "##..###", "####oo#", "..#####", "....###", "..#####", "####.##",
        "##....#", "......#",
    ],
    &[
        "...#...", "....###", "....###", "....oo#", "#######", "###.###", "#######", "....###",
        ".....##", "......#",
    ],
];
const EYE: [Plan; 2] = [
    &[
        ".....##", "..#####", ".######", ".###ooo", "#.##oww", "#.##oww", ".###ooo", ".######",
        "..#####", ".....##",
    ],
    &[
        "#....##", ".######", ".######", ".###ooo", "..##oww", "..##oww", ".###ooo", ".######",
        ".######", "#....##",
    ],
];
const SPLITTER: [Plan; 2] = [
    &[
        "..##...", ".####..", "######.", "##oo##.", "##oo##+", "##oo##+", "######.", ".####..",
        "..##...", "..##...",
    ],
    &[
        "..##...", ".####.+", "#######", "##oo##.", "##oo##.", "##oo##.", "#######", ".####.+",
        ".#..#..", ".#..#..",
    ],
];
const WARDEN: [Plan; 2] = [
    &[
        ".....##", "..#####", ".######", "#######", "##oo###", "##.oo##", ".######", "..#####",
        ".##.##.", "###..##",
    ],
    &[
        ".....##", "..#####", ".######", "#######", "##oo###", "##.oo##", ".######", "..#####",
        "..####.", ".###.##",
    ],
];
const HAWK: [Plan; 2] = [
    &[
        "#......", "##.....", "###...#", "####.##", "#######", ".##o###", "..#oo##", "...####",
        "....##.", ".....#.",
    ],
    &[
        ".......", "#.....#", "##...##", "####.##", "#######", "#######", ".##o###", "..#oo##",
        "...###.", "...#...",
    ],
];
/// Half a splitter, on its own. This one is whole, not mirrored.
const SHARD: [Plan; 2] = [
    &[
        "..###..", ".#####.", "#######", "##ooo##", "##ooo##", "#######", ".#####.", "..#.#..",
    ],
    &[
        "..###..", ".#####.", "#######", "##ooo##", "##ooo##", "#######", ".#####.", ".#...#.",
    ],
];
const CANNON: [Plan; 2] = [
    &[
        ".....#", ".....#", "....##", "....##", "...###", ".#####", "######", "##oo##", "######",
        "#.#.#.",
    ],
    &[
        ".....#", ".....#", "....##", "....##", "...###", ".#####", "######", "##oo##", "######",
        ".#.#.#",
    ],
];
const SHIP: Plan = &[
    "......#####",
    "....#######",
    "..#####oo##",
    "###########",
    "##oo##oo##o",
    "###########",
    ".####......",
    "..##.......",
];
const MOTHERSHIP: Plan = &[
    "........................####",
    "......................######",
    "...................######oo#",
    "................############",
    "............################",
    "........####################",
    ".....#####oo###oo###oo###oo#",
    "...#########################",
    ".###########################",
    "############################",
    "############################",
    ".###########################",
    "...####################.....",
    "....#####.....#####.........",
    "....#####.....#####.........",
];
const POD: Plan = &[".###", "####", "##oo", "##oo", "####", ".###", "..##"];

/// The letters of the game's name, whole.
const LETTERS: &[(char, Plan)] = &[
    (
        'M',
        &[
            "#...#", "##.##", "#####", "#.#.#", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'O',
        &[
            ".###.", "##.##", "#...#", "#...#", "#...#", "##.##", ".###.",
        ],
    ),
    (
        'N',
        &[
            "#...#", "##..#", "###.#", "#####", "#.###", "#..##", "#...#",
        ],
    ),
    (
        'G',
        &[
            ".####", "##...", "#....", "#.###", "#...#", "##..#", ".####",
        ],
    ),
    (
        'U',
        &[
            "#...#", "#...#", "#...#", "#...#", "#...#", "##.##", ".###.",
        ],
    ),
    (
        'A',
        &[
            "..#..", ".###.", "##.##", "#...#", "#####", "#...#", "#...#",
        ],
    ),
    (
        'R',
        &[
            "####.", "#..##", "#..##", "####.", "#.##.", "#..##", "#...#",
        ],
    ),
    (
        'D',
        &[
            "####.", "#..##", "#...#", "#...#", "#...#", "#..##", "####.",
        ],
    ),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tone {
    /// The bright rim.
    Edge,
    Body,
    Light,
    Pupil,
    Spark,
}

/// A picture made of blocks.
#[derive(Debug, Clone)]
pub struct Sprite {
    /// Width and height, in blocks.
    pub size: Vec2,
    /// Corner, size and tone of each oblong, in blocks from the top left.
    parts: Vec<(Vec2, Vec2, Tone)>,
    /// The whole outline, for the dark halo behind.
    shadow: Vec<(Vec2, Vec2)>,
    /// Middle of each block, for breaking it apart.
    pub blocks: Vec<Vec2>,
}

impl Sprite {
    fn mirrored(plan: Plan) -> Self {
        let rows = plan.iter().map(|half| {
            let half: Vec<char> = half.chars().collect();
            half.iter().chain(half.iter().rev()).copied().collect()
        });
        Self::cut(rows.collect())
    }

    fn whole(plan: Plan) -> Self {
        Self::cut(plan.iter().map(|row| row.chars().collect()).collect())
    }

    fn cut(rows: Vec<Vec<char>>) -> Self {
        let (wide, tall) = (rows[0].len(), rows.len());
        let filled = |x: i32, y: i32| {
            let row = usize::try_from(y).ok().and_then(|y| rows.get(y));
            let block = row.and_then(|row| row.get(usize::try_from(x).ok()?));
            block.is_some_and(|&block| block != '.')
        };
        let tone = |x: usize, y: usize| {
            let (i, j) = (x as i32, y as i32);
            Some(match rows[y][x] {
                '.' => return None,
                'o' => Tone::Light,
                'w' => Tone::Pupil,
                '+' => Tone::Spark,
                _ if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .all(|&(a, b)| filled(i + a, j + b)) =>
                {
                    Tone::Body
                }
                _ => Tone::Edge,
            })
        };

        let mut blocks = Vec::new();
        for y in 0..tall {
            for x in (0..wide).filter(|&x| tone(x, y).is_some()) {
                blocks.push(vec2(x as f32 + 0.5, y as f32 + 0.5));
            }
        }
        Self {
            size: vec2(wide as f32, tall as f32),
            parts: oblongs(wide, tall, tone),
            shadow: oblongs(wide, tall, |x, y| tone(x, y).map(|_| ()))
                .into_iter()
                .map(|(corner, size, ())| (corner, size))
                .collect(),
            blocks,
        }
    }

    /// Draws it around `at`, with blocks `block` wide. `flash` whitens it.
    pub fn draw(&self, ink: &mut Ink, at: Vec2, block: f32, paint: &Paint, flash: f32) {
        self.draw_scaled(ink, at, vec2(block, block), paint, flash);
    }

    pub fn draw_scaled(&self, ink: &mut Ink, at: Vec2, block: Vec2, paint: &Paint, flash: f32) {
        let corner = at - self.size * block / 2.0;
        for &(from, size) in &self.shadow {
            oblong(ink, corner + from * block, size * block, 2.6, paint.halo);
        }
        for &(from, size, tone) in &self.parts {
            let colour = match tone {
                Tone::Edge => paint.edge,
                Tone::Body => paint.body,
                Tone::Light => paint.light,
                Tone::Pupil => paint.halo,
                Tone::Spark => paint.spark,
            };
            // A little overlap hides the soft edges between oblongs.
            let colour = mix(colour, WHITE, flash);
            oblong(ink, corner + from * block, size * block, 0.3, colour);
        }
    }
}

fn oblong(ink: &mut Ink, corner: Vec2, size: Vec2, grown: f32, colour: Color) {
    ink.rect(
        corner.x - grown,
        corner.y - grown,
        size.x + grown * 2.0,
        size.y + grown * 2.0,
        colour,
    );
}

/// Covers blocks of the same tone with as few oblongs as is easy.
fn oblongs<T: Copy + PartialEq>(
    wide: usize,
    tall: usize,
    tone: impl Fn(usize, usize) -> Option<T>,
) -> Vec<(Vec2, Vec2, T)> {
    let mut done = vec![false; wide * tall];
    let mut found = Vec::new();
    for y in 0..tall {
        for x in 0..wide {
            let Some(here) = tone(x, y).filter(|_| !done[y * wide + x]) else {
                continue;
            };
            let same =
                |x: usize, y: usize, done: &[bool]| tone(x, y) == Some(here) && !done[y * wide + x];
            let across = (x..wide).take_while(|&i| same(i, y, &done)).count();
            let down = (y..tall)
                .take_while(|&j| (x..x + across).all(|i| same(i, j, &done)))
                .count();
            for j in y..y + down {
                done[j * wide + x..j * wide + x + across].fill(true);
            }
            let size = vec2(across as f32, down as f32);
            found.push((vec2(x as f32, y as f32), size, here));
        }
    }
    found
}

/// Every picture made of blocks.
pub struct Sprites {
    invaders: Vec<(Kind, [Sprite; 2])>,
    pub cannon: [Sprite; 2],
    pub ship: Sprite,
    pub mothership: Sprite,
    pub pod: Sprite,
    letters: Vec<(char, Sprite)>,
}

impl Sprites {
    pub fn new() -> Self {
        let kinds = [
            (Kind::Drone, DRONE),
            (Kind::Wasp, WASP),
            (Kind::Eye, EYE),
            (Kind::Splitter, SPLITTER),
            (Kind::Warden, WARDEN),
            (Kind::Hawk, HAWK),
        ];
        let mut invaders: Vec<_> = kinds
            .into_iter()
            .map(|(kind, poses)| (kind, poses.map(Sprite::mirrored)))
            .collect();
        invaders.push((Kind::Shard, SHARD.map(Sprite::whole)));
        Self {
            invaders,
            cannon: CANNON.map(Sprite::mirrored),
            ship: Sprite::mirrored(SHIP),
            mothership: Sprite::mirrored(MOTHERSHIP),
            pod: Sprite::mirrored(POD),
            letters: LETTERS
                .iter()
                .map(|&(letter, plan)| (letter, Sprite::whole(plan)))
                .collect(),
        }
    }

    /// An invader in one of its two poses.
    pub fn invader(&self, kind: Kind, pose: usize) -> &Sprite {
        let found = self.invaders.iter().find(|(k, _)| *k == kind);
        let (_, poses) = found.unwrap_or(&self.invaders[0]);
        &poses[pose % 2]
    }

    pub fn letter(&self, letter: char) -> Option<&Sprite> {
        let found = self.letters.iter().find(|(l, _)| *l == letter);
        found.map(|(_, sprite)| sprite)
    }
}
