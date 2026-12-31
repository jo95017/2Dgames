//! The animals, the questions and the answers, with where each answer was read.
//!
//! They are kept in three tables in `facts/`. A new animal is one line in `animals.tsv` and a
//! line for each question in `answers.tsv`.

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    /// The article does not settle it. The question is not asked with this animal on the wall.
    Unclear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Animal {
    /// The one species that every answer is about.
    pub species: &'static str,
    /// What a child calls it.
    pub everyday: &'static str,
    /// The easiest skill at which it appears.
    pub level: u8,
    /// Whether it is one of those added for experts.
    pub extra: bool,
    /// Such as "mammal" or "bird".
    pub group: &'static str,
    /// For the card at the end of a case.
    pub fact: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    pub key: &'static str,
    pub text: &'static str,
    /// The easiest skill at which it is asked.
    pub level: u8,
}

/// The Wikipedia article that an answer rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub article: &'static str,
    pub revision: u64,
}

struct Facts {
    animals: Vec<Animal>,
    questions: Vec<Question>,
    answers: Vec<Vec<(Answer, Option<Source>)>>,
    /// For each animal, a bit for each question.
    rows: Vec<Row>,
}

/// One animal's answers, with a bit for each question. There is room for 128 questions.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Row {
    pub yes: u128,
    /// Yes or no, and not unclear.
    pub clear: u128,
}

static FACTS: LazyLock<Facts> = LazyLock::new(|| {
    let animals: Vec<Animal> = lines(include_str!("facts/animals.tsv"))
        .filter_map(|line| {
            let [species, everyday, level, group, fact] = fields(line)?;
            let level = level.parse().ok()?;
            Some(Animal {
                species,
                everyday,
                level,
                extra: level > 2,
                group,
                fact,
            })
        })
        .collect();
    let questions: Vec<Question> = lines(include_str!("facts/questions.tsv"))
        .filter_map(|line| {
            let [key, level, text, _meaning] = fields(line)?;
            let level = level.parse().ok()?;
            Some(Question { key, text, level })
        })
        .collect();

    let places: HashMap<&str, usize> = numbered(animals.iter().map(|animal| animal.species));
    let columns: HashMap<&str, usize> = numbered(questions.iter().map(|question| question.key));
    let mut answers = vec![vec![(Answer::Unclear, None); questions.len()]; animals.len()];
    for line in lines(include_str!("facts/answers.tsv")) {
        let Some([species, key, answer, article, revision]) = fields(line) else {
            continue;
        };
        let (Some(&row), Some(&column)) = (places.get(species), columns.get(key)) else {
            continue;
        };
        let answer = match answer {
            "y" => Answer::Yes,
            "n" => Answer::No,
            _ => Answer::Unclear,
        };
        let source = revision
            .parse()
            .ok()
            .map(|revision| Source { article, revision });
        answers[row][column] = (answer, source);
    }
    let bits = |answers: &[(Answer, Option<Source>)], wanted: &[Answer]| -> u128 {
        let hits = answers.iter().enumerate();
        hits.filter(|(_, (answer, _))| wanted.contains(answer))
            .map(|(i, _)| 1 << i)
            .sum()
    };
    let rows = answers
        .iter()
        .map(|answers| Row {
            yes: bits(answers, &[Answer::Yes]),
            clear: bits(answers, &[Answer::Yes, Answer::No]),
        })
        .collect();
    Facts {
        animals,
        questions,
        answers,
        rows,
    }
});

fn lines(table: &'static str) -> impl Iterator<Item = &'static str> {
    table.lines().filter(|line| !line.starts_with('#'))
}

fn fields<const N: usize>(line: &'static str) -> Option<[&'static str; N]> {
    line.split('\t').collect::<Vec<_>>().try_into().ok()
}

fn numbered(names: impl Iterator<Item = &'static str>) -> HashMap<&'static str, usize> {
    names.enumerate().map(|(i, name)| (name, i)).collect()
}

/// Every animal. The place in this list is what the rest of the game calls it by.
pub fn animals() -> &'static [Animal] {
    &FACTS.animals
}

pub fn questions() -> &'static [Question] {
    &FACTS.questions
}

pub fn answer(animal: usize, question: usize) -> Answer {
    FACTS.answers[animal][question].0
}

pub fn source(animal: usize, question: usize) -> Option<Source> {
    FACTS.answers[animal][question].1
}

/// Whether the answer is yes. An unclear one counts as no: such a question is never asked.
pub(super) fn is(animal: usize, question: usize) -> bool {
    row(animal).yes >> question & 1 == 1
}

pub(super) fn row(animal: usize) -> Row {
    FACTS.rows[animal]
}
