//! The countries and the clues to them, with where each was read.
//!
//! They are kept in two tables in `facts/`: `countries.tsv`, and `clues.tsv` with a food or
//! animal, a landmark and a fact for each. `tools/stamp_mystery_map.py` makes the map.

use std::collections::HashMap;
use std::sync::LazyLock;

/// A letter's clues, in the order in which they turn up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clue {
    /// Something that people eat there, or an animal.
    Taste,
    Landmark,
    Neighbours,
    Capital,
    Flag,
    Shape,
    /// Only for a letter that names the country: where to look for it.
    Continent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country {
    /// Two letters, which its flag goes by too.
    pub code: &'static str,
    pub name: &'static str,
    /// The easiest skill at which it appears.
    pub level: u8,
    /// Two for a country that lies in both.
    pub continents: Vec<&'static str>,
    /// All of them, for a country with more than one.
    pub capital: &'static str,
    /// Countries that it shares a border on land with, wherever its land is.
    pub neighbours: Vec<usize>,
    /// Where it lies, for a country with no neighbours.
    pub sea: &'static str,
    /// For the page at the end of a letter.
    pub fact: &'static str,
}

/// The Wikipedia article that a clue rests on, or for a picture the collection it is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub article: &'static str,
    /// 0 for a picture.
    pub revision: u64,
}

/// A clue in words, and what to draw beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    /// Such as "soup" or "castle".
    picture: &'static str,
    text: &'static str,
    /// Other countries of which it is true.
    also: Vec<usize>,
    source: Source,
}

struct Facts {
    countries: Vec<Country>,
    codes: HashMap<&'static str, usize>,
    /// For each country, the source of its capital and its neighbours.
    sources: Vec<Source>,
    tastes: Vec<Line>,
    landmarks: Vec<Line>,
}

/// Flags that cannot be told apart, or only side by side.
const TWINS: [[&str; 2]; 3] = [["TD", "RO"], ["ID", "MC"], ["LU", "NL"]];

/// Countries that also touch land which the game leaves out because it is disputed. Their
/// neighbours are not said to be all of them.
const TOUCH_OTHERS: [&str; 11] = [
    "EG", "JO", "LB", "SY", "AL", "ME", "MK", "RS", "DZ", "MA", "MR",
];

/// Flags that are easily mistaken for each other.
const ALIKE: [&[&str]; 19] = [
    &["TD", "RO", "MD", "AD"],
    &["ID", "MC", "PL", "SG"],
    &["LU", "NL", "FR", "PY"],
    &["SI", "SK", "RU", "RS", "HR"],
    &["AU", "NZ", "FJ", "TV"],
    &["SN", "ML", "GN", "CM"],
    &["NO", "IS", "DK", "FI", "SE"],
    &["CO", "EC", "VE"],
    &["IE", "CI", "IT", "HU"],
    &["SY", "IQ", "EG", "YE", "SD"],
    &["HN", "SV", "NI", "GT"],
    &["AR", "UY"],
    &["QA", "BH"],
    &["JO", "KW", "AE", "SD"],
    &["BE", "DE"],
    &["IN", "NE"],
    &["JP", "BD", "PW"],
    &["US", "LR", "MY"],
    &["TR", "TN", "AZ"],
];

static FACTS: LazyLock<Facts> = LazyLock::new(|| {
    let rows: Vec<[&str; 8]> = lines(include_str!("facts/countries.tsv")).collect();
    let codes: HashMap<_, _> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (row[0], i))
        .collect();
    let listed = |list: &'static str| -> Vec<usize> {
        let known = list.split_whitespace().filter_map(|code| codes.get(code));
        known.copied().collect()
    };

    let mut told: HashMap<(usize, &str), Line> = HashMap::new();
    for [code, kind, picture, article, revision, text, also] in
        lines(include_str!("facts/clues.tsv"))
    {
        let Some(&country) = codes.get(code) else {
            continue;
        };
        let line = Line {
            picture,
            text,
            also: listed(also),
            source: Source {
                article,
                revision: revision.parse().unwrap_or(0),
            },
        };
        told.insert((country, kind), line);
    }
    let mut take = |country: usize, kind: &'static str| {
        let line = told.remove(&(country, kind));
        line.unwrap_or_else(|| panic!("{}: no {kind}", rows[country][0]))
    };

    Facts {
        tastes: (0..rows.len()).map(|i| take(i, "taste")).collect(),
        landmarks: (0..rows.len()).map(|i| take(i, "landmark")).collect(),
        sources: rows
            .iter()
            .map(|&[_, name, .., revision]| Source {
                article: name,
                revision: revision.parse().unwrap_or(0),
            })
            .collect(),
        countries: rows
            .iter()
            .enumerate()
            .map(|(i, row)| Country {
                code: row[0],
                name: row[1],
                level: row[2].parse().unwrap_or(5),
                continents: row[3].split(", ").collect(),
                capital: row[4],
                neighbours: listed(row[5]),
                sea: row[6],
                fact: take(i, "fact").text,
            })
            .collect(),
        codes,
    }
});

