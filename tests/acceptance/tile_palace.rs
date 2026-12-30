//! What the player asked for in Tile Palace.
//!
//! The figures here are the promises. How long and how many are settings, in `skill.rs`. The
//! tiles are checked against a second board, written here from the rules alone.

use std::collections::{HashSet, VecDeque};

use retro2d::tile_palace::autopilot::Player;
use retro2d::tile_palace::{Board, Cell, Event, Input, Phase, WALLS, Way, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const WAYS: [Way; 4] = [Way::Up, Way::Down, Way::Left, Way::Right];
const LONGEST: f32 = 14_400.0;

fn slide(way: Way) -> Input {
    Input {
        slide: Some(way),
        ..Input::default()
    }
}

fn click(cell: Cell) -> Input {
    Input {
        click: Some(cell),
        ..Input::default()
    }
}

fn hint() -> Input {
    Input {
        hint: true,
        ..Input::default()
    }
}

/// Waits until the tiles may be moved, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 60 {
        if world.phase == Phase::Sliding || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("the tiles could never be moved: {:?}", world.phase);
}

fn ready(level: u8, seed: u64, wall: usize) -> World {
    let mut world = World::at_wall(level, seed, wall);
    wait(&mut world);
    world.take_events();
    world
}

/// The tiles row by row, with 0 for the gap.
fn tiles(board: &Board) -> Vec<u8> {
    let side = board.side() as i32;
    (0..side * side)
        .map(|i| board.at((i % side, i / side)))
        .collect()
}

fn side_of(tiles: &[u8]) -> usize {
    if tiles.len() == 9 { 3 } else { 4 }
}

/// The tiles in their places, and the gap last.
fn mended(side: usize) -> Vec<u8> {
    let count = side * side;
    (1..count).map(|tile| tile as u8).chain([0]).collect()
}

/// A tile beside the gap goes the way given. None if there is not one.
fn pushed(tiles: &[u8], way: Way) -> Option<Vec<u8>> {
    let side = side_of(tiles);
    let gap = tiles.iter().position(|&tile| tile == 0).unwrap();
    let (x, y) = (gap % side, gap / side);
    let from = match way {
        Way::Up if y + 1 < side => gap + side,
        Way::Down if y > 0 => gap - side,
        Way::Left if x + 1 < side => gap + 1,
        Way::Right if x > 0 => gap - 1,
        _ => return None,
    };
    let mut after = tiles.to_vec();
    after.swap(gap, from);
    Some(after)
}

