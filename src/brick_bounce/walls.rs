//! The nine walls, in order. Each is a picture made of bricks.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};

use super::bricks::{Brick, Kind};
use super::skill::Skill;

pub const WALLS: usize = 9;

pub const WALL_NAMES: [&str; WALLS] = [
    "FIRST LIGHT",
    "VIADUCT",
    "FUSES",
    "TIDE",
    "GATEHOUSE",
    "CLOCKWORK",
    "SKYLINE",
    "LIFT SHAFTS",
    "THE VAULT",
];

/// The middle of the vault's door.
pub const VAULT: Vec2 = vec2(640.0, 268.0);

/// Half a brick on the grid, and the grid: 12 across from the first brick's middle.
const HALF: Vec2 = vec2(34.0, 14.0);
const FIRST: Vec2 = vec2(227.5, 98.0);
const PITCH: Vec2 = vec2(75.0, 35.0);

/// The bricks of a wall, from 1 to [`WALLS`].
pub fn build(wall: usize, skill: &Skill) -> Vec<Brick> {
    let mut bricks = match wall {
        1 => first_light(),
        2 => grid(skill, &VIADUCT),
        3 => fuses(),
        4 => tide(skill),
        5 => grid(skill, &GATEHOUSE),
        6 => clockwork(skill),
        7 => skyline(skill),
        8 => lift_shafts(skill),
        _ => vault(skill),
    };
    for (id, brick) in bricks.iter_mut().enumerate() {
        brick.id = id;
    }
    bricks
}

/// Letters are plain glass of four colours. T is tough, * bursts and # never breaks.
const VIADUCT: [&str; 5] = [
    "aaa.aaaa.aaa",
    "bTTbb**bbTTb",
    "b..bb..bb..b",
    "c..cc..cc..c",
    "d..........d",
];

const GATEHOUSE: [&str; 7] = [
    ".aa#.bb.#aa.",
    ".aa#.bb.#aa.",
    ".dd#*cc*#dd.",
    ".aa#.cc.#aa.",
    ".aa#.bb.#aa.",
    "............",
    ".TT..TT..TT.",
];

fn cell(across: f32, down: f32) -> Vec2 {
    FIRST + PITCH * vec2(across, down)
}

fn grid(skill: &Skill, rows: &[&str]) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for (down, row) in rows.iter().enumerate() {
        for (across, mark) in row.bytes().enumerate() {
            let at = cell(across as f32, down as f32);
            let colour = down as u8 % 4;
            bricks.push(match mark {
                b'a'..=b'd' => Brick::new(at, HALF, mark - b'a'),
                b'T' => Brick::new(at, HALF, colour).kind(Kind::Tough, skill.tough),
                b'*' => Brick::new(at, HALF, colour).kind(Kind::Burst, 1),
                b'#' => Brick::new(at, HALF, colour).kind(Kind::Solid, 1),
                _ => continue,
            });
        }
    }
    bricks
}

/// A rising sun, with three rings of rays.
fn first_light() -> Vec<Brick> {
    let sun = vec2(640.0, 392.0);
    let mut bricks = vec![Brick::round(sun, 42.0, 0)];
    for (ring, (radius, count)) in [(128.0, 5), (208.0, 9), (290.0, 13)]
        .into_iter()
        .enumerate()
    {
        for k in 0..count {
            let angle = PI * k as f32 / (count - 1) as f32;
            let at = sun - vec2(angle.cos() * 1.15, angle.sin()) * radius;
            bricks.push(Brick::new(at, vec2(31.0, 14.0), ring as u8 + 1));
        }
    }
    bricks
}

/// Two cords plaited together, two bricks thick, with a charge wherever they cross and
/// wherever they swing widest.
fn fuses() -> Vec<Brick> {
    let mut bricks = Vec::new();
    for k in 0..13 {
        let middle = vec2(640.0 + (k as f32 - 6.0) * 71.0, 242.0);
        let swing = 80.0 * (k as f32 * PI / 4.0).sin();
        for (cord, way) in [(0, 1.0), (1, -1.0)] {
            let inner = Brick::new(middle + vec2(0.0, swing * way), vec2(32.0, 15.0), cord);
            let outward = way * if swing < -0.1 { -1.0 } else { 1.0 };
            let outer = Brick::new(inner.at + vec2(0.0, 37.0 * outward), inner.half, cord + 2);
            bricks.push(outer);
            match k % 4 {
                // Where they cross, both cords share one charge.
                0 if cord == 1 => {}
                0 | 2 => bricks.push(inner.kind(Kind::Burst, 1)),
                _ => bricks.push(inner),
            }
        }
    }
    bricks
}

/// Four waves that slide past one another, over three buoys that burst.
fn tide(skill: &Skill) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for row in 0..4_u8 {
        for k in 0..8 {
            let swell = (k as f32 * 0.9 + f32::from(row) * 1.6).sin();
            let at = vec2(
                640.0 + (k as f32 - 3.5) * 84.0,
                112.0 + 66.0 * f32::from(row) + 14.0 * swell,
            );
            let way = if row % 2 == 0 { 1.0 } else { -1.0 };
            let brick = Brick::new(at, vec2(36.0, 14.0), row);
            let brick = if (k + usize::from(row)).is_multiple_of(4) {
                brick.kind(Kind::Tough, skill.tough)
            } else {
                brick
            };
            let period = 7.5 + 1.5 * f32::from(row);
            bricks.push(brick.sliding(vec2(74.0 * way, 0.0), period, 0.0));
        }
    }
    for k in 0..3 {
        let at = vec2(640.0 + (k as f32 - 1.0) * 270.0, 408.0);
        let buoy = Brick::round(at, 22.0, 3).kind(Kind::Burst, 1);
        bricks.push(buoy.sliding(vec2(0.0, 16.0), 4.0, k as f32 / 3.0));
    }
    bricks
}

