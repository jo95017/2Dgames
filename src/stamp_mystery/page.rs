//! Making a page: which countries are on it, and which clues fit only the right one.

use super::facts::{self, Clue};
use super::skill::Skill;
use crate::shared::random::Random;

const ORDER: [Clue; 6] = [
    Clue::Taste,
    Clue::Landmark,
    Clue::Neighbours,
    Clue::Capital,
    Clue::Flag,
    Clue::Shape,
];

/// Clues that fit the secret country and none of the others.
pub(super) fn clues(secret: usize, page: &[usize]) -> Vec<Clue> {
    let mut clues = ORDER.to_vec();
    clues.retain(|&clue| {
        let mut others = page.iter().filter(|&&country| country != secret);
        others.all(|&country| !facts::fits(clue, secret, country))
    });
    clues
}

/// The countries to choose from, in the order of the alphabet, with the secret one among them.
pub(super) fn page(skill: &Skill, secret: usize, random: &mut Random) -> Vec<usize> {
    let all = facts::countries();
    let mut pool: Vec<usize> = (0..all.len())
        .filter(|&country| country != secret && all[country].level <= skill.level)
        .collect();
    // Mixed up first, so that those that are equally near come in any order.
    for i in (1..pool.len()).rev() {
        pool.swap(i, pick(i + 1, random));
    }
    let mut near = pool.clone();
    near.sort_by_key(|&country| std::cmp::Reverse(facts::kinship(secret, country)));

    let least = ORDER.len() - skill.missing;
    let mut page = vec![secret];
    while page.len() < skill.choices {
        let from = if random.unit() < skill.kin {
            &near
        } else {
            &pool
        };
        let fits = |country: &&usize| {
            let mut with = page.clone();
            with.push(**country);
            !page.contains(country) && clues(secret, &with).len() >= least
        };
        // There are far more countries than places, so one that fits is always left.
        let Some(&country) = from.iter().find(fits) else {
            break;
        };
        page.push(country);
    }
    page.sort_by_key(|&country| all[country].name.trim_start_matches("The "));
    page
}

pub(super) fn pick(of: usize, random: &mut Random) -> usize {
    ((random.unit() * of as f32) as usize).min(of - 1)
}
