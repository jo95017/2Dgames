//! What the player asked for in Robot Orders.
//!
//! The figures here are the promises. How large, how long and how many are settings, in
//! `skill.rs`. The robot is checked against a second one, written here from the rules alone.

use std::collections::{HashSet, VecDeque};

use retro2d::robot_orders::autopilot::Player;
use retro2d::robot_orders::{Cell, Edit, Event, Input, Order, Phase, ROOMS, Room, Way, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 7_200.0;

type Lists = [Vec<Order>; 2];

fn edit(world: &mut World, edit: Edit) {
    world.step(&Input { edit: Some(edit) }, DT);
}

/// Waits until a list may be written, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 600 {
        if world.phase == Phase::Writing || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("no list could ever be written: {:?}", world.phase);
}

fn ready(level: u8, seed: u64, room: usize) -> World {
    let mut world = World::at_room(level, seed, room);
    wait(&mut world);
    world.take_events();
    world
}

/// Writes both lists as a player would, in place of whatever is there.
fn write(world: &mut World, lists: &Lists) {
    for (which, orders) in lists.iter().enumerate() {
        if which == 1 && world.spaces()[1] == 0 {
            assert!(orders.is_empty());
            continue;
        }
        edit(world, Edit::Pick(which, 0));
        edit(world, Edit::Clear);
        for &order in orders {
            edit(world, Edit::Add(order));
        }
    }
    assert_eq!(world.lists, *lists, "the lists were not written as given");
}

/// Sends the robot off and waits for the end of it. Returns what happened.
fn go(world: &mut World) -> Vec<Event> {
    world.take_events();
    edit(world, Edit::Go);
    assert_eq!(world.phase, Phase::Running, "it did not set off");
    while world.phase == Phase::Running {
        world.step(&Input::default(), DT);
    }
    let events = world.take_events();
    wait(world);
    events
}

fn charged(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, Event::Charged { .. }))
}

fn only(orders: &[Order]) -> Lists {
    [orders.to_vec(), Vec::new()]
}

/// A list that can never do any good: it goes into the wall behind or beside the start.
fn useless(world: &World) -> Lists {
    let turns = [Order::TurnLeft, Order::TurnRight];
    if world.orders().contains(&Order::TurnLeft) {
        return only(&turns);
    }
    let pairs = [
        [Order::Up, Order::Down],
        [Order::Down, Order::Up],
        [Order::Left, Order::Right],
        [Order::Right, Order::Left],
    ];
    let pair = pairs
        .into_iter()
        .find(|pair| !finishes(&world.room, &only(pair)))
        .unwrap();
    only(&pair)
}

// --- a second robot -------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash)]
struct Twin {
    at: Cell,
    way: Way,
    bolts: Vec<Cell>,
    pressed: Vec<bool>,
}

fn turned(way: Way, right: bool) -> Way {
    let round = [Way::Up, Way::Right, Way::Down, Way::Left];
    let now = round.iter().position(|&w| w == way).unwrap();
    round[(now + if right { 1 } else { 3 }) % 4]
}

impl Twin {
    fn new(room: &Room) -> Self {
        Self {
            at: room.start,
            way: room.facing,
            bolts: room.bolts.clone(),
            pressed: vec![false; room.doors.len()],
        }
    }

    /// Does one order. False if it runs into something.
    fn obey(&mut self, room: &Room, order: Order) -> bool {
        let go = match order {
            Order::TurnLeft | Order::TurnRight => {
                self.way = turned(self.way, order == Order::TurnRight);
                return true;
            }
            Order::Forward => self.way,
            Order::Up => Way::Up,
            Order::Down => Way::Down,
            Order::Left => Way::Left,
            Order::Right => Way::Right,
            _ => unreachable!("not something to do"),
        };
        self.way = go;
        let (x, y) = self.at;
        let next = match go {
            Way::Up => (x, y - 1),
            Way::Down => (x, y + 1),
            Way::Left => (x - 1, y),
            Way::Right => (x + 1, y),
        };
        let shut = room
            .doors
            .iter()
            .zip(&self.pressed)
            .any(|(door, &open)| door.at == next && !open);
        if !room.is_floor(next) || shut {
            return false;
        }
        self.at = next;
        self.bolts.retain(|&bolt| bolt != next);
        for (door, open) in room.doors.iter().zip(&mut self.pressed) {
            *open |= door.switch == next;
        }
        true
    }

    fn is_done(&self, room: &Room) -> bool {
        self.at == room.charger && self.bolts.is_empty()
    }
}

