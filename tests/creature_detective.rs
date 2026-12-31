//! Creature Detective's working parts: the tables, making a case and the code-made players.

use std::collections::HashSet;
use std::time::Instant;

use retro2d::creature_detective::autopilot::Player;
use retro2d::creature_detective::facts::{self, Answer};
use retro2d::creature_detective::{Event, Input, Phase, Reply, World};

const DT: f32 = 1.0 / 60.0;

/// The tables are read leniently, so a slip in one would show as an animal or answer missing.
#[test]
fn every_line_of_the_tables_is_used() {
    let lines = |table: &str| table.lines().filter(|line| !line.starts_with('#')).count();
    let (animals, questions) = (facts::animals(), facts::questions());
    assert_eq!(
        lines(include_str!("../src/creature_detective/facts/animals.tsv")),
        animals.len()
    );
    assert_eq!(
        lines(include_str!(
            "../src/creature_detective/facts/questions.tsv"
        )),
        questions.len()
    );
    let answers = include_str!("../src/creature_detective/facts/answers.tsv");
    assert_eq!(lines(answers), animals.len() * questions.len());
    let places: HashSet<_> = answers
        .lines()
        .map(|line| line.split('\t').take(2).collect::<Vec<_>>())
        .collect();
    assert_eq!(places.len(), animals.len() * questions.len() + 1);
    for line in answers.lines().skip(1) {
        let answer = line.split('\t').nth(2);
        assert!(matches!(answer, Some("y" | "n" | "?")), "{line}");
    }
}

/// Answers that follow from one another. A slip in one of 8,835 would often break these.
#[test]
fn the_answers_agree_with_one_another() {
    let question = |key: &str| {
        let found = facts::questions().iter().position(|q| q.key == key);
        found.unwrap_or_else(|| panic!("no question about {key}"))
    };
    let implies = [
        ("feathers", "beak"),
        ("feathers", "backbone"),
        ("milk", "backbone"),
        ("reptile", "backbone"),
        ("insect", "arthropod"),
        ("insect", "many_legs"),
        ("many_legs", "legs"),
        ("many_legs", "arthropod"),
        ("primate", "milk"),
        ("cat", "milk"),
        ("marsupial", "milk"),
        ("cartilage", "gills"),
        ("tonne", "heavy"),
        ("heavy", "ruler"),
        ("long", "ruler"),
        ("female_horns", "horns"),
        ("honey", "queen"),
        ("cud", "eats_plants"),
        ("grips", "tail"),
        ("webbed", "legs"),
        ("murmur", "flies"),
        ("hooves", "legs"),
    ];
    let excludes = [
        ("feathers", "milk"),
        ("feathers", "teeth"),
        ("arthropod", "backbone"),
        ("mollusc", "backbone"),
        ("mollusc", "arthropod"),
        ("reptile", "milk"),
        ("tiny", "ruler"),
        ("always_water", "flies"),
        ("tail", "primate"),
    ];
    for (a, animal) in facts::animals().iter().enumerate() {
        let is = |key: &str, answer: Answer| facts::answer(a, question(key)) == answer;
        for (one, other) in implies {
            let broken = is(one, Answer::Yes) && is(other, Answer::No);
            assert!(!broken, "{}: {one}, but not {other}", animal.species);
        }
        for (one, other) in excludes {
            let both = is(one, Answer::Yes) && is(other, Answer::Yes);
            let lemur = animal.species == "ring-tailed lemur";
            assert!(!both || lemur, "{}: {one} and {other}", animal.species);
        }
        if animal.group == "mammal" || animal.group == "bird" {
            let key = if animal.group == "bird" {
                "feathers"
            } else {
                "milk"
            };
            assert!(is(key, Answer::Yes), "{}", animal.species);
        }
    }
}