/// Whether sliding alone can mend these, by counting tiles that are out of order.
fn can_be_mended(tiles: &[u8]) -> bool {
    let side = side_of(tiles);
    let order: Vec<u8> = tiles.iter().copied().filter(|&tile| tile != 0).collect();
    let swaps = (0..order.len())
        .flat_map(|i| (i + 1..order.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| order[i] > order[j])
        .count();
    let gap_row = tiles.iter().position(|&tile| tile == 0).unwrap() / side;
    match side {
        3 => swaps % 2 == 0,
        _ => (swaps + side - 1 - gap_row).is_multiple_of(2),
    }
}

/// The fewest moves that mend a 3x3 wall.
fn fewest(tiles: &[u8]) -> usize {
    let goal = mended(3);
    let mut seen = HashSet::from([tiles.to_vec()]);
    let mut queue = VecDeque::from([(tiles.to_vec(), 0)]);
    while let Some((now, moves)) = queue.pop_front() {
        if now == goal {
            return moves;
        }
        for next in WAYS.iter().filter_map(|&way| pushed(&now, way)) {
            if seen.insert(next.clone()) {
                queue.push_back((next, moves + 1));
            }
        }
    }
    panic!("{tiles:?} cannot be mended");
}

/// How many squares the tiles are from their places, all told. No way home is shorter.
fn astray(tiles: &[u8]) -> usize {
    let side = side_of(tiles);
    tiles
        .iter()
        .enumerate()
        .filter(|&(_, &tile)| tile != 0)
        .map(|(at, &tile)| {
            let home = usize::from(tile) - 1;
            (at % side).abs_diff(home % side) + (at / side).abs_diff(home / side)
        })
        .sum()
}

/// Mends the wall by doing what the hints say. Returns what happened at the end.
fn follow_hints(world: &mut World) -> Vec<Event> {
    for _ in 0..1_000 {
        world.take_events();
        world.step(&hint(), DT);
        let cell = world.hint.expect("no hint was given");
        world.step(&click(cell), DT);
        if world.phase != Phase::Sliding {
            return world.take_events();
        }
    }
    panic!("the hints go on for ever");
}

fn points(events: &[Event]) -> Option<u32> {
    events.iter().find_map(|event| match *event {
        Event::Mended { points } => Some(points),
        _ => None,
    })
}

// --- walls ----------------------------------------------------------------------------

#[test]
fn every_shuffle_can_be_mended_and_none_nearly_is_already() {
    for level in SKILLS {
        for seed in 1..=20 {
            for wall in 1..=WALLS {
                let tiles = tiles(&ready(level, seed, wall).board);
                let name = format!("skill {level}, seed {seed}, wall {wall}: {tiles:?}");
                let mut sorted = tiles.clone();
                sorted.sort();
                assert!(sorted.iter().copied().eq(0..tiles.len() as u8), "{name}");
                assert!(can_be_mended(&tiles), "{name}");
                let least = [5, 12, 16, 16, 16][usize::from(level) - 1];
                assert!(astray(&tiles) >= least || fewest(&tiles) >= least, "{name}");
            }
        }
    }
}

#[test]
fn skill_1_is_lightly_shuffled() {
    for seed in 1..=20 {
        for wall in 1..=WALLS {
            let moves = fewest(&tiles(&ready(1, seed, wall).board));
            assert!(moves <= 14, "seed {seed}, wall {wall}: {moves}");
        }
    }
}

#[test]
fn each_skill_has_its_own_size_and_numbers() {
    for level in SKILLS {
        let world = ready(level, 1, 1);
        assert_eq!(world.board.side(), if level <= 2 { 3 } else { 4 });
        assert_eq!(world.skill.numbers, level <= 3, "skill {level}");
        assert_eq!(world.time_left().is_some(), level == 5, "skill {level}");
        assert_eq!(world.moves_left().is_some(), level >= 3, "skill {level}");
    }
}

// --- sliding --------------------------------------------------------------------------

#[test]
fn an_arrow_slides_the_tile_beside_the_gap_and_nothing_else() {
    for level in SKILLS {
        let mut world = ready(level, 2, 1);
        for step in 0..60 {
            let way = WAYS[(step * 7 / 3) % 4];
            let before = tiles(&world.board);
            let moves = world.moves;
            world.step(&slide(way), DT);
            let after = pushed(&before, way);
            assert_eq!(world.moves, moves + u32::from(after.is_some()));
            assert_eq!(tiles(&world.board), after.unwrap_or(before), "{way:?}");
            if world.phase != Phase::Sliding {
                break;
            }
        }
    }
}

#[test]
fn a_click_slides_only_the_tiles_in_line_with_the_gap() {
    for level in SKILLS {
        let start = ready(level, 3, 1);
        let side = start.board.side() as i32;
        let (gx, gy) = start.board.gap();
        for y in -1..=side {
            for x in -1..=side {
                let mut world = start.clone();
                world.step(&click((x, y)), DT);
                let mut wanted = tiles(&start.board);
                let inside = (0..side).contains(&x) && (0..side).contains(&y);
                let away = (x - gx).abs() + (y - gy).abs();
                let in_line = inside && away > 0 && (x == gx || y == gy);
                if in_line {
                    let way = match (x - gx, y - gy) {
                        (dx, 0) if dx > 0 => Way::Left,
                        (_, 0) => Way::Right,
                        (_, dy) if dy > 0 => Way::Up,
                        _ => Way::Down,
                    };
                    for _ in 0..away {
                        wanted = pushed(&wanted, way).unwrap();
                    }
                }
                assert_eq!(tiles(&world.board), wanted, "skill {level}, {x}, {y}");
                assert_eq!(world.moves > 0, in_line);
            }
        }
    }
}

// --- hints ----------------------------------------------------------------------------

#[test]
fn following_the_hints_always_mends_the_wall() {
    for level in SKILLS {
        for seed in 1..=10 {
            for wall in 1..=WALLS {
                let mut world = ready(level, seed, wall);
                let trowels = world.trowels;
                let events = follow_hints(&mut world);
                let name = format!("skill {level}, seed {seed}, wall {wall}");
                assert!(points(&events).is_some(), "{name}: {events:?}");
                assert_eq!(world.trowels, trowels, "{name}");
            }
        }
    }
}

#[test]
fn the_hints_still_work_after_wandering_off() {
    for level in SKILLS {
        for seed in 1..=10 {
            let mut world = ready(level, seed, 1);
            for step in 0..24 {
                world.step(&slide(WAYS[(step * 5 + seed as usize) % 7 % 4]), DT);
            }
            if world.phase == Phase::Sliding {
                assert!(points(&follow_hints(&mut world)).is_some());
            }
        }
    }
}

#[test]
fn hints_cost_points_but_never_a_trowel_and_are_free_at_skill_1() {
    for level in SKILLS {
        let earned = |hints: usize| {
            let mut world = ready(level, 4, 1);
            let mut guide = world.clone();
            let trowels = world.trowels;
            let mut asked = 0;
            while world.phase == Phase::Sliding {
                guide.step(&hint(), DT);
                let cell = guide.hint.unwrap();
                guide.step(&click(cell), DT);
                if asked < hints {
                    world.step(&hint(), DT);
                    asked += 1;
                }
                world.step(&click(cell), DT);
            }
            assert_eq!(world.trowels, trowels, "skill {level}");
            points(&world.take_events()).unwrap()
        };
        let (none, some) = (earned(0), earned(4));
        if level == 1 {
            assert_eq!(none, some);
        } else {
            assert!(none > some, "skill {level}: {none} and {some}");
        }
        assert!(earned(1_000) > 0, "skill {level}");
    }
}

// --- points and trowels ---------------------------------------------------------------

#[test]
fn fewer_moves_are_worth_more() {
    for level in SKILLS {
        let earned = |wasted: usize| {
            let mut world = ready(level, 5, 1);
            let mut guide = world.clone();
            let way = *WAYS
                .iter()
                .find(|&&way| pushed(&tiles(&world.board), way).is_some())
                .unwrap();
            let back = match way {
                Way::Up => Way::Down,
                Way::Down => Way::Up,
                Way::Left => Way::Right,
                Way::Right => Way::Left,
            };
            for _ in 0..wasted {
                world.step(&slide(way), DT);
                world.step(&slide(back), DT);
            }
            while world.phase == Phase::Sliding {
                guide.step(&hint(), DT);
                let cell = guide.hint.unwrap();
                guide.step(&click(cell), DT);
                world.step(&click(cell), DT);
            }
            points(&world.take_events()).unwrap()
        };
        assert!(earned(0) > earned(6), "skill {level}");
        assert!(earned(6) > 0, "skill {level}");
    }
}

/// Goes to and fro until the wall is taken away, or for `most` moves.
fn dither(world: &mut World, most: usize) {
    let number = world.number;
    for step in 0..most {
        if world.phase != Phase::Sliding || world.number != number {
            return;
        }
        let (x, _) = world.board.gap();
        let first = if x == 0 { Way::Left } else { Way::Right };
        let second = if x == 0 { Way::Right } else { Way::Left };
        world.step(&slide(if step % 2 == 0 { first } else { second }), DT);
        assert_ne!(world.phase, Phase::Mended);
    }
}

#[test]
fn running_out_of_moves_costs_one_trowel_and_shuffles_again() {
    for level in 3..=5 {
        let mut world = ready(level, 6, 2);
        let mut trowels = world.trowels;
        assert!(trowels > 0);
        while trowels > 0 {
            let before = tiles(&world.board);
            // Generous: far more than the hints would need.
            assert!(world.moves_left().unwrap() > 150, "skill {level}");
            dither(&mut world, 10_000);
            trowels -= 1;
            assert_eq!(world.trowels, trowels, "skill {level}");
            wait(&mut world);
            if trowels > 0 {
                assert_eq!((world.number, world.moves), (2, 0));
                assert_ne!(tiles(&world.board), before, "the same shuffle");
            }
        }
        assert_eq!(world.phase, Phase::Lost, "skill {level}");
    }
}

#[test]
fn moves_are_unlimited_at_skills_1_and_2() {
    for level in 1..=2 {
        let mut world = ready(level, 7, 1);
        let trowels = world.trowels;
        dither(&mut world, 5_000);
        assert_eq!((world.trowels, world.phase), (trowels, Phase::Sliding));
        assert!(points(&follow_hints(&mut world)).is_some());
    }
}

#[test]
fn only_skill_5_has_a_clock() {
    for level in SKILLS {
        let mut world = ready(level, 8, 1);
        let trowels = world.trowels;
        for _ in 0..60 * 900 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.trowels < trowels, level == 5, "skill {level}");
        assert_eq!(world.score, 0);
    }
}

