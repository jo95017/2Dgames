//! Players made of code, for tests, captures and tuning.
//!
//! A map of each hall is made once, by trying every short move from every place in it. A
//! player then looks a few seconds ahead with the hall as it is now, armour and all, for the
//! quickest way to a bone.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::OnceLock;

use super::halls::{HALLS, MUSEUMS, WIDTH};
use super::keeper::Keeper;
use super::world::{Input, Phase, World};
use crate::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

/// Something short to do, and for how many steps at least. It goes on until the feet are down.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Move {
    input: Input,
    steps: u32,
}

const fn go(across: f32, climb: f32, jump: bool, steps: u32) -> Move {
    Move {
        input: Input {
            across,
            climb,
            jump,
        },
        steps,
    }
}

const MOVES: [Move; 8] = [
    go(-1.0, 0.0, false, 7),
    go(1.0, 0.0, false, 7),
    go(0.0, 1.0, false, 12),
    go(0.0, -1.0, false, 12),
    go(-1.0, 0.0, true, 6),
    go(1.0, 0.0, true, 6),
    go(0.0, 0.0, true, 6),
    WAIT,
];

const WAIT: Move = go(0.0, 0.0, false, 18);

/// The longest that anybody is in the air, and more.
const MOST_STEPS: u32 = 300;

/// How far ahead a player looks, in steps, and how many places at most.
const AHEAD: u32 = 200;
const LOOKS: usize = 100;

/// Whether the keys for a move are still held after this many steps, or nothing if it is done.
fn pressing(it: Move, steps: u32, keeper: &Keeper) -> Option<Input> {
    let resting = keeper.is_standing() || keeper.is_climbing();
    if steps >= it.steps && resting {
        return None;
    }
    Some(Input {
        jump: it.input.jump && steps < it.steps,
        ..it.input
    })
}

/// A place that a player can be, told apart finely enough to find the way.
///
/// For each lift, its height, the way it goes and how long it still waits.
type Place = (i16, i16, [(i16, bool, i16); 2]);

fn place(world: &World) -> Place {
    let at = world.keeper.at;
    let mut lifts = [(0, false, 0); 2];
    for (it, lift) in lifts.iter_mut().zip(&world.lifts) {
        *it = (
            (lift.at.y / 20.0).round() as i16,
            lift.rising,
            (lift.waiting.max(0.0) * 4.0) as i16,
        );
    }
    (
        (at.x / 20.0).round() as i16,
        (at.y / 10.0).round() as i16,
        lifts,
    )
}

/// How many steps it takes from each place to each bone, if nobody is in the way.
type Map = HashMap<Place, [u32; 7]>;

const NEVER: u32 = u32::MAX;

/// The map of the hall that this world is in.
fn map(world: &World) -> &'static Map {
    static MAPS: [[[OnceLock<Map>; HALLS]; MUSEUMS]; 3] =
        [const { [const { [const { OnceLock::new() }; HALLS] }; MUSEUMS] }; 3];
    let kind = usize::from(world.skill.falls) + usize::from(world.skill.lifts);
    MAPS[kind][world.museum - 1][world.hall - 1].get_or_init(|| survey(world))
}

