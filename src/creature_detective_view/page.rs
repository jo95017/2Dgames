//! The page that ends a case: the animal's card, and what became of it.

use macroquad::math::{Vec2, vec2};

use super::badge::Badge;
use super::desk::{button, fit, hand, mark, note};
use super::detective::{Droop, Feel, droop, wren};
use super::mysteries::Mystery;
use super::newspaper::{self, LOWERED};
use super::office::{GOLD, JADE, NIGHT, RUBY, glass};
use super::pictures::kit::{CREAM, DARK, Temper};
use super::pictures::{Album, LARGE};
use super::wall::{framed, gaze};
use crate::creature_detective::{CASES, Phase, World, facts};
use crate::shared::ink::{Ink, Place, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, raised};
use crate::shared::random::hash;

/// The button that goes on.
pub const NEXT: (Vec2, Vec2) = (vec2(540.0, 646.0), vec2(330.0, 50.0));

/// Slips that fit on the page.
const SLIPS: usize = 2;

pub struct Page<'a> {
    pub world: &'a World,
    pub album: &'a Album,
    pub badge: &'a Badge,
    /// Points for this case.
    pub points: u32,
    /// Seconds that the page has been up.
    pub age: f32,
    pub mystery: &'a Mystery,
    pub paper: &'a Print,
    pub time: f32,
    pub pointer: Vec2,
}

