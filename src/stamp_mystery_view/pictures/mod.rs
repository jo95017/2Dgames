//! What is on the stamps: a poster for every kind of food, animal and place in the clues.
//!
//! A picture runs from -85 to 85 across and from 0 to 184 up. To add one, write a function in
//! the file of its group and name it in [`drawing`].

mod beasts;
mod birds;
mod creatures;
mod dishes;
mod famous;
mod food;
mod monuments;
mod places;
mod sights;

use macroquad::math::Vec2;

use self::beasts::{Horned, Muzzle};
use self::birds::Plumage;
use super::kit::Art;
use super::scenery as s;
use crate::creature_detective_view::pictures::kit::{Eye, Gaze, Sketch, Temper, draw_eye};
use crate::creature_detective_view::pictures::{Draw, pictures as portraits};
use crate::shared::ink::{Ink, Place, hex};
use crate::stamp_mystery::facts::{self, Clue};

pub const HIGH: f32 = 184.0;

type Paint = fn(&mut Art);

#[derive(Clone, Copy)]
pub enum Drawing {
    Poster(Paint),
    /// One of Creature Detective's animals, by its species, in a landscape.
    Animal(&'static str, Paint),
}

use Drawing::{Animal, Poster};

fn saker_falcon(a: &mut Art) {
    let paint = Plumage {
        head: hex(0xf4e4c8),
        breast: hex(0xfff0d8),
        back: hex(0x9c6848),
        marks: Some(hex(0x7c4838)),
        belly: hex(0xfff0d8),
    };
    birds::hunter(a, hex(0xe86c38), hex(0xffd870), &paint);
}

fn fish_eagle(a: &mut Art) {
    let paint = Plumage {
        head: hex(0xfffaf0),
        breast: hex(0xfffaf0),
        back: hex(0x3c2c3c),
        marks: None,
        belly: hex(0xa84428),
    };
    birds::hunter(a, hex(0x1488a0), hex(0xffe490), &paint);
}

fn mandrill(a: &mut Art) {
    let paint = Muzzle {
        fur: hex(0x7c6c3c),
        skin: hex(0x4c3c58),
        ridge: hex(0x4c98f0),
        nose: hex(0xf02c38),
        beard: hex(0xf8b838),
    };
    beasts::muzzle(a, hex(0x0c7858), &paint);
}

fn drill(a: &mut Art) {
    let paint = Muzzle {
        fur: hex(0x8c7450),
        skin: hex(0x2c2438),
        ridge: hex(0x443c54),
        nose: hex(0x342c44),
        beard: hex(0xf0e8d8),
    };
    beasts::muzzle(a, hex(0x186ca0), &paint);
}

fn oryx(a: &mut Art) {
    let paint = Horned {
        coat: hex(0xfff8ec),
        face: hex(0xfff8ec),
        stripe: hex(0x4c2c34),
        horn: [
            (-8., 106., 9.),
            (3., 129., 8.),
            (14., 152., 6.),
            (24., 176., 2.),
        ],
        mane: None,
    };
    beasts::horned(a, hex(0xf07838), hex(0xc84848), &paint);
}

fn giant_sable(a: &mut Art) {
    let paint = Horned {
        coat: hex(0x3c2830),
        face: hex(0xfff0dc),
        stripe: hex(0x3c2830),
        horn: [
            (-8., 104., 13.),
            (4., 154., 12.),
            (44., 170., 9.),
            (78., 134., 2.),
        ],
        mane: Some(hex(0x24182c)),
    };
    beasts::horned(a, hex(0x18887c), hex(0x0c5454), &paint);
}

/// Where a clue is about one kind of a kind, and there is a truer picture of it.
fn special(code: &str, kind: &str) -> Option<Drawing> {
    Some(match (code, kind) {
        ("LK", "elephant") => Animal("Asian elephant", s::jungle),
        ("DJ", "fish") => Animal("whale shark", s::blue_water),
        ("KM", "fish") => Animal("West Indian Ocean coelacanth", s::dark_water),
        ("FJ", "lizard") => Animal("marine iguana", s::beach),
        ("HN", "parrot") => Animal("scarlet macaw", s::jungle),
        ("LC", "parrot") => {
            Poster(|a| creatures::parrot(a, [hex(0x2c78e8), hex(0x28a850), hex(0x146c50)]))
        }
        ("VC", "parrot") => {
            Poster(|a| creatures::parrot(a, [hex(0xf8e088), hex(0xc87838), hex(0x2c70c8)]))
        }
        ("GR", "temple") => Poster(places::column_temple),
        ("GT", "pyramid") => Poster(monuments::jungle_pyramid),
        ("MX", "pyramid") => Poster(places::stepped_pyramid),
        ("AE", "tower") => Poster(places::skyscraper),
        ("MY", "tower") => Poster(sights::twin_towers),
        ("CA", "tower") => Poster(sights::needle),
        ("KW", "tower") => Poster(sights::ball_towers),
        ("FR", "tower") => Poster(famous::eiffel),
        ("PT", "tower") => Poster(famous::belem),
        ("BR", "statue") => Poster(sights::open_arms),
        ("TL", "statue") => Poster(famous::christ_on_globe),
        ("BE", "statue") => Poster(sights::atomium),
        ("CL", "statue") => Poster(sights::stone_heads),
        ("UY", "statue") => Poster(sights::stone_fingers),
        ("SG", "statue") => Poster(sights::lion_fish),
        ("DK", "statue") => Poster(sights::mermaid),
        ("MN", "statue") => Poster(sights::rider),
        ("GD", "statue") => Poster(sights::sea_ring),
        ("KH", "temple") => Poster(famous::angkor),
        ("MM", "temple") => Poster(famous::pagoda),
        ("ID", "temple") => Poster(sights::bell_towers),
        ("LC", "mountain") => Poster(famous::pitons),
        ("ZA", "mountain") => Poster(famous::table),
        ("JP", "volcano") => Poster(famous::fuji),
        ("TZ", "volcano") => Poster(famous::kilimanjaro),
        ("BF" | "ML", "mosque") => Poster(famous::mud_mosque),
        ("NE", "mosque") => Poster(famous::mud_tower),
        ("PK", "mosque") => Poster(famous::red_mosque),
        ("QA", "palace") => Poster(famous::cube_museum),
        ("ER", "town") => Poster(famous::plane_house),
        ("SN", "lake") => Poster(famous::pink_lake),
        ("GB", "stones") => Poster(famous::stonehenge),
        ("LA", "stones") => Poster(famous::jars),
        ("AF", "rocks") => Poster(famous::niches),
        ("AU", "rocks") => Poster(famous::uluru),
        ("AZ", "rocks") => Poster(famous::burning_hill),
        ("CY", "rocks") => Poster(famous::sea_rock),
        ("IE", "rocks") => Poster(famous::cliffs),
        ("MR", "rocks") => Poster(famous::eye_of_rock),
        ("MU", "rocks") => Poster(famous::seven_colours),
        ("NG" | "SZ", "rocks") => Poster(famous::dome_rock),
        ("NR", "rocks") => Poster(famous::pinnacles),
        ("SO", "rocks") => Poster(famous::cape),
        ("ST", "rocks") => Poster(famous::needle),
        ("MU", "bird") => Poster(famous::dodo),
        ("US", "bird") => Poster(famous::eagle),
        ("AE", "bird") => Poster(saker_falcon),
        ("AG", "bird") => Poster(birds::puffed_frigatebird),
        ("CL", "bird") => Poster(birds::condor),
        ("CU", "bird") => Poster(birds::bee_hummingbird),
        ("DO", "bird") => Poster(birds::palmchat),
        ("GT", "bird") => Poster(birds::quetzal),
        ("GY", "bird") => Poster(birds::hoatzin),
        ("KI", "bird") => Poster(|a| birds::flying_frigatebird(a, true)),
        ("NR", "bird") => Poster(|a| birds::flying_frigatebird(a, false)),
        ("LV", "bird") => Poster(birds::wagtail),
        ("PG", "bird") => Poster(birds::bird_of_paradise),
        ("SD", "bird") => Poster(birds::secretarybird),
        ("SS", "bird") => Poster(fish_eagle),
        ("TT", "bird") => Poster(birds::scarlet_ibis),
        ("ZW", "bird") => Poster(birds::stone_bird),
        ("GA", "monkey") => Poster(mandrill),
        ("GQ", "monkey") => Poster(drill),
        ("PH", "monkey") => Poster(beasts::tarsier),
        ("AO", "antelope") => Poster(giant_sable),
        ("TZ", "antelope") => Poster(beasts::wildebeest),
        ("LS", "horse") => Poster(|a| creatures::horse(a, [hex(0x7c4838), hex(0x2c1830)], false)),
        ("MN", "horse") => Poster(|a| creatures::horse(a, [hex(0xd8a868), hex(0x3c2430)], true)),
        ("TM", "horse") => Poster(|a| creatures::horse(a, [hex(0xffc838), hex(0xfff0c0)], false)),
        ("AT", "cake") => Poster(dishes::chocolate_cake),
        ("NL", "cake") => Poster(dishes::stroopwafels),
        ("PT", "cake") => Poster(dishes::custard_tarts),
        ("UY", "bread") => Poster(dishes::steak_sandwich),
        ("GE", "flatbread") => Poster(dishes::cheese_boat),
        ("MC", "flatbread") => Poster(dishes::green_fritters),
        ("MX", "flatbread") => Poster(dishes::tacos),
        ("TG", "porridge") | ("LY", "stew") => Poster(dishes::pounded_yam),
        ("MA", "stew") => Poster(dishes::tagine),
        ("FR", "bread") => Poster(food::baguettes),
        ("DK", "bread") => Poster(food::open_sandwiches),
        ("MT", "temple") => Poster(places::stones),
        ("KR", "palace") => Poster(monuments::palace_gate),
        ("TH", "palace") => Poster(monuments::green_buddha),
        ("HN", "ruins") => Poster(monuments::altar_of_kings),
        ("IR", "ruins") => Poster(monuments::persepolis),
        ("LB", "ruins") => Poster(monuments::giant_columns),
        ("LY", "ruins") => Poster(monuments::seaside_city),
        ("IQ", "ruins") => Poster(famous::ziggurat),
        ("PE", "ruins") => Poster(sights::terraces),
        ("JO", "ruins") => Poster(sights::carved_cliff),
        ("TN", "ruins") => Poster(sights::arena),
        ("YE", "town") => Poster(sights::mud_town),
        ("MA", "town") => Poster(monuments::great_square),
        ("TG", "town") => Poster(monuments::tower_houses),
        ("BJ", "town") => Poster(sights::stilt_town),
        ("NZ", "town") => Poster(sights::hill_holes),
        ("RU", "church") => Poster(sights::onion_domes),
        ("UA", "church") => Poster(famous::many_domes),
        ("ES", "church") => Poster(famous::spires),
        ("ET", "church") => Poster(famous::sunken_church),
        ("CO", "church") => Poster(famous::salt_church),
        ("MG", "tree") => Poster(sights::baobabs),
        ("TM", "volcano") => Poster(sights::fire_pit),
        ("LK", "fort") => Poster(sights::great_rock),
        _ => return None,
    })
}

/// Whether a country's clue has a picture of its own, for the sheet of them all.
pub fn is_special(clue: Clue, country: usize) -> bool {
    let code = facts::countries()[country].code;
    facts::picture(clue, country).is_some_and(|kind| special(code, kind).is_some())
}

/// None for a kind that nobody has drawn.
pub fn drawing(kind: &str) -> Option<Drawing> {
    Some(match kind {
        "antelope" => Poster(oryx),
        "bat" => Animal("common pipistrelle", s::night),
        "bird" => Poster(birds::golden_falcon),
        "camel" => Poster(creatures::camel),
        "capybara" => Animal("capybara", s::river),
        "cat" => Poster(creatures::cat),
        "cheetah" => Animal("cheetah", s::savannah),
        "chimpanzee" => Animal("chimpanzee", s::jungle),
        "crocodile" => Animal("Nile crocodile", s::river),
        "dog" => Poster(creatures::dog),
        "elephant" => Animal("African bush elephant", s::waterhole),
        "fish" => Poster(creatures::fish),
        "flamingo" => Animal("greater flamingo", s::lagoon),
        "fox" => Poster(creatures::fox),
        "frog" => Animal("common frog", s::pond),
        "giraffe" => Animal("giraffe", s::treetops),
        "goat" => Poster(creatures::goat),
        "gorilla" => Animal("western gorilla", s::jungle),
        "hamster" => Poster(creatures::hamster),
        "hippopotamus" => Animal("hippopotamus", s::river),
        "horse" => Poster(|a| creatures::horse(a, [hex(0xb85030), hex(0x3c1834)], false)),
        "jellyfish" => Animal("moon jellyfish", s::dark_water),
        "kangaroo" => Animal("red kangaroo", s::outback),
        "kiwi" => Animal("North Island brown kiwi", s::moonlight),
        "lemur" => Animal("ring-tailed lemur", s::jungle),
        "leopard" => Animal("leopard", s::moonlight),
        "lion" => Animal("lion", s::savannah),
        "lizard" => Animal("Komodo dragon", s::beach),
        "llama" => Poster(creatures::llama),
        "monkey" => Poster(creatures::monkey),
        "okapi" => Animal("okapi", s::jungle),
        "panda" => Animal("giant panda", s::bamboo),
        "parrot" => Poster(|a| creatures::parrot(a, [hex(0x7c40b8), hex(0x5c2c98), hex(0x209060)])),
        "penguin" => Poster(creatures::penguin),
        "puffin" => Animal("Atlantic puffin", s::open_sea),
        "rabbit" => Poster(creatures::rabbit),
        "reindeer" => Animal("reindeer", s::ice),
        "sheep" => Poster(creatures::sheep),
        "soldier" => Poster(creatures::soldier),
        "tiger" => Animal("tiger", s::jungle),
        "tortoise" => Animal("Aldabra giant tortoise", s::beach),
        "toucan" => Animal("toco toucan", s::jungle),

        "beans" => Poster(food::beans),
        "bread" => Poster(food::flatbread),
        "cake" => Poster(food::cake),
        "cheese" => Poster(food::cheese),
        "chicken" => Poster(food::chicken),
        "chips" => Poster(food::chips),
        "chocolate" => Poster(food::chocolate),
        "coconut" => Poster(food::coconut),
        "coffee" => Poster(food::coffee),
        "dumpling" => Poster(food::dumpling),
        "flatbread" => Poster(food::flatbread),
        "fruit" => Poster(food::fruit),
        "meat" => Poster(food::meat),
        "noodles" => Poster(food::noodles),
        "palm" => Poster(food::palm),
        "pizza" => Poster(food::pizza),
        "porridge" => Poster(food::porridge),
        "rice" => Poster(food::rice),
        "salad" => Poster(food::salad),
        "sausage" => Poster(food::sausage),
        "soup" => Poster(food::soup),
        "spice" => Poster(food::spice),
        "stew" => Poster(food::stew),
        "sushi" => Poster(food::sushi),
        "sweet" => Poster(food::sweet),
        "tea" => Poster(food::tea),
        "vegetables" => Poster(food::vegetables),

        "beach" => Poster(places::beach),
        "bridge" => Poster(places::bridge),
        "canal" => Poster(places::canal),
        "castle" => Poster(places::castle),
        "cave" => Poster(places::cave),
        "church" => Poster(places::church),
        "desert" => Poster(places::desert),
        "fjord" => Poster(places::fjord),
        "forest" => Poster(places::forest),
        "fort" => Poster(places::fort),
        "geyser" => Poster(places::geyser),
        "glacier" => Poster(places::glacier),
        "harbour" => Poster(places::harbour),
        "hills" => Poster(places::hills),
        "island" => Poster(places::island),
        "lake" => Poster(places::lake),
        "monument" => Poster(places::monument),
        "mosque" => Poster(places::mosque),
        "mountain" => Poster(places::mountain),
        "palace" => Poster(places::palace),
        "pyramid" => Poster(places::pyramid),
        "reef" => Poster(places::reef),
        "river" => Poster(places::river),
        "rocket" => Poster(places::rocket),
        "rocks" => Poster(places::rocks),
        "ruins" => Poster(sights::old_walls),
        "ship" => Poster(places::ship),
        "statue" => Poster(famous::liberty),
        "stones" => Poster(places::stones),
        "temple" => Poster(places::temple),
        "tomb" => Poster(places::tomb),
        "tower" => Poster(famous::pisa),
        "town" => Poster(places::town),
        "tree" => Poster(places::tree),
        "volcano" => Poster(places::volcano),
        "wall" => Poster(places::wall),
        "waterfall" => Poster(places::waterfall),
        "windmill" => Poster(places::windmill),
        _ => return None,
    })
}

/// The picture for a clue in words. A capital is any city, and neighbours are a signpost, or an
/// island for a country that has none.
pub fn of(clue: Clue, country: usize) -> Drawing {
    let known = &facts::countries()[country];
    match (clue, facts::picture(clue, country)) {
        (_, Some(kind)) => special(known.code, kind)
            .or_else(|| drawing(kind))
            .unwrap_or(Poster(creatures::blank)),
        (Clue::Neighbours, _) if known.neighbours.is_empty() => Poster(places::island),
        (Clue::Neighbours, _) => Poster(places::signpost),
        _ => Poster(places::city),
    }
}

/// What stands for a country in the album: its food or animal, or its place to see, whichever
/// fewer others have.
pub fn best(country: usize) -> Drawing {
    let all = 0..facts::countries().len();
    let others = |clue: Clue| {
        let kind = facts::picture(clue, country);
        let same = |&other: &usize| facts::picture(clue, other) == kind;
        all.clone().filter(same).count()
    };
    let clue = if others(Clue::Taste) <= others(Clue::Landmark) {
        Clue::Taste
    } else {
        Clue::Landmark
    };
    of(clue, country)
}

/// Draws an animal in a square `side` across about this place.
pub fn animal(ink: &mut Ink, species: &str, middle: Vec2, side: f32, coarse: f32) {
    let draw: Option<Draw> = portraits()
        .find(|(name, ..)| *name == species)
        .map(|&(_, draw, _)| draw);
    let Some(draw) = draw else {
        return;
    };
    let mut eyes: Vec<Eye> = Vec::new();
    draw(&mut Sketch {
        ink,
        eyes: &mut eyes,
        place: Place::new(middle).scaled(side / 200.0, side / 200.0),
        coarse,
    });
    let gaze = Gaze {
        temper: Temper::Itself,
        towards: middle - Vec2::new(side, 0.0),
        // Between blinks.
        time: 1.0,
    };
    for eye in &eyes {
        draw_eye(ink, &Place::new(Vec2::ZERO), eye, &gaze, 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_picture_is_drawn_and_every_animal_has_a_portrait() {
        for clue in [Clue::Taste, Clue::Landmark] {
            for kind in facts::pictures(clue) {
                assert!(drawing(kind).is_some(), "{kind} is missing");
            }
            for country in 0..facts::countries().len() {
                if let Animal(species, _) = of(clue, country) {
                    let known = portraits().any(|(name, ..)| *name == species);
                    assert!(known, "no portrait of {species}");
                }
            }
        }
        assert!(drawing("spaceship").is_none());
    }
}