fn survey(world: &World) -> Map {
    let mut start = World::in_museum(world.museum, world.skill.level, 1, world.hall);
    start.open();
    let mut seen: HashMap<Place, usize> = HashMap::from([(place(&start), 0)]);
    // For each place, those it is reached from, with the steps it took.
    let mut from: Vec<Vec<(usize, u32)>> = vec![Vec::new()];
    let mut touches: Vec<(usize, usize, u32)> = Vec::new();
    let mut waiting = VecDeque::from([(0, start)]);
    while let Some((here, world)) = waiting.pop_front() {
        for it in MOVES {
            let mut world = world.clone();
            let (mut steps, mut found) = (0, Vec::new());
            while let Some(input) = pressing(it, steps, &world.keeper) {
                world.open();
                world.step(&input, DT);
                steps += 1;
                let bones = world.bones.iter().enumerate();
                found.extend(bones.filter(|(_, bone)| bone.found).map(|(i, _)| i));
                if world.phase == Phase::Bumped || steps > MOST_STEPS {
                    break;
                }
            }
            if world.phase == Phase::Bumped || steps > MOST_STEPS {
                continue;
            }
            touches.extend(found.into_iter().map(|bone| (here, bone, steps)));
            let next = from.len();
            let there = *seen.entry(place(&world)).or_insert(next);
            if there == next {
                from.push(Vec::new());
                waiting.push_back((there, world));
            }
            from[there].push((here, steps));
        }
    }

    // Back from each bone, by the quickest ways.
    let far: [Vec<u32>; 7] = std::array::from_fn(|bone| {
        let mut far = vec![NEVER; from.len()];
        let mut waiting: BinaryHeap<_> = touches
            .iter()
            .filter(|(_, touched, _)| *touched == bone)
            .map(|&(here, _, steps)| Reverse((steps, here)))
            .collect();
        while let Some(Reverse((steps, here))) = waiting.pop() {
            if steps < far[here] {
                far[here] = steps;
                waiting.extend(
                    from[here]
                        .iter()
                        .map(|&(it, more)| Reverse((steps + more, it))),
                );
            }
        }
        far
    });
    seen.into_iter()
        .map(|(place, i)| (place, std::array::from_fn(|bone| far[bone][i])))
        .collect()
}

/// Steps to the nearest bone that is left.
fn to_go(map: &Map, world: &World) -> u32 {
    let Some(far) = map.get(&place(world)) else {
        // Between the places on the map.
        return 600;
    };
    let left = world.bones.iter().zip(far).filter(|(bone, _)| !bone.found);
    left.map(|(_, &far)| far).min().unwrap_or(0).min(9_000)
}

#[derive(Debug, Clone)]
pub struct Player {
    /// The most seconds spent dithering before each move, and how often it is a wrong one.
    dither: f32,
    slips: f32,
    plan: VecDeque<Move>,
    doing: Option<(Move, u32)>,
    pause: u32,
    /// When a bone was last found, and how many there were.
    luck: (f32, usize),
    /// The time of the step decided last, and what it was.
    decided: Option<(f32, Input)>,
    random: Random,
}

impl Player {
    fn new(seed: u64, dither: f32, slips: f32) -> Self {
        Self {
            dither,
            slips,
            plan: VecDeque::new(),
            doing: None,
            pause: 0,
            luck: (0.0, 0),
            decided: None,
            random: Random::new(seed ^ 0x90_05e),
        }
    }

    /// Looks ahead, and seldom slips.
    pub fn steady(seed: u64) -> Self {
        Self::new(seed, 0.0, 0.0)
    }

    /// Dithers, and often does the wrong thing.
    pub fn clumsy(seed: u64) -> Self {
        Self::new(seed, 0.5, 0.15)
    }

    /// What to press for the next step. Asked again before that step, it says the same.
    pub fn decide(&mut self, world: &World) -> Input {
        if let Some((time, input)) = self.decided
            && time == world.time
        {
            return input;
        }
        let input = self.choose(world);
        self.decided = Some((world.time, input));
        input
    }

    fn choose(&mut self, world: &World) -> Input {
        if world.phase != Phase::Playing {
            self.plan.clear();
            self.doing = None;
            // A press now and then goes on from a dinosaur.
            let tap = world.phase == Phase::Showing && (world.phase_time * 2.0) as u32 % 2 == 1;
            return Input {
                jump: tap,
                ..Input::default()
            };
        }
        if let Some((it, steps)) = self.doing {
            if let Some(input) = pressing(it, steps, &world.keeper) {
                self.doing = Some((it, steps + 1));
                return input;
            }
            self.doing = None;
            self.pause = (self.random.unit() * self.dither / DT) as u32;
        }
        if self.pause > 0 {
            self.pause -= 1;
            return Input::default();
        }
        if self.plan.is_empty() || self.dither > 0.0 || world.goose.is_some() {
            self.plan = look_ahead(world);
        }
        // Whoever has got nowhere for a long time tries something else.
        let found = world.bones.iter().filter(|bone| bone.found).count();
        if found != self.luck.1 {
            self.luck = (world.time, found);
        }
        let lost = world.time - self.luck.0 > 40.0 && world.time % 8.0 < 2.0;
        let slips = if lost { 0.7 } else { self.slips };
        let it = if self.random.unit() < slips {
            MOVES[(self.random.unit() * MOVES.len() as f32) as usize]
        } else {
            self.plan.pop_front().unwrap_or(WAIT)
        };
        self.doing = Some((it, 1));
        pressing(it, 0, &world.keeper).unwrap_or_default()
    }
}