impl Page<'_> {
    /// Whether this is good news.
    fn solved(&self) -> bool {
        match self.world.phase {
            Phase::Told => self.world.named.is_some(),
            _ => !self.missed(),
        }
    }

    /// Whether it got away. The page stays up for a moment after the whole game is lost.
    fn missed(&self) -> bool {
        matches!(self.world.phase, Phase::Missed | Phase::Lost)
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        let (world, age, time) = (self.world, self.age, self.time);
        let animal = world.wall[world.secret].animal;
        let about = &facts::animals()[animal];
        let solved = self.solved();
        let told = world.phase == Phase::Told;

        let feel = match (solved, told) {
            (true, _) => Feel::Glad,
            (false, true) => Feel::Calm,
            _ => Feel::Oops,
        };
        let dog = Droop {
            feel,
            hat: !told,
            towards: vec2(300.0, 330.0),
            time,
        };
        droop(ink, vec2(1_106.0, 640.0), 1.42, &dog);
        let foot =
            |ink: &mut Ink, y: f32, tall: f32, colour| ink.rect(880.0, y, 420.0, tall, colour);
        foot(ink, 640.0, 90.0, hex(0x8c4438));
        foot(ink, 634.0, 7.0, mix(hex(0x8c4438), GOLD, 0.45));
        wren(
            ink,
            vec2(1_212.0, 640.0),
            1.4,
            feel,
            vec2(300.0, 330.0),
            time,
        );

        // The file, which lands on the desk.
        let drop = 30.0 * (1.0 - age * 6.0).max(0.0);
        let paper = |ink: &mut Ink, grow: f32, colour| {
            ink.convex(
                &[
                    vec2(24.0 - grow, 100.0 - drop),
                    vec2(898.0 + grow, 92.0 - drop),
                    vec2(904.0 + grow, 712.0),
                    vec2(20.0 - grow, 716.0),
                ],
                colour,
            );
        };
        paper(ink, 0.0, hex(0xc88c48));
        ink.convex(
            &[
                vec2(60.0, 82.0 - drop),
                vec2(300.0, 80.0 - drop),
                vec2(322.0, 104.0 - drop),
                vec2(40.0, 104.0 - drop),
            ],
            hex(0xc88c48),
        );
        ink.convex(
            &[
                vec2(34.0, 112.0 - drop),
                vec2(888.0, 106.0 - drop),
                vec2(892.0, 704.0),
                vec2(30.0, 706.0),
            ],
            CREAM,
        );

        let solved_by = match self.badge.name() {
            Some(name) => format!("CASE SOLVED, DETECTIVE {name}!"),
            None => "CASE SOLVED!".to_owned(),
        };
        let title = match (world.phase, solved) {
            (Phase::Told, true) => "GOT IT!",
            (Phase::Told, false) => "SO THAT WAS IT!",
            (_, true) => solved_by.as_str(),
            _ => "IT GOT AWAY!",
        };
        let style = Style::new(60.0, if solved { GOLD } else { hex(0xff8c9c) }).weight(0.21);
        let wide = letters.width(title, &style);
        let size = style.size * (850.0 / wide).min(1.0);
        let style = Style { size, ..style };
        let y = 14.0 + (60.0 - size) / 2.0;
        raised(ink, letters, title, vec2(36.0, y), &style, DARK);

        let temper = if told && !solved {
            Temper::Itself
        } else {
            Temper::Glad
        };
        let (middle, tilt) = (vec2(268.0, 344.0 - drop), -0.018);
        framed(
            ink,
            self.album,
            animal,
            middle,
            LARGE,
            tilt,
            &gaze(temper, self.pointer, time),
        );
        self.stamp(ink, letters, solved);
        if self.missed() {
            let card = Place::new(middle).turned(tilt);
            let shifty = gaze(Temper::Shifty, self.pointer, time);
            newspaper::hide(ink, self.paper, &card, &shifty, age);
            if age < LOWERED {
                let style = Style::new(34.0, NIGHT).weight(0.19).narrow(0.88);
                let words = "WHO IS THAT BEHIND THE EVENING PAPER?";
                for (k, line) in letters.lines(words, &style, 350.0).iter().enumerate() {
                    letters.write(ink, line, vec2(512.0, 150.0 + 46.0 * k as f32), &style);
                }
                return;
            }
        }

        let left = 512.0;
        let most = 360.0;
        let mut y = 130.0;
        let everyday = Style::new(40.0, RUBY).weight(0.2).narrow(0.86);
        for line in letters.lines(about.everyday, &everyday, most) {
            fit(ink, letters, &line, vec2(left, y), &everyday, most);
            y += 48.0;
        }
        if about.species != about.everyday {
            let style = hand(20.0, hex(0x5c38b0)).weight(0.19);
            for line in letters.lines(about.species, &style, most) {
                letters.write(ink, &line, vec2(left, y), &style);
                y += 27.0;
            }
        }
        y += 8.0;
        ink.rect(left, y, most, 3.0, GOLD);
        y += 18.0;
        let fact = hand(20.0, NIGHT).light();
        for line in letters.lines(about.fact, &fact, most) {
            letters.write(ink, &line, vec2(left, y), &fact);
            y += 29.0;
        }
        let y = self.verdict(ink, letters, vec2(left, y + 12.0), most);
        if !self.missed() {
            self.excuse(ink, letters, vec2(left, y), most);
        }
        if solved {
            stars(ink, age);
        }
        let last = !self.missed() && world.number == CASES;
        let word = match (self.missed(), world.glasses) {
            (true, 0) => "OH DEAR  -  ENTER",
            (true, _) => "TRY ANOTHER  -  ENTER",
            _ if last => "THE END  -  ENTER",
            _ => "NEXT CASE  -  ENTER",
        };
        button(ink, letters, NEXT, word, JADE, true);
    }

    /// What the file says on the outside, thumped on with a rubber stamp.
    fn stamp(&self, ink: &mut Ink, letters: &Lettering, solved: bool) {
        let age = self.age - 0.45;
        if age < 0.0 {
            return;
        }
        let world = self.world;
        let (word, colour) = match (world.phase, solved) {
            _ if self.missed() => ("ESCAPED", RUBY),
            (_, true) => ("CLOSED", JADE),
            _ => ("OWNED UP", hex(0x5c38b0)),
        };
        let size = 38.0 * (1.0 + 1.2 * (1.0 - age / 0.12).max(0.0));
        let style = Style::new(size, colour).weight(0.2).spread(0.05).centred();
        let middle = vec2(158.0, 634.0);
        let half = vec2(letters.width(word, &style) / 2.0 + 18.0, size / 2.0 + 14.0);
        let tilt = |x: f32, y: f32| middle + vec2(x, y - x * 0.05) * half;
        let edge = [
            tilt(-1.0, -1.0),
            tilt(1.0, -1.0),
            tilt(1.0, 1.0),
            tilt(-1.0, 1.0),
        ];
        ink.stroke(&edge, 5.0, colour, true);
        letters.write(ink, word, middle - vec2(0.0, size / 2.0), &style);
        let asked = world.asked.len() + world.unsure.len();
        let asked = if asked == 1 {
            "1 QUESTION".to_owned()
        } else {
            format!("{asked} QUESTIONS")
        };
        let slips = match world.wrong {
            0 => "NO WRONG GUESSES".to_owned(),
            1 => "1 WRONG GUESS".to_owned(),
            wrong => format!("{wrong} WRONG GUESSES"),
        };
        let small = hand(17.0, mix(NIGHT, CREAM, 0.2)).weight(0.18);
        letters.write(ink, &asked, vec2(306.0, 610.0), &small);
        if world.phase != Phase::Told {
            letters.write(ink, &slips, vec2(306.0, 638.0), &small);
        }
    }

    /// How the night's mystery ended, just above the button, if there is room for it.
    fn excuse(&self, ink: &mut Ink, letters: &Lettering, below: Vec2, most: f32) {
        let words = hand(19.0, hex(0x5c38b0)).weight(0.19);
        let asked = hand(16.0, RUBY).weight(0.19);
        let question = letters.lines(self.mystery.question, &asked, most);
        let excuse = letters.lines(self.mystery.excuse, &words, most);
        let tall = 14.0 + 22.0 * question.len() as f32 + 26.0 * excuse.len() as f32;
        let mut y = NEXT.0.y - 8.0 - tall;
        if y < below.y {
            return;
        }
        ink.rect(below.x, y, most, 2.0, mix(CREAM, RUBY, 0.5));
        y += 12.0;
        for line in &question {
            letters.write(ink, line, vec2(below.x, y), &asked);
            y += 22.0;
        }
        for line in &excuse {
            letters.write(ink, line, vec2(below.x, y), &words);
            y += 26.0;
        }
    }

    /// The points, the broken glass, or the answers that the books do not agree with. Gives
    /// back where it ends.
    fn verdict(&self, ink: &mut Ink, letters: &Lettering, at: Vec2, most: f32) -> f32 {
        let world = self.world;
        if self.missed() {
            // It has just come apart.
            glass(ink, at + vec2(22.0, 24.0), 16.0, false);
            let left = match world.glasses {
                0 => "THAT WAS THE LAST MAGNIFYING GLASS".to_owned(),
                1 => "A MAGNIFYING GLASS IS BROKEN. ONE LEFT".to_owned(),
                left => format!("A MAGNIFYING GLASS IS BROKEN. {left} LEFT"),
            };
            let style = hand(18.0, RUBY).weight(0.19);
            for (k, line) in letters.lines(&left, &style, most - 70.0).iter().enumerate() {
                letters.write(ink, line, at + vec2(66.0, 6.0 + 26.0 * k as f32), &style);
            }
            return at.y + 60.0;
        }
        if world.slips.is_empty() {
            if self.points > 0 {
                let shown = (self.points as f32 * (self.age / 0.7).min(1.0)) as u32;
                note(
                    ink,
                    letters,
                    &format!("+{shown} POINTS"),
                    at + vec2(most / 2.0, 34.0),
                    30.0,
                    GOLD,
                    NIGHT,
                );
            } else {
                let style = hand(18.0, hex(0x5c38b0)).weight(0.19);
                let words = if world.denied.contains(&world.secret) {
                    "THE DETECTIVE DID SAY SO, AND WAS TOLD NO"
                } else {
                    "EVERY ANSWER WAS TRUE. THE DETECTIVE HAS SOME READING TO DO"
                };
                for (k, line) in letters.lines(words, &style, most).iter().enumerate() {
                    letters.write(ink, line, at + vec2(0.0, 26.0 * k as f32), &style);
                }
            }
            return at.y + 78.0;
        }
        let mut y = at.y;
        let head = hand(17.0, RUBY).weight(0.19);
        letters.write(ink, "THE BOOKS SAY SOMETHING ELSE:", vec2(at.x, y), &head);
        y += 26.0;
        for &(question, said) in world.slips.iter().take(SLIPS) {
            let words = hand(16.0, NIGHT).light();
            for line in letters.lines(facts::questions()[question].text, &words, most - 76.0) {
                letters.write(ink, &line, vec2(at.x, y), &words);
                y += 22.0;
            }
            let truth = if said { "NO" } else { "YES" };
            let colour = if said { RUBY } else { JADE };
            mark(ink, vec2(at.x + most - 52.0, y - 14.0), 7.0, !said, colour);
            letters.write(
                ink,
                truth,
                vec2(at.x + most - 38.0, y - 22.0),
                &hand(16.0, colour).weight(0.2),
            );
            y += 6.0;
        }
        if world.slips.len() > SLIPS {
            let more = format!(
                "AND {} MORE. EVEN DETECTIVES LOOK THINGS UP",
                world.slips.len() - SLIPS
            );
            fit(
                ink,
                letters,
                &more,
                vec2(at.x, y),
                &hand(15.0, hex(0x5c38b0)).light(),
                most,
            );
            y += 22.0;
        }
        y
    }
}

fn stars(ink: &mut Ink, age: f32) {
    if age > 3.0 {
        return;
    }
    for k in 0..40_i64 {
        let chance = |i: i64| hash(90, k * 5 + i);
        let way = Vec2::from_angle(-0.3 - 2.5 * chance(0)) * (260.0 + 420.0 * chance(1));
        let at = vec2(640.0, 560.0) + way * age + vec2(0.0, 330.0) * age * age;
        let colour = [GOLD, hex(0xff6470), hex(0x6cf0a0), hex(0x84c4ff), CREAM][k as usize % 5];
        chip(
            ink,
            at,
            9.0 + 9.0 * chance(2),
            fade(colour, (3.0 - age).min(1.0)),
        );
    }
}
