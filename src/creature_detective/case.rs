//! Making a case: which animals are on the wall, and which questions are on offer.

use super::facts::{self, Answer};
use super::skill::Skill;
use crate::shared::random::Random;

#[derive(Debug, Clone)]
pub(super) struct Case {
    pub animals: Vec<usize>,
    pub offered: Vec<usize>,
    /// Questions that are enough to tell any one of the animals for certain.
    pub enough: u32,
}

impl Case {
    pub fn new(skill: &Skill, random: &mut Random) -> Self {
        loop {
            let Some(animals) = gather(skill, random) else {
                continue;
            };
            if let Some(offered) = choose(skill, &animals, random) {
                let enough = depth(&animals, &offered);
                return Self {
                    animals,
                    offered,
                    enough,
                };
            }
        }
    }
}

fn pick<T: Copy>(from: &[T], random: &mut Random) -> T {
    from[(random.unit() * from.len() as f32) as usize]
}

/// A bit for each question that is asked at this skill.
fn suited(skill: &Skill) -> u128 {
    let questions = facts::questions().iter().enumerate();
    questions
        .filter(|(_, question)| question.level <= skill.level)
        .map(|(i, _)| 1 << i)
        .sum()
}

/// Whether the questions that are clear for every one of these animals tell them all apart.
fn all_apart(animals: &[usize], suited: u128) -> bool {
    let clear = animals
        .iter()
        .fold(suited, |clear, &a| clear & facts::row(a).clear);
    let mut rows: Vec<u128> = animals.iter().map(|&a| facts::row(a).yes & clear).collect();
    rows.sort_unstable();
    rows.windows(2).all(|pair| pair[0] != pair[1])
}

/// Different animals that can all be told apart. None if it gets stuck.
fn gather(skill: &Skill, random: &mut Random) -> Option<Vec<usize>> {
    let all = facts::animals();
    let suited = suited(skill);
    let pool: Vec<usize> = (0..all.len())
        .filter(|&a| all[a].level <= skill.level)
        .collect();
    let extras: Vec<usize> = pool.iter().copied().filter(|&a| all[a].extra).collect();

    let mut wall: Vec<usize> = Vec::with_capacity(skill.animals);
    let add = |wall: &mut Vec<usize>, animal: usize| -> bool {
        wall.push(animal);
        let fine = all_apart(wall, suited);
        if !fine {
            wall.pop();
        }
        fine
    };
    for _ in 0..skill.animals * 20 {
        let expert = !extras.is_empty() && random.unit() < 0.25;
        let new = pick(if expert { &extras } else { &pool }, random);
        if !add(&mut wall, new) {
            continue;
        }
        if wall.len() < skill.animals && random.unit() < skill.kin {
            let mut relatives = pool.clone();
            relatives.sort_by_key(|&a| differences(a, new));
            relatives
                .into_iter()
                .take(6)
                .any(|relative| add(&mut wall, relative));
        }
        if wall.len() == skill.animals {
            // Relatives went up one after the other. Mixed up, they have to be looked for.
            for i in (1..wall.len()).rev() {
                wall.swap(i, (random.unit() * (i + 1) as f32) as usize);
            }
            return Some(wall);
        }
    }
    None
}

/// Questions that one animal answers with yes and the other with no.
fn differences(a: usize, b: usize) -> u32 {
    let (a, b) = (facts::row(a), facts::row(b));
    ((a.yes ^ b.yes) & a.clear & b.clear).count_ones()
}

/// Questions that are clear for every animal, and between them tell all the animals apart.
/// None if there are no such questions, or it would take too many.
fn choose(skill: &Skill, animals: &[usize], random: &mut Random) -> Option<Vec<usize>> {
    let mut usable: Vec<usize> = (0..facts::questions().len())
        .filter(|&q| facts::questions()[q].level <= skill.level)
        .filter(|&q| {
            animals
                .iter()
                .all(|&a| facts::answer(a, q) != Answer::Unclear)
        })
        .filter(|&q| {
            let yes = animals.iter().filter(|&&a| facts::is(a, q)).count();
            yes > 0 && yes < animals.len()
        })
        .collect();
    if usable.len() < skill.offered {
        return None;
    }

    // Groups of animals that the questions chosen so far do not tell apart.
    let mut groups = vec![animals.to_vec()];
    let mut offered = Vec::with_capacity(skill.offered);
    while offered.len() < skill.offered {
        let all_apart = groups.is_empty();
        let worth = |q: usize| -> f32 {
            let parted = |group: &Vec<usize>| {
                let yes = group.iter().filter(|&&a| facts::is(a, q)).count();
                yes * (group.len() - yes)
            };
            groups.iter().map(parted).sum::<usize>() as f32
        };
        let scored: Vec<f32> = usable
            .iter()
            .map(|&q| {
                let whim = random.range(0.5, 1.0);
                // The rest are there for interest, so the newest kind at this skill come first.
                let new = facts::questions()[q].level == skill.level.min(3);
                match (all_apart, new) {
                    (true, true) => whim * 1.6,
                    (true, false) => whim,
                    (false, _) => worth(q) * whim,
                }
            })
            .collect();
        let best = (0..usable.len()).max_by(|&a, &b| scored[a].total_cmp(&scored[b]))?;
        if scored[best] <= 0.0 {
            return None;
        }
        let question = usable.swap_remove(best);
        offered.push(question);
        groups = groups
            .iter()
            .flat_map(|group| <[Vec<usize>; 2]>::from(split(group, question)))
            .filter(|group| group.len() > 1)
            .collect();
    }
    // In the order of the table, which keeps questions of a kind together.
    offered.sort_unstable();
    groups.is_empty().then_some(offered)
}

fn split(animals: &[usize], question: usize) -> (Vec<usize>, Vec<usize>) {
    animals.iter().partition(|&&a| facts::is(a, question))
}

/// The question that parts these animals most evenly. None if none of them does.
pub(super) fn sharpest(animals: &[usize], questions: &[usize]) -> Option<usize> {
    let larger = |q: usize| {
        let yes = animals.iter().filter(|&&a| facts::is(a, q)).count();
        yes.max(animals.len() - yes)
    };
    questions
        .iter()
        .copied()
        .filter(|&q| larger(q) < animals.len())
        .min_by_key(|&q| larger(q))
}

/// The most questions it can take to be left with one animal, always asking the sharpest.
fn depth(animals: &[usize], questions: &[usize]) -> u32 {
    if animals.len() < 2 {
        return 0;
    }
    let Some(question) = sharpest(animals, questions) else {
        return 0;
    };
    let (yes, no) = split(animals, question);
    1 + depth(&yes, questions).max(depth(&no, questions))
}