struct Look {
    world: World,
    steps: u32,
    /// What was done to come here, and from which look.
    by: Option<(usize, Move)>,
}

/// The moves that lead to a bone soonest without a bump, or as far toward one as can be seen.
fn look_ahead(world: &World) -> VecDeque<Move> {
    let map = map(world);
    let found = |world: &World| world.bones.iter().filter(|bone| bone.found).count();
    let had = found(world);
    let mut looks = vec![Look {
        world: world.clone(),
        steps: 0,
        by: None,
    }];
    let mut waiting = BinaryHeap::from([Reverse((to_go(map, world), 0))]);
    let mut seen: HashMap<(Place, u32), ()> = HashMap::new();
    let mut best = (0, NEVER);
    for _ in 0..LOOKS {
        let Some(Reverse((cost, here))) = waiting.pop() else {
            break;
        };
        let (steps, done) = {
            let look = &looks[here];
            (
                look.steps,
                found(&look.world) > had || look.world.phase == Phase::Showing,
            )
        };
        if done || steps >= AHEAD {
            best = (here, cost);
            break;
        }
        // Whoever has come nearest without a bump is followed if nobody arrives.
        let nearness = cost - steps + steps / 4;
        if here > 0 && nearness < best.1 {
            best = (here, nearness);
        }
        for it in MOVES {
            let mut world = looks[here].world.clone();
            let mut spent = 0;
            while let Some(input) = pressing(it, spent, &world.keeper) {
                world.step(&input, DT);
                spent += 1;
                if world.phase != Phase::Playing || spent > MOST_STEPS {
                    break;
                }
            }
            if matches!(world.phase, Phase::Bumped | Phase::Over) || spent > MOST_STEPS {
                continue;
            }
            // On a ladder, left and right do nothing. Waiting is a move of its own.
            if it != WAIT && world.keeper.at == looks[here].world.keeper.at {
                continue;
            }
            let steps = steps + spent;
            if seen.insert((place(&world), steps / 10), ()).is_some() {
                continue;
            }
            let more = if found(&world) > had {
                0
            } else {
                to_go(map, &world)
            };
            // Room is kept from armour, for the time after this plan.
            let next = looks.len();
            waiting.push(Reverse((steps + more + crowded(&world), next)));
            looks.push(Look {
                world,
                steps,
                by: Some((here, it)),
            });
        }
    }

    let mut plan = VecDeque::new();
    let mut here = best.0;
    while let Some((before, it)) = looks[here].by {
        plan.push_front(it);
        here = before;
    }
    plan
}

/// A cost for ending up close to armour on the same floor.
fn crowded(world: &World) -> u32 {
    let at = world.keeper.at;
    let near = world
        .armours
        .iter()
        .filter(|it| (it.at.y - at.y).abs() < 50.0)
        .map(|it| (it.at.x - at.x).abs())
        .fold(WIDTH, f32::min);
    if near < 55.0 { 40 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without a fall that hurts, and from wherever the player may have got to.
    #[test]
    fn every_bone_can_be_reached_from_everywhere_in_every_museum() {
        std::thread::scope(|scope| {
            for (museum, level) in (1..=MUSEUMS).flat_map(|it| [(it, 1), (it, 2), (it, 3)]) {
                scope.spawn(move || {
                    for hall in 1..=HALLS {
                        let world = World::in_museum(museum, level, 1, hall);
                        let map = map(&world);
                        assert!(map.contains_key(&place(&world)));
                        for bone in 0..7 {
                            let lost = map.values().filter(|far| far[bone] == NEVER).count();
                            assert_eq!(
                                lost,
                                0,
                                "museum {museum}, skill {level}, {}: bone {} cannot be reached \
                                 from {lost} of {} places",
                                world.hall_name(),
                                bone + 1,
                                map.len(),
                            );
                        }
                    }
                });
            }
        });
    }
}