/// The orders to do, one after another, with every Repeat and Call written out.
fn spelt_out(lists: &Lists, which: usize) -> Vec<Order> {
    fn block(lists: &Lists, orders: &[Order]) -> Vec<Order> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < orders.len() {
            match orders[i] {
                Order::Repeat(times) => {
                    let mut depth = 1;
                    let mut end = i + 1;
                    while end < orders.len() {
                        match orders[end] {
                            Order::Repeat(_) => depth += 1,
                            Order::End => depth -= 1,
                            _ => {}
                        }
                        if depth == 0 {
                            break;
                        }
                        end += 1;
                    }
                    let inside = block(lists, &orders[i + 1..end]);
                    for _ in 0..times {
                        out.extend(&inside);
                    }
                    i = end;
                }
                Order::Call => out.extend(spelt_out(lists, 1)),
                Order::End => {}
                order => out.push(order),
            }
            i += 1;
        }
        out
    }
    block(lists, &lists[which])
}

/// Where the lists take the second robot, and whether it gets there.
fn trace(room: &Room, lists: &Lists) -> (Vec<(Cell, Way)>, bool) {
    let mut twin = Twin::new(room);
    let mut places = Vec::new();
    for order in spelt_out(lists, 0) {
        if !twin.obey(room, order) {
            return (places, false);
        }
        places.push((twin.at, twin.way));
        if twin.is_done(room) {
            return (places, true);
        }
    }
    (places, false)
}

fn finishes(room: &Room, lists: &Lists) -> bool {
    trace(room, lists).1
}

/// The fewest plain orders that finish a room, with no Repeat and no Call.
fn fewest(room: &Room, orders: &[Order]) -> Option<usize> {
    let plain: Vec<Order> = orders
        .iter()
        .copied()
        .filter(|order| !matches!(order, Order::Repeat(_) | Order::End | Order::Call))
        .collect();
    let start = Twin::new(room);
    let mut seen = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((twin, count)) = queue.pop_front() {
        for &order in &plain {
            let mut next = twin.clone();
            if !next.obey(room, order) {
                continue;
            }
            if next.is_done(room) {
                return Some(count + 1);
            }
            if seen.insert(next.clone()) {
                queue.push_back((next, count + 1));
            }
        }
    }
    None
}

// --- rooms ----------------------------------------------------------------------------

#[test]
fn every_room_can_be_solved_with_the_orders_and_spaces_given() {
    for level in SKILLS {
        for seed in 1..=8 {
            for number in 1..=ROOMS {
                let name = format!("skill {level}, seed {seed}, room {number}");
                let mut world = ready(level, seed, number);
                let answer = world.answer().clone();
                for (list, spaces) in answer.iter().zip(world.spaces()) {
                    assert!(list.len() <= spaces, "{name}: too long");
                }
                for order in answer.iter().flatten() {
                    let given = world.orders().iter().any(|given| {
                        std::mem::discriminant(given) == std::mem::discriminant(order)
                    });
                    assert!(given || *order == Order::End, "{name}: {order:?}");
                }
                assert!(finishes(&world.room, &answer), "{name}: wrong answer");
                write(&mut world, &answer);
                assert!(charged(&go(&mut world)), "{name}: the robot failed");
            }
        }
    }
}

#[test]
fn skill_4_rooms_cannot_be_solved_without_repeat() {
    for seed in 1..=12 {
        for number in 1..=ROOMS {
            let world = ready(4, seed, number);
            let fewest = fewest(&world.room, world.orders()).unwrap();
            let spaces = world.spaces()[0];
            assert!(
                fewest > spaces,
                "seed {seed}, room {number}: {fewest} in {spaces}"
            );
            assert_eq!(world.spaces()[1], 0, "a second list at skill 4");
        }
    }
}

#[test]
fn each_skill_gives_its_own_orders() {
    let arrows = [Order::Up, Order::Down, Order::Left, Order::Right];
    let turns = [Order::Forward, Order::TurnLeft, Order::TurnRight];
    for level in SKILLS {
        let world = ready(level, 1, 1);
        let given = |order: &Order| world.orders().contains(order);
        assert_eq!(arrows.iter().all(given), level <= 2);
        assert_eq!(arrows.iter().any(given), level <= 2);
        assert_eq!(turns.iter().all(given), level >= 3);
        assert_eq!(turns.iter().any(given), level >= 3);
        let repeat = |order: &Order| matches!(order, Order::Repeat(_));
        assert_eq!(world.orders().iter().any(repeat), level >= 4);
        assert_eq!(given(&Order::Call), level == 5);
        assert_eq!(world.spaces()[1] > 0, level == 5);
    }
}

#[test]
fn there_are_bolts_from_skill_2_and_doors_at_skill_5() {
    for level in SKILLS {
        for number in 1..=ROOMS {
            let room = ready(level, 3, number).room.clone();
            assert_eq!(!room.bolts.is_empty(), level >= 2, "skill {level}");
            assert_eq!(!room.doors.is_empty(), level == 5, "skill {level}");
        }
    }
}