/// Two wheels in two rings, turning opposite ways about tough hubs.
fn clockwork(skill: &Skill) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for (side, x) in [(1.0, 432.0), (-1.0, 848.0)] {
        let hub = vec2(x, 262.0);
        bricks.push(Brick::round(hub, 34.0, 0).kind(Kind::Tough, skill.tough));
        for k in 0..7 {
            let angle = TAU * k as f32 / 7.0;
            let tooth = Brick::round(hub, 20.0, 1);
            bricks.push(tooth.orbiting(hub, 96.0, -0.5 * side, angle));
        }
        for k in 0..12 {
            let angle = TAU * k as f32 / 12.0;
            let tooth = Brick::round(hub, 21.0, if k % 2 == 0 { 2 } else { 3 });
            let tooth = if k % 4 == 0 {
                tooth.kind(Kind::Burst, 1)
            } else {
                tooth
            };
            bricks.push(tooth.orbiting(hub, 168.0, 0.32 * side, angle));
        }
    }
    bricks
}

/// Towers of lit windows, under a moon and two late trams on a wire.
fn skyline(skill: &Skill) -> Vec<Brick> {
    const FLOORS: [usize; 12] = [4, 3, 0, 6, 5, 0, 7, 0, 5, 6, 0, 4];
    let mut bricks = Vec::new();
    for (across, floors) in FLOORS.into_iter().enumerate() {
        for floor in 0..floors {
            let at = cell(across as f32, 9.0 - floor as f32);
            let brick = Brick::new(at, HALF, (across % 3) as u8);
            bricks.push(if floor + 1 == floors && floors > 5 {
                brick.kind(Kind::Tough, skill.tough)
            } else if floor == 1 && floors > 4 {
                brick.kind(Kind::Burst, 1)
            } else {
                brick
            });
        }
    }
    let moon = Brick::round(vec2(300.0, 150.0), 38.0, 3).kind(Kind::Tough, skill.tough);
    bricks.push(moon);
    for (x, phase) in [(500.0, 0.0), (900.0, 0.5)] {
        let tram = Brick::new(vec2(x, 82.0), vec2(40.0, 14.0), 3);
        bricks.push(tram.sliding(vec2(150.0, 0.0), 9.0, phase));
    }
    bricks
}

/// Seven shafts of rising and falling cages, over two shutters that never break.
fn lift_shafts(skill: &Skill) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for shaft in 0..7_u8 {
        let x = 640.0 + (f32::from(shaft) - 3.0) * 128.0;
        for cage in 0..4_u8 {
            let at = vec2(x, 134.0 + 42.0 * f32::from(cage));
            let brick = Brick::new(at, vec2(40.0, 15.0), shaft % 3);
            let brick = match (cage, shaft % 2) {
                (3, 0) => brick.kind(Kind::Tough, skill.tough),
                (1, 1) => brick.kind(Kind::Burst, 1),
                _ => brick,
            };
            let phase = f32::from(shaft) / 7.0 * 2.0;
            bricks.push(brick.sliding(vec2(0.0, 50.0), 6.5, phase));
        }
    }
    for k in 0..6 {
        let at = vec2(640.0 + (k as f32 - 2.5) * 128.0, 372.0);
        bricks.push(Brick::round(at, 19.0, 3));
    }
    for (x, phase) in [(420.0, 0.0), (860.0, 0.5)] {
        let shutter = Brick::new(vec2(x, 438.0), vec2(62.0, 10.0), 0).kind(Kind::Solid, 1);
        bricks.push(shutter.sliding(vec2(150.0, 0.0), 11.0, phase));
    }
    bricks
}

/// A great round door: bolts and a ring of studs, then a second ring, then its heart.
fn vault(skill: &Skill) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for x in [250.0, 326.0, 954.0, 1030.0] {
        for k in 0..4 {
            let at = vec2(x, VAULT.y + (k as f32 - 1.5) * 62.0);
            let bolt = Brick::new(at, vec2(34.0, 17.0), 2);
            bricks.push(if (326.0..=954.0).contains(&x) && k % 3 == 0 {
                bolt.kind(Kind::Burst, 1)
            } else {
                bolt
            });
        }
    }
    for k in 0..12 {
        let stud = Brick::round(VAULT, 21.0, 1);
        let stud = if k % 3 == 0 {
            stud.kind(Kind::Tough, skill.tough)
        } else {
            stud
        };
        bricks.push(stud.orbiting(VAULT, 190.0, 0.28, TAU * k as f32 / 12.0));
    }
    for k in 0..7 {
        let stud = Brick {
            lock: 1,
            ..Brick::round(VAULT, 21.0, 0).kind(Kind::Tough, 2)
        };
        bricks.push(stud.orbiting(VAULT, 116.0, -0.45, TAU * k as f32 / 7.0));
    }
    bricks.push(Brick {
        lock: 2,
        ..Brick::round(VAULT, 54.0, 3).kind(Kind::Core, skill.core)
    });
    bricks
}