/// The rows of a table. A row with too many or too few fields is a fault in the table.
fn lines<const N: usize>(table: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    let rows = table.lines().filter(|line| !line.starts_with('#'));
    rows.map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        fields
            .try_into()
            .unwrap_or_else(|_| panic!("a bad row: {line}"))
    })
}

/// Every country. The place in this list is what the rest of the game calls it by.
pub fn countries() -> &'static [Country] {
    &FACTS.countries
}

pub fn by_code(code: &str) -> Option<usize> {
    FACTS.codes.get(code).copied()
}

fn line(clue: Clue, country: usize) -> Option<&'static Line> {
    match clue {
        Clue::Taste => Some(&FACTS.tastes[country]),
        Clue::Landmark => Some(&FACTS.landmarks[country]),
        _ => None,
    }
}

/// What to draw for a food, an animal or a landmark, such as "soup" or "castle".
pub fn picture(clue: Clue, country: usize) -> Option<&'static str> {
    line(clue, country).map(|line| line.picture)
}

/// Every kind of picture that there is for a clue, each once.
pub fn pictures(clue: Clue) -> Vec<&'static str> {
    let all = (0..countries().len()).filter_map(|country| picture(clue, country));
    let mut all: Vec<_> = all.collect();
    all.sort_unstable();
    all.dedup();
    all
}

pub fn source(clue: Clue, country: usize) -> Source {
    match clue {
        Clue::Flag => Source {
            article: "hampusborgos/country-flags",
            revision: 0,
        },
        Clue::Shape => Source {
            article: "Natural Earth",
            revision: 0,
        },
        _ => line(clue, country).map_or(FACTS.sources[country], |line| line.source),
    }
}

/// Whether a capital says its country's name, as Mexico City does.
fn says_its_name(country: usize) -> bool {
    let country = &countries()[country];
    country.capital.contains(country.name)
}

/// A clue in words. It never holds the country's own name.
pub fn text(clue: Clue, country: usize) -> String {
    if let Some(line) = line(clue, country) {
        return line.text.to_owned();
    }
    let known = &countries()[country];
    match clue {
        Clue::Neighbours if known.neighbours.is_empty() => {
            format!("No other country touches it. Look in the {}.", known.sea)
        }
        Clue::Neighbours if known.neighbours.len() == 1 => {
            let only = with_the(countries()[known.neighbours[0]].name);
            format!("Its only neighbour on land is {only}.")
        }
        Clue::Neighbours => {
            // Guinea-Bissau would give Guinea away.
            let told = |&near: &usize| !countries()[near].name.contains(known.name);
            let (named, hidden): (Vec<usize>, Vec<usize>) =
                known.neighbours.iter().partition(|n| told(n));
            let mut names: Vec<_> = named
                .iter()
                .map(|&n| with_the(countries()[n].name))
                .collect();
            if !hidden.is_empty() {
                names.push("a country with this one's name hidden in its own".to_owned());
            }
            let all = if TOUCH_OTHERS.contains(&known.code) {
                "include"
            } else {
                "are"
            };
            format!("Its neighbours {all} {}.", and(names))
        }
        Clue::Capital if says_its_name(country) => {
            "Its capital city has the same name as the country in it.".to_owned()
        }
        Clue::Capital if known.capital.contains(" and ") => {
            format!("Its capitals are {}.", known.capital)
        }
        Clue::Capital => format!(
            "Its capital city is {}.",
            known.capital.trim_end_matches('.')
        ),
        Clue::Continent if known.continents.len() > 1 => {
            format!("It lies in both {}.", known.continents.join(" and "))
        }
        Clue::Continent => format!("It is in {}.", known.continents[0]),
        Clue::Flag => "This is its flag.".to_owned(),
        _ if super::map::is_speck(country) => {
            "It is so small that it is only a speck on the map.".to_owned()
        }
        _ => "This is its shape on the map.".to_owned(),
    }
}