/// A case is made inside one frame, so it must be quick on a small computer too.
#[test]
fn no_case_takes_long_to_make() {
    facts::animals();
    let mut worst = 0.0_f32;
    for level in 1..=5 {
        for seed in 1..=60 {
            let began = Instant::now();
            World::new(level, seed);
            worst = worst.max(began.elapsed().as_secs_f32());
        }
    }
    assert!(worst < 0.05, "{worst} s");
}

#[test]
fn every_animal_and_question_turns_up() {
    let mut animals = HashSet::new();
    let mut questions = HashSet::new();
    for level in 1..=5 {
        for seed in 1..=150 {
            let world = World::new(level, seed);
            animals.extend(world.wall.iter().map(|card| card.animal));
            questions.extend(world.offered);
        }
    }
    let names = |missing: Vec<&'static str>| missing.join(", ");
    let unseen = facts::animals().iter().enumerate();
    let unseen = unseen.filter(|(i, _)| !animals.contains(i));
    assert_eq!(
        names(unseen.map(|(_, animal)| animal.species).collect()),
        ""
    );
    let unasked = facts::questions().iter().enumerate();
    let unasked = unasked.filter(|(i, _)| !questions.contains(i));
    assert_eq!(
        names(unasked.map(|(_, question)| question.key).collect()),
        ""
    );
}

/// A lucky guess is allowed. A whole game of them is not worth much, and later hardly ever wins.
#[test]
fn guessing_alone_does_not_pay() {
    let play = |player: Player, level: u8, seed: u64| {
        let mut world = World::new(level, seed);
        while !world.is_finished() && world.time < 7_200.0 {
            world.step(&player.decide(&world), DT);
        }
        world
    };
    for level in 1..=5 {
        let (mut guessed, mut asked, mut won) = (0, 0, 0);
        for seed in 1..=100 {
            let world = play(Player::hopeless(seed), level, seed);
            guessed += world.score;
            won += u32::from(world.phase == Phase::Won);
            asked += play(Player::steady(level, seed), level, seed).score;
        }
        let share = guessed as f32 / asked as f32;
        println!("skill {level}: {share:.2} of the points, {won} of 100 won");
        assert!(share < [0.5, 0.4, 0.3, 0.2, 0.2][usize::from(level) - 1]);
        assert!(level < 4 || won <= 5);
    }
}

/// The player says no to the right name, then points at it.
#[test]
fn denying_the_right_animal_is_no_slip_but_earns_nothing() {
    let mut world = World::at_case(1, 5, 3);
    let mine = 3;
    let mut events = Vec::new();
    while world.phase != Phase::Told {
        let animal = world.wall[mine].animal;
        let input = Input {
            next: true,
            reply: match (world.phase, world.quiz) {
                (Phase::Quizzing, Some(q)) if facts::answer(animal, q) == Answer::Yes => {
                    Some(Reply::Yes)
                }
                (Phase::Quizzing | Phase::Naming, _) => Some(Reply::No),
                _ => None,
            },
            show: (world.phase == Phase::Showing).then_some(mine),
            ..Input::default()
        };
        world.step(&input, DT);
        events.extend(world.take_events());
        assert!(world.time < 600.0);
    }
    assert!(events.contains(&Event::Named { card: mine }));
    assert!(events.contains(&Event::Stumped));
    assert_eq!(world.slips, []);
    assert_eq!(world.score, 0);
}

#[test]
fn cards_and_questions_that_are_not_there_are_refused() {
    let mut world = World::new(4, 1);
    while world.phase != Phase::Asking {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    let nowhere = Some(9_999);
    for input in [
        Input {
            ask: nowhere,
            ..Input::default()
        },
        Input {
            guess: nowhere,
            ..Input::default()
        },
        Input {
            turn: nowhere,
            ..Input::default()
        },
    ] {
        world.step(&input, DT);
        assert_eq!(world.take_events(), [Event::Refused]);
    }
}

#[test]
fn no_wall_allows_more_questions_than_it_offers() {
    for seed in 0..4_000 {
        let world = World::new(2, seed);
        assert!(world.questions_left as usize <= world.offered.len());
    }
}