// --- the robot ------------------------------------------------------------------------

/// Lists made at random from the orders given, as long as there is room for.
fn scribble(world: &World, seed: u64) -> Lists {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut pick = |count: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 20) as usize % count
    };
    let mut lists = [Vec::new(), Vec::new()];
    for (which, list) in lists.iter_mut().enumerate() {
        let spaces = world.spaces()[which];
        while list.len() < spaces {
            match world.orders()[pick(world.orders().len())] {
                Order::Repeat(_) => {
                    if list.len() + 3 > spaces {
                        break;
                    }
                    let inside = [Order::Forward, Order::TurnLeft, Order::TurnRight][pick(3)];
                    list.extend([Order::Repeat(2 + pick(3) as u8), inside, Order::End]);
                }
                Order::Call if which == 1 => {}
                order => list.push(order),
            }
        }
    }
    lists
}

#[test]
fn the_robot_follows_the_list_exactly() {
    for level in SKILLS {
        for seed in 1..=40 {
            let mut world = ready(level, seed, 1 + seed as usize % ROOMS);
            let lists = scribble(&world, seed);
            write(&mut world, &lists);
            let (places, done) = trace(&world.room, &lists);
            let events = go(&mut world);
            let went: Vec<(Cell, Way)> = events
                .iter()
                .filter_map(|event| match *event {
                    Event::Did { at, way, .. } => Some((at, way)),
                    _ => None,
                })
                .collect();
            assert_eq!(went, places, "skill {level}, seed {seed}: {lists:?}");
            assert_eq!(charged(&events), done);
        }
    }
}

#[test]
fn the_order_being_carried_out_is_the_one_that_lights_up() {
    for level in SKILLS {
        let mut world = ready(level, 2, 1);
        let answer = world.answer().clone();
        write(&mut world, &answer);
        let mut lit = Vec::new();
        edit(&mut world, Edit::Go);
        while world.phase == Phase::Running {
            let (list, index) = world.running().expect("nothing is lit");
            for event in world.take_events() {
                if let Event::Did { order, .. } = event {
                    assert_eq!(world.lists[list][index], order, "skill {level}");
                    lit.push(order);
                }
            }
            world.step(&Input::default(), DT);
        }
        let plain = spelt_out(&answer, 0);
        assert_eq!(lit, plain[..lit.len()], "skill {level}");
        assert!(world.running().is_none());
    }
}

#[test]
fn the_charger_is_not_enough_without_the_bolts() {
    let mut tested = 0;
    for level in 2..=5 {
        for seed in 1..=30 {
            let mut world = ready(level, seed, 2);
            let mut bare = world.room.clone();
            bare.bolts.clear();
            // A way straight to the charger that leaves a bolt behind.
            let Some(way) = shortest(&bare, world.orders()) else {
                continue;
            };
            let lists = only(&way);
            if way.len() > world.spaces()[0] || finishes(&world.room, &lists) {
                continue;
            }
            write(&mut world, &lists);
            assert!(!charged(&go(&mut world)), "skill {level}, seed {seed}");
            tested += 1;
        }
    }
    assert!(tested > 5, "only {tested} rooms tested it");
}

/// The shortest plain list that finishes a room.
fn shortest(room: &Room, orders: &[Order]) -> Option<Vec<Order>> {
    let start = Twin::new(room);
    let mut seen = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, Vec::new())]);
    while let Some((twin, list)) = queue.pop_front() {
        for &order in orders {
            if matches!(order, Order::Repeat(_) | Order::End | Order::Call) {
                continue;
            }
            let mut next = twin.clone();
            if !next.obey(room, order) {
                continue;
            }
            let mut longer = list.clone();
            longer.push(order);
            if next.is_done(room) {
                return Some(longer);
            }
            if seen.insert(next.clone()) {
                queue.push_back((next, longer));
            }
        }
    }
    None
}

// --- going wrong ----------------------------------------------------------------------

#[test]
fn the_list_survives_a_failure_and_the_robot_goes_back() {
    for level in SKILLS {
        let mut world = ready(level, 4, 3);
        let lists = useless(&world);
        let room = world.room.clone();
        write(&mut world, &lists);
        let events = go(&mut world);
        assert!(!charged(&events));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::SatDown { .. }))
        );
        assert_eq!(world.phase, Phase::Writing);
        assert_eq!(world.lists, lists, "skill {level}");
        assert_eq!(world.room, room, "skill {level}: another room");
        assert_eq!((world.robot.at, world.robot.way), (room.start, room.facing));
        assert_eq!(world.bolts_left(), room.bolts, "skill {level}");
    }
}