/// A country's name as it stands in a sentence.
pub fn with_the(name: &str) -> String {
    let needs = [
        "United",
        "Democratic",
        "Republic",
        "Central",
        "Czech",
        "Dominican",
        "Federated",
    ];
    let plural = [
        "Netherlands",
        "Philippines",
        "Maldives",
        "Seychelles",
        "Comoros",
    ];
    if let Some(rest) = name.strip_prefix("The ") {
        format!("the {rest}")
    } else if needs.iter().any(|word| name.starts_with(word))
        || plural.contains(&name)
        || name.ends_with(" Islands")
    {
        format!("the {name}")
    } else {
        name.to_owned()
    }
}

fn and(mut names: Vec<String>) -> String {
    let last = names.pop().unwrap_or_default();
    if names.is_empty() {
        last
    } else {
        format!("{} and {last}", names.join(", "))
    }
}

/// Whether the clue to `country` is just as true of `other`.
pub fn fits(clue: Clue, country: usize, other: usize) -> bool {
    if country == other {
        return true;
    }
    let (known, second) = (&countries()[country], &countries()[other]);
    match clue {
        Clue::Taste | Clue::Landmark => {
            line(clue, country).is_some_and(|line| line.also.contains(&other))
        }
        Clue::Neighbours if known.neighbours.is_empty() => {
            let mut seas = known.sea.split(" and ");
            seas.any(|sea| second.sea.split(" and ").any(|other| other == sea))
        }
        Clue::Neighbours => {
            let all = known.neighbours.iter();
            all.clone()
                .all(|neighbour| second.neighbours.contains(neighbour))
        }
        Clue::Capital => says_its_name(country) && says_its_name(other),
        Clue::Flag => TWINS
            .iter()
            .any(|pair| pair.contains(&known.code) && pair.contains(&second.code)),
        Clue::Shape => false,
        Clue::Continent => known.continents == second.continents,
    }
}

/// How easily one country is taken for another: 0 for not at all.
pub(super) fn kinship(a: usize, b: usize) -> u32 {
    let (first, second) = (&countries()[a], &countries()[b]);
    let alike = |group: &&[&str]| group.contains(&first.code) && group.contains(&second.code);
    let near = first
        .continents
        .iter()
        .any(|place| second.continents.contains(place));
    u32::from(near)
        + 3 * u32::from(ALIKE.iter().any(alike))
        + 2 * u32::from(first.neighbours.contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_country_is_named_as_in_a_sentence() {
        assert_eq!(with_the("The Gambia"), "the Gambia");
        assert_eq!(with_the("Netherlands"), "the Netherlands");
        assert_eq!(with_the("France"), "France");
        let kingdom = by_code("IE").unwrap();
        assert_eq!(
            text(Clue::Neighbours, kingdom),
            "Its only neighbour on land is the United Kingdom."
        );
    }

    #[test]
    fn every_code_in_a_list_is_known_and_every_fact_fits_its_page() {
        for group in ALIKE
            .iter()
            .copied()
            .chain(TWINS.iter().map(|pair| &pair[..]))
        {
            assert!(group.iter().all(|code| by_code(code).is_some()));
        }
        for country in countries() {
            assert!((1..=5).contains(&country.level), "{}", country.name);
            assert!(
                (15..=100).contains(&country.fact.chars().count()),
                "{}",
                country.fact
            );
            assert_eq!(country.neighbours.is_empty(), !country.sea.is_empty());
        }
        for i in 0..countries().len() {
            for clue in [Clue::Taste, Clue::Landmark] {
                assert!(text(clue, i).chars().count() <= 100, "{}", text(clue, i));
                assert!(line(clue, i).is_some_and(|line| !line.also.contains(&i)));
            }
        }
    }
}
