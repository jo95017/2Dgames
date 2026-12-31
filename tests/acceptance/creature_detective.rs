//! What the player asked for in Creature Detective.
//!
//! The figures here are the promises. How many animals and questions are settings, in
//! `skill.rs`. Whether a case can be solved is worked out here, from the facts alone.

use std::collections::HashSet;

use retro2d::creature_detective::autopilot::Player;
use retro2d::creature_detective::facts::{self, Answer};
use retro2d::creature_detective::{CASES, Event, Input, Phase, Reply, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 7_200.0;
/// Every third case is swapped.
const SWAPPED: [usize; 2] = [3, 6];

fn ask(question: usize) -> Input {
    Input {
        ask: Some(question),
        ..Input::default()
    }
}

fn guess(card: usize) -> Input {
    Input {
        guess: Some(card),
        ..Input::default()
    }
}

fn turn(card: usize) -> Input {
    Input {
        turn: Some(card),
        ..Input::default()
    }
}

fn reply(reply: Reply) -> Input {
    Input {
        reply: Some(reply),
        ..Input::default()
    }
}

fn show(card: usize) -> Input {
    Input {
        show: Some(card),
        ..Input::default()
    }
}

fn next() -> Input {
    Input {
        next: true,
        ..Input::default()
    }
}

/// Goes on, pressing nothing but "next", until the case has reached one of these phases.
fn until(world: &mut World, phases: &[Phase]) {
    for _ in 0..60 * 60 {
        if phases.contains(&world.phase) {
            return;
        }
        world.step(&next(), DT);
    }
    panic!("stuck at {:?}, waiting for {phases:?}", world.phase);
}

fn ready(level: u8, seed: u64, case: usize) -> World {
    let mut world = World::at_case(level, seed, case);
    let phase = if SWAPPED.contains(&case) {
        Phase::Choosing
    } else {
        Phase::Asking
    };
    until(&mut world, &[phase]);
    world.take_events();
    world
}

fn says(animal: usize, question: usize) -> bool {
    match facts::answer(animal, question) {
        Answer::Yes => true,
        Answer::No => false,
        Answer::Unclear => panic!("an unclear answer was relied on"),
    }
}

/// The animals on the wall, turned over or not.
fn animals(world: &World) -> Vec<usize> {
    world.wall.iter().map(|card| card.animal).collect()
}

fn cards_up(world: &World) -> Vec<usize> {
    (0..world.wall.len())
        .filter(|&card| !world.wall[card].down)
        .collect()
}

/// Whether some way of asking always leaves one animal, whichever it is, in `left` questions.
fn solvable(animals: &[usize], questions: &[usize], left: u32) -> bool {
    if animals.len() <= 1 {
        return true;
    }
    if left == 0 || (left < 32 && animals.len() > 1 << left) {
        return false;
    }
    let split = |question: usize| -> (Vec<usize>, Vec<usize>) {
        animals.iter().partition(|&&animal| says(animal, question))
    };
    let mut splits: Vec<_> = questions.iter().map(|&question| split(question)).collect();
    splits.retain(|(yes, no)| !yes.is_empty() && !no.is_empty());
    splits.sort_by_key(|(yes, no)| yes.len().max(no.len()));
    // The best few are enough to look for a way in. Missing one could only fail the test.
    splits
        .iter()
        .take(6)
        .any(|(yes, no)| solvable(yes, questions, left - 1) && solvable(no, questions, left - 1))
}

#[test]
fn there_are_155_animals_and_each_answer_has_its_source() {
    let (animals, questions) = (facts::animals(), facts::questions());
    assert_eq!(animals.len(), 155);
    assert_eq!(questions.len(), 57);
    let species: HashSet<_> = animals.iter().map(|animal| animal.species).collect();
    assert_eq!(species.len(), 155);
    for (a, animal) in animals.iter().enumerate() {
        for (q, question) in questions.iter().enumerate() {
            let source = facts::source(a, q);
            assert!(
                source.is_some_and(|source| !source.article.is_empty() && source.revision > 0),
                "{}: {} has no source",
                animal.species,
                question.text
            );
        }
    }
}

#[test]
fn every_animal_has_a_short_fact_for_its_card() {
    for animal in facts::animals() {
        let long = animal.fact.chars().count();
        assert!((20..=100).contains(&long), "{}: {long}", animal.species);
        assert!(animal.fact.ends_with(['.', '!']), "{}", animal.species);
    }
}

/// Facts that a child who knows animals would catch at once.
#[test]
fn the_facts_are_the_ones_agreed() {
    let animal = |species: &str| {
        let found = facts::animals()
            .iter()
            .position(|animal| animal.species == species);
        found.unwrap_or_else(|| panic!("no {species}"))
    };
    let question = |key: &str| {
        let found = facts::questions()
            .iter()
            .position(|question| question.key == key);
        found.unwrap_or_else(|| panic!("no question about {key}"))
    };
    use Answer::{No, Unclear, Yes};
    for (species, key, answer) in [
        ("leopard", "climbs", Yes),
        ("cheetah", "climbs", No),
        ("common starling", "murmur", Yes),
        ("house sparrow", "murmur", No),
        ("common lizard", "eggs", No),
        ("adder", "eggs", No),
        ("platypus", "eggs", Yes),
        ("platypus", "venom", Yes),
        ("common octopus", "beak", Yes),
        ("ocean sunfish", "cartilage", No),
        ("great white shark", "cartilage", Yes),
        ("peacock mantis shrimp", "pincers", No),
        ("naked mole-rat", "queen", Yes),
        ("European hedgehog", "ruler", Unclear),
    ] {
        assert_eq!(
            facts::answer(animal(species), question(key)),
            answer,
            "{species}: {key}"
        );
    }
}

#[test]
fn a_wall_has_12_to_40_different_animals_and_grows_with_skill() {
    let mut last = 0;
    for level in SKILLS {
        let count = ready(level, 1, 1).wall.len();
        assert!((12..=40).contains(&count) && count > last, "skill {level}");
        last = count;
        for seed in 1..=8 {
            for case in 1..=CASES {
                let world = ready(level, seed, case);
                let kinds: HashSet<_> = animals(&world).into_iter().collect();
                assert_eq!((world.wall.len(), kinds.len()), (count, count));
                assert_eq!(cards_up(&world).len(), count);
            }
        }
    }
    assert_eq!(ready(1, 1, 1).wall.len(), 12);
}

#[test]
fn everyday_animals_come_first_and_species_names_from_skill_3() {
    for level in SKILLS {
        let mut extra = false;
        for seed in 1..=10 {
            let world = ready(level, seed, 1);
            for id in animals(&world) {
                let animal = &facts::animals()[id];
                extra |= animal.extra;
                let name = if level < 3 {
                    animal.everyday
                } else {
                    animal.species
                };
                assert_eq!(world.name(id), name);
            }
        }
        assert_eq!(extra, level >= 3, "skill {level}");
    }
}

#[test]
fn no_question_on_offer_is_unclear_for_an_animal_on_the_wall() {
    for level in SKILLS {
        for seed in 1..=30 {
            for case in 1..=CASES {
                let world = ready(level, seed, case);
                let kinds: HashSet<_> = world.offered.iter().collect();
                assert_eq!(kinds.len(), world.offered.len(), "a question comes twice");
                for &question in &world.offered {
                    for animal in animals(&world) {
                        assert_ne!(facts::answer(animal, question), Answer::Unclear);
                    }
                }
            }
        }
    }
}

#[test]
fn no_two_animals_on_a_wall_match_throughout() {
    for level in SKILLS {
        for seed in 1..=30 {
            for case in 1..=CASES {
                let world = ready(level, seed, case);
                let rows: HashSet<Vec<bool>> = animals(&world)
                    .iter()
                    .map(|&animal| world.offered.iter().map(|&q| says(animal, q)).collect())
                    .collect();
                assert_eq!(rows.len(), world.wall.len(), "skill {level}, seed {seed}");
            }
        }
    }
}

#[test]
fn every_case_can_be_solved_for_certain_within_its_questions() {
    for level in SKILLS {
        for seed in 1..=30 {
            for case in (1..=CASES).filter(|case| !SWAPPED.contains(case)) {
                let world = ready(level, seed, case);
                assert!(
                    solvable(&animals(&world), &world.offered, world.questions_left),
                    "skill {level}, seed {seed}, case {case}"
                );
            }
        }
    }
}

#[test]
fn the_game_answers_truly_and_never_turns_the_secret_animal_over() {
    for level in SKILLS {
        for seed in 1..=20 {
            let mut world = ready(level, seed, 1);
            let secret = world.secret;
            for question in world.offered.clone() {
                if world.questions_left == 0 {
                    break;
                }
                world.step(&ask(question), DT);
                let truth = says(world.wall[secret].animal, question);
                assert_eq!(world.asked.last(), Some(&(question, truth)));
                assert!(!world.wall[secret].down);
                assert_eq!(world.phase, Phase::Asking);
            }
        }
    }
}

#[test]
fn animals_turn_over_by_themselves_until_skill_4() {
    for level in SKILLS {
        for seed in 1..=20 {
            let mut world = ready(level, seed, 1);
            for question in world.offered.clone().into_iter().take(3) {
                world.step(&ask(question), DT);
            }
            for card in &world.wall {
                let out = world.asked.iter().any(|&(q, a)| says(card.animal, q) != a);
                assert_eq!(card.down, out && level < 4, "skill {level}, seed {seed}");
            }
        }
    }
}

#[test]
fn from_skill_4_the_player_turns_animals_over_and_back() {
    for level in SKILLS {
        let mut world = ready(level, 2, 1);
        let left = world.questions_left;
        world.step(&turn(5), DT);
        assert_eq!(world.wall[5].down, level >= 4);
        world.step(&turn(5), DT);
        assert!(!world.wall[5].down);
        assert_eq!(world.questions_left, left, "turning costs nothing");
    }
}

#[test]
fn a_question_uses_one_up_and_the_same_one_is_not_asked_twice() {
    let mut world = ready(1, 3, 1);
    let left = world.questions_left;
    let question = world.offered[0];
    world.step(&ask(question), DT);
    assert_eq!(world.questions_left, left - 1);
    world.step(&ask(question), DT);
    assert_eq!((world.questions_left, world.asked.len()), (left - 1, 1));
    let absent = (0..facts::questions().len()).find(|q| !world.offered.contains(q));
    world.step(&ask(absent.unwrap()), DT);
    assert_eq!((world.questions_left, world.asked.len()), (left - 1, 1));
}

#[test]
fn a_right_guess_at_any_time_solves_the_case_and_a_wrong_one_uses_up_a_question() {
    for level in SKILLS {
        let mut world = ready(level, 4, 1);
        let left = world.questions_left;
        let wrong = (world.secret + 1) % world.wall.len();
        world.step(&guess(wrong), DT);
        assert_eq!(
            (world.phase, world.questions_left),
            (Phase::Asking, left - 1)
        );
        world.step(&guess(world.secret), DT);
        assert_eq!(world.phase, Phase::Solved);
    }
}

#[test]
fn questions_left_over_are_points() {
    for level in SKILLS {
        let score = |asked: usize| {
            let mut world = ready(level, 5, 1);
            for question in world.offered.clone().into_iter().take(asked) {
                world.step(&ask(question), DT);
            }
            world.step(&guess(world.secret), DT);
            world.score
        };
        assert!(score(0) > score(1) && score(1) > score(2) && score(2) > 0);
    }
}

/// The last question still leaves a guess. Missing with it costs a magnifying glass.
#[test]
fn running_out_costs_a_magnifying_glass_and_the_game_ends_when_none_is_left() {
    for level in SKILLS {
        let mut world = ready(level, 6, 2);
        let glasses = world.glasses;
        assert!(glasses > 0);
        for spent in 1..=glasses {
            until(&mut world, &[Phase::Asking]);
            let mut wrong = (0..world.wall.len()).filter(|&card| card != world.secret);
            let wrong: Vec<_> = wrong
                .by_ref()
                .take(world.questions_left as usize + 1)
                .collect();
            for card in wrong {
                assert_eq!(world.phase, Phase::Asking);
                world.step(&guess(card), DT);
            }
            assert_eq!(world.phase, Phase::Missed);
            assert_eq!(world.glasses, glasses - spent);
            assert_eq!((world.score, world.number), (0, 2));
        }
        until(&mut world, &[Phase::Lost]);
        assert!(world.take_events().contains(&Event::Lost));
    }
}

/// Plays a swapped case, answering `answer` to each question. True if the game named `card`.
fn quizzed(world: &mut World, card: usize, answer: impl Fn(usize) -> Reply) -> bool {
    until(world, &[Phase::Quizzing]);
    for _ in 0..200 {
        // The next question may take a moment to come.
        for _ in 0..120 {
            if world.quiz.is_some() || world.phase != Phase::Quizzing {
                break;
            }
            world.step(&Input::default(), DT);
        }
        let said = match world.phase {
            Phase::Quizzing => answer(world.quiz.expect("no question is being asked")),
            Phase::Naming if world.named == Some(card) => return true,
            Phase::Naming => Reply::No,
            _ => return false,
        };
        world.step(&reply(said), DT);
    }
    panic!("the game never stopped asking");
}

fn truthful(animal: usize) -> impl Fn(usize) -> Reply {
    move |question| match says(animal, question) {
        true => Reply::Yes,
        false => Reply::No,
    }
}

#[test]
fn every_third_case_is_swapped_and_an_honest_players_animal_is_always_found() {
    for level in SKILLS {
        for case in SWAPPED {
            for seed in 1..=4 {
                let start = ready(level, seed, case);
                for card in 0..start.wall.len() {
                    let mut world = start.clone();
                    let animal = world.wall[card].animal;
                    assert!(
                        quizzed(&mut world, card, truthful(animal)),
                        "skill {level}, seed {seed}: {}",
                        facts::animals()[animal].species
                    );
                    world.step(&reply(Reply::Yes), DT);
                    assert_eq!(world.phase, Phase::Told);
                    assert!(world.slips.is_empty());
                }
            }
        }
    }
}

/// "I'm not sure" is an honest answer too.
#[test]
fn an_animal_is_found_even_if_the_player_is_not_sure_of_things() {
    for level in SKILLS {
        for card in [0, 4, 9] {
            let mut world = ready(level, 7, 3);
            let animal = world.wall[card].animal;
            let vague = |question: usize| {
                if question.is_multiple_of(3) {
                    Reply::NotSure
                } else {
                    truthful(animal)(question)
                }
            };
            assert!(quizzed(&mut world, card, vague));
        }
    }
}

#[test]
fn an_answer_that_disagrees_with_the_facts_is_named_and_nothing_is_lost() {
    for level in SKILLS {
        let mut world = ready(level, 8, 3);
        let (score, glasses) = (world.score, world.glasses);
        let card = 2;
        let animal = world.wall[card].animal;
        let first = std::cell::Cell::new(None);
        let fibbing = |question: usize| {
            let lie = first.get().is_none();
            first.set(first.get().or(Some(question)));
            if says(animal, question) != lie {
                Reply::Yes
            } else {
                Reply::No
            }
        };
        assert!(!quizzed(&mut world, card, fibbing));
        assert_eq!(world.phase, Phase::Showing, "the game asks which it was");
        world.step(&show(card), DT);
        assert_eq!(world.phase, Phase::Told);
        let lied = first.get().unwrap();
        assert_eq!(world.slips, [(lied, !says(animal, lied))]);
        assert_eq!((world.glasses, world.score), (glasses, score));
        until(&mut world, &[Phase::Asking]);
        assert_eq!(world.number, 4, "the game goes on");
    }
}

/// Plays a game. Returns it as it ended, or as it stood after two hours.
fn play(mut world: World, mut decide: impl FnMut(&World) -> Input) -> World {
    while world.time < LONGEST && !world.is_finished() {
        let input = decide(&world);
        world.step(&input, DT);
        world.take_events();
    }
    world
}

#[test]
fn a_steady_player_finishes_every_skill() {
    for level in SKILLS {
        for seed in 1..=6 {
            let player = Player::steady(level, seed);
            let world = play(World::new(level, seed), |world| player.decide(world));
            assert_eq!(world.phase, Phase::Won, "skill {level}, seed {seed}");
            assert!(world.score > 0);
        }
    }
}

#[test]
fn a_small_child_finishes_skill_1() {
    let won = (1..=20).filter(|&seed| {
        let player = Player::clumsy(seed);
        play(World::new(1, seed), |world| player.decide(world)).phase == Phase::Won
    });
    assert!(won.count() >= 16);
}

#[test]
fn doing_nothing_or_one_thing_never_wins_or_piles_up_points() {
    let lazy: [fn(&World) -> Input; 7] = [
        |_| Input::default(),
        |_| next(),
        |world| ask(world.offered[0]),
        |_| guess(0),
        |_| turn(0),
        |_| reply(Reply::Yes),
        |_| show(0),
    ];
    for level in SKILLS {
        for (i, idle) in lazy.iter().enumerate() {
            for seed in 1..=3 {
                let good = Player::steady(level, seed);
                let good = play(World::new(level, seed), |world| good.decide(world)).score;
                // With "next" pressed too, so that the game cannot merely wait.
                let world = play(World::new(level, seed), |world| Input {
                    next: true,
                    ..idle(world)
                });
                assert_ne!(world.phase, Phase::Won, "skill {level}, way {i}");
                assert!(world.score * 4 < good, "skill {level}, way {i}");
            }
        }
    }
}