// --- whole games ----------------------------------------------------------------------

/// Plays a whole game, showing it to `watch` after every step.
fn play(player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World)) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        world.take_events();
        watch(&world);
    }
    world
}

#[test]
fn six_walls_with_a_picture_each_make_a_game() {
    assert_eq!(WALLS, 6);
    let mut pictures = HashSet::new();
    let world = play(Player::steady(1, 1), 1, 1, |world| {
        pictures.insert(world.picture());
    });
    assert_eq!((pictures.len(), world.phase), (6, Phase::Won));
}

#[test]
fn a_steady_player_can_win_at_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                play(Player::steady(level, seed), level, seed, |_| {}).phase == Phase::Won
            })
            .count();
        assert!(won >= 6, "skill {level}: won {won} of 12");
    }
}

#[test]
fn a_slow_and_clumsy_player_wins_at_skill_1() {
    for seed in 1..=12 {
        let world = play(Player::clumsy(seed), 1, seed, |_| {});
        assert_eq!(world.phase, Phase::Won, "seed {seed}");
    }
}

#[test]
fn doing_nothing_or_pressing_one_key_never_wins_and_never_scores() {
    for level in SKILLS {
        let ways = WAYS.map(slide);
        for input in ways.into_iter().chain([hint(), Input::default()]) {
            let mut world = World::new(level, 1);
            for step in 0..60 * 300 {
                let pressed = if step % 15 == 0 {
                    input
                } else {
                    Input::default()
                };
                world.step(&pressed, DT);
                world.take_events();
            }
            assert_ne!(world.phase, Phase::Won, "skill {level}, {input:?}");
            assert_eq!(world.score, 0, "skill {level}, {input:?}");
        }
    }
}