#[test]
fn tries_are_unlimited_at_skill_1() {
    let mut world = ready(1, 1, 1);
    assert_eq!(world.tries_left(), None);
    let (room, batteries) = (world.room.clone(), world.batteries);
    let lists = useless(&world);
    write(&mut world, &lists);
    for _ in 0..40 {
        go(&mut world);
    }
    assert_eq!((&world.room, world.batteries), (&room, batteries));
    let answer = world.answer().clone();
    write(&mut world, &answer);
    assert!(charged(&go(&mut world)));
}

#[test]
fn from_skill_2_running_out_of_tries_costs_a_battery_and_brings_a_different_room() {
    for level in 2..=5 {
        let mut world = ready(level, 5, 2);
        let mut batteries = world.batteries;
        assert!(batteries > 0);
        while batteries > 0 {
            let room = world.room.clone();
            let tries = world.tries_left().expect("tries are limited");
            assert!(tries > 1);
            let lists = useless(&world);
            write(&mut world, &lists);
            for left in (0..tries).rev() {
                assert_eq!(world.batteries, batteries, "skill {level}: too soon");
                go(&mut world);
                if left > 0 {
                    assert_eq!(world.tries_left(), Some(left));
                }
            }
            batteries -= 1;
            assert_eq!(world.batteries, batteries, "skill {level}");
            assert_eq!(world.number, 2);
            if batteries > 0 {
                assert_ne!(world.room, room, "skill {level}: the same room again");
                assert_eq!(world.tries_left(), Some(tries));
                assert!(world.lists.iter().all(Vec::is_empty));
            }
        }
        wait(&mut world);
        assert_eq!(world.phase, Phase::Lost, "skill {level}");
    }
}

#[test]
fn there_is_no_clock_at_any_skill() {
    for level in SKILLS {
        let mut world = ready(level, 1, 1);
        let before = (world.room.clone(), world.batteries, world.tries_left());
        for _ in 0..60 * 900 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.phase, Phase::Writing, "skill {level}");
        let after = (world.room.clone(), world.batteries, world.tries_left());
        assert_eq!(before, after, "skill {level}");
        assert_eq!(world.score, 0);
    }
}

// --- points ---------------------------------------------------------------------------

#[test]
fn fewer_tries_are_worth_more() {
    for level in SKILLS {
        let earned = |failures: u32| {
            let mut world = ready(level, 6, 1);
            let (bad, good) = (useless(&world), world.answer().clone());
            for _ in 0..failures {
                write(&mut world, &bad);
                go(&mut world);
            }
            write(&mut world, &good);
            go(&mut world);
            world.score
        };
        assert!(earned(0) > earned(1), "skill {level}");
        assert!(earned(1) > earned(2), "skill {level}");
        assert!(earned(2) > 0, "skill {level}");
    }
}

#[test]
fn a_shorter_list_is_worth_more() {
    let mut tested = 0;
    for level in [1, 2, 3] {
        for seed in 1..=10 {
            let earned = |padded: bool| {
                let mut world = ready(level, seed, 1);
                let mut lists = world.answer().clone();
                if padded {
                    // After the end, so it changes nothing but the length.
                    lists[0].push(world.orders()[0]);
                }
                if lists[0].len() > world.spaces()[0] {
                    return None;
                }
                write(&mut world, &lists);
                assert!(charged(&go(&mut world)));
                Some(world.score)
            };
            let (Some(short), Some(long)) = (earned(false), earned(true)) else {
                continue;
            };
            assert!(short > long, "skill {level}, seed {seed}");
            tested += 1;
        }
    }
    assert!(tested >= 10, "only {tested} rooms tested it");
}

// --- whole games ----------------------------------------------------------------------

/// Plays a whole game, showing the events to `watch` after every step.
fn play(player: Player, level: u8, seed: u64, mut watch: impl FnMut(&[Event])) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        watch(&world.take_events());
    }
    world
}

#[test]
fn ten_rooms_make_a_game() {
    assert_eq!(ROOMS, 10);
    let mut rooms = 0;
    let world = play(Player::steady(1, 1), 1, 1, |events| {
        rooms += usize::from(charged(events));
    });
    assert_eq!((rooms, world.phase), (10, Phase::Won));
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
        let orders = World::new(level, 1).orders().to_vec();
        let keys = orders
            .into_iter()
            .map(Edit::Add)
            .chain([Edit::Go, Edit::Rub, Edit::Clear])
            .map(Some)
            .chain([None]);
        for key in keys {
            let mut world = World::new(level, 1);
            for step in 0..60 * 300 {
                let edit = key.filter(|_| step % 15 == 0);
                world.step(&Input { edit }, DT);
                world.take_events();
            }
            assert_ne!(world.phase, Phase::Won, "skill {level}, {key:?}");
            assert_eq!(world.score, 0, "skill {level}, {key:?}");
        }
    }
}
