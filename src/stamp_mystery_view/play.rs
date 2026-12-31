//! The pages of a letter: its clues on the left and the countries on the right, or the map.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::book::{
    self, GOLD, PAPER, RED, SHADE, WORDS, button, colours, envelope, footprint, ink_pad,
    little_envelope, middle, mount, photo_corners, seal,
};
use super::charts::{self, Lit, MAP};
use super::country::{Page, Why};
use super::game::{HOP, SORRY, Spot, StampMystery, Stand};
use super::kit::{INK, WHITE};
use super::plane::plane;
use super::props::Props;
use super::robin::{self, Mood, Pose, robin};
use super::stamps::{Face, STAMP, Shown, ghost};
use super::words;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::stamp_mystery::facts::{self, Clue};
use crate::stamp_mystery::map;
use crate::stamp_mystery::{LETTERS, NAMES, Phase, World};

/// The button for the next clue, on a page and beside the map.
pub const MORE: Rect = Rect::new(664.0, 632.0, 420.0, 58.0);
pub const MORE_BY_MAP: Rect = Rect::new(26.0, 640.0, 222.0, 56.0);
/// Back to the map of the world.
pub const OUT: Rect = Rect::new(1022.0, 62.0, 234.0, 48.0);

/// The newest clue's stamp, and the room for its words.
const NEWEST: Vec2 = vec2(164.0, 212.0);
const TEXT: Rect = Rect::new(306.0, 118.0, 306.0, 212.0);
const NEW_SCALE: f32 = 1.12;
/// The older clues, one under another.
const OLDER: Rect = Rect::new(38.0, 350.0, 584.0, 342.0);

/// Where the countries of a page are.
const CHOICES: Rect = Rect::new(662.0, 118.0, 576.0, 496.0);
const GAP: f32 = 12.0;

/// A country's place on a page of so many.
pub fn choice(k: usize, count: usize) -> Rect {
    let columns = match count {
        0..=6 => 2,
        7..=12 => 3,
        _ => 4,
    };
    let rows = count.div_ceil(columns);
    let size = vec2(
        (CHOICES.w + GAP) / columns as f32 - GAP,
        (CHOICES.h + GAP) / rows as f32 - GAP,
    );
    let at = vec2((k % columns) as f32, (k / columns) as f32) * (size + GAP);
    Rect::new(CHOICES.x + at.x, CHOICES.y + at.y, size.x, size.y)
}

/// Where an ink pad is.
pub fn pad(k: usize) -> Vec2 {
    vec2(816.0 + 50.0 * k as f32, 27.0)
}

/// The height of each older clue, when there are so many.
fn row(count: usize) -> f32 {
    (OLDER.h / count.max(1) as f32).min(106.0)
}

/// Where the postmaster stands: in the room that the clues leave him.
pub fn stand(world: &World) -> Stand {
    let (x, y, size) = match world.shown {
        0 | 1 => (520.0, 688.0, 1.5),
        2 => (520.0, 690.0, 1.3),
        3 => (536.0, 692.0, 0.86),
        _ => (1168.0, 692.0, 0.54),
    };
    Stand {
        at: vec2(x, y),
        size,
    }
}

/// 0 before it has begun and 1 once it is over, slower at the end.
fn eased(age: f32, long: f32) -> f32 {
    let left = 1.0 - (age / long).clamp(0.0, 1.0);
    1.0 - left * left
}

impl StampMystery {
    pub(super) fn scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let colours = colours(world.number);
        let swapped = world.is_swapped();
        let own_page = matches!(
            world.phase,
            Phase::Solved | Phase::Missed | Phase::Won | Phase::Lost
        );
        ink.print(&props.spread(world.number, own_page || !swapped));

        if own_page {
            let why = match world.phase {
                Phase::Solved | Phase::Won => Why::Solved {
                    points: self.show.earned.0,
                    new: self.show.earned.1,
                },
                _ => Why::Missed,
            };
            // The last page stays while the game ends.
            let over = matches!(world.phase, Phase::Won | Phase::Lost);
            let page = Page {
                country: world.secret,
                why,
                colours,
                age: world.phase_time + if over { 9.0 } else { 0.0 },
                time: world.time,
                props,
                count: world.album.count(),
                pointed: super::country::NEXT.contains(self.pointer),
            };
            page.draw(ink, letters);
            return;
        }

        if swapped {
            self.map(ink, letters, props);
        } else {
            self.clues(ink, letters, props);
            self.choices(ink, letters);
        }
        self.more(ink, letters);
        for track in &self.show.tracks {
            if track.age > 0.0 {
                let strength = 1.0 - track.age / 5.0;
                footprint(ink, track.at, track.way, track.size, strength);
            }
        }
        if !swapped {
            self.postmaster(ink);
        }
        if world.phase == Phase::Arriving && world.number > 1 {
            book::turning(ink, world.phase_time / 0.6);
        }
    }

    /// Words over the scene, which hold still when it shakes.
    pub(super) fn front(&self, ink: &mut Ink, letters: &Lettering) {
        self.gauges(ink, letters);
        for pop in &self.show.pops {
            let grow = eased(pop.age, 0.25);
            let gone = ((pop.age - 1.2) / 0.6).clamp(0.0, 1.0);
            let at = pop.at - vec2(0.0, 9.0 * eased(pop.age, 1.2));
            let style = Style::new(30.0 * (0.5 + 0.5 * grow), fade(pop.colour, 1.0 - gone))
                .weight(0.22)
                .centred();
            letters.write(ink, &pop.text, at, &style);
        }
    }

    fn gauges(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        let pale = hex(0xffe4b8);
        let small = Style::new(16.0, pale).weight(0.2).spread(0.05).light();
        let large = Style::new(27.0, WHITE).weight(0.19).light();
        let y = 18.0;
        letters.write(ink, "LETTER", vec2(22.0, y), &small);
        let number = format!("{} OF {LETTERS}", world.number);
        letters.write(ink, &number, vec2(108.0, 13.0), &large);
        for k in 1..=LETTERS {
            let at = vec2(226.0 + 27.0 * k as f32, 26.0);
            let (paper, line) = match k.cmp(&world.number) {
                std::cmp::Ordering::Less => (hex(0x28b468), hex(0x0c5c38)),
                std::cmp::Ordering::Equal => (WHITE, RED),
                std::cmp::Ordering::Greater => (fade(pale, 0.3), fade(INK, 0.5)),
            };
            let size = if k == world.number { 13.0 } else { 9.5 };
            little_envelope(ink, at, size, paper, line);
        }
        let skill = NAMES[usize::from(world.skill.level.clamp(1, 5) - 1)];
        let gold = Style {
            colour: GOLD,
            ..small
        };
        letters.write(ink, skill, vec2(484.0, y), &gold);
        letters.write(ink, "INK", vec2(780.0, y), &small.right());
        for k in 0..3 {
            let full = k < world.pads as usize;
            let used = k == world.pads as usize && self.show.wrong < 0.4;
            let size = if used { 1.25 } else { 0.92 };
            ink_pad(ink, pad(k), size, full);
        }
        letters.write(ink, "SCORE", vec2(1_060.0, y), &small);
        let score = world.score.to_string();
        letters.write(ink, &score, vec2(1_254.0, 13.0), &large.right());
    }

    fn clues(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let colours = colours(world.number);
        let accent = mix(colours.mount, INK, 0.15);
        let count = world.shown;
        let Some(&newest) = world.clues.get(count.wrapping_sub(1)) else {
            return;
        };
        let older = count - 1;
        if older < 3 {
            let place = Rect::new(66.0, 356.0, 410.0, 306.0);
            envelope(ink, letters, place, colours.light);
        }

        let head = Style::new(20.0, accent).weight(0.2).spread(0.05);
        let text = format!("CLUE {count} OF {}", world.clues.len());
        let face = Face::Clue(newest, world.secret);
        // A flag, or a map, has a wider stamp and few words.
        let wider = (face.size().x - STAMP.x) * NEW_SCALE;
        let place = NEWEST + vec2(wider / 2.0, 0.0);
        let words_at = TEXT.x + wider;
        letters.write(ink, &text, vec2(words_at, 84.0), &head);
        let t = eased(self.show.clue, 0.34);
        let half = face.size() * NEW_SCALE / 2.0 + 7.0;
        let card = Rect::new(
            place.x - half.x,
            place.y - half.y,
            half.x * 2.0,
            half.y * 2.0,
        );
        mount(ink, card, colours.mount, false);
        if self.show.clue > 0.0 {
            let far = 1.0 - t;
            let settle = (self.show.clue * 21.0).sin() * 0.02 * (1.0 - self.show.clue).max(0.0);
            let scale = NEW_SCALE + 0.5 * far;
            Shown::new(place - vec2(0.0, 190.0 * far), scale)
                .turned(0.02 + 0.5 * far + settle)
                .lifted(90.0 * far)
                .draw(ink, letters, &props.prints, face);
            if t >= 1.0 {
                photo_corners(ink, card, 20.0, hex(0x140c24));
            }
            let style = Style::new(31.0, WORDS).weight(0.18).light();
            let said = facts::text(newest, world.secret);
            let block = words::fit(letters, &said, &style, vec2(TEXT.w - wider, TEXT.h));
            block.write(ink, letters, vec2(words_at, TEXT.y));
        }

        // The others, with the latest on top.
        let tall = row(older);
        let slide = 1.0 - eased(self.show.clue, 0.3);
        for (k, &clue) in world.seen()[..older].iter().rev().enumerate() {
            let y = OLDER.y + (k as f32 - slide) * tall;
            if k == 0 && slide > 0.6 {
                continue;
            }
            let strip = Rect::new(OLDER.x, y, OLDER.w, tall - 7.0);
            ink.rect(
                strip.x + 3.0,
                strip.y + 4.0,
                strip.w,
                strip.h,
                fade(INK, 0.3),
            );
            ink.rect(strip.x, strip.y, strip.w, strip.h, hex(0xfff8e8));
            ink.rect(strip.x, strip.y, 6.0, strip.h, colours.light);
            let scale = (strip.h - 5.0) / STAMP.y;
            let face = Face::Clue(clue, world.secret);
            let long = face.size().x * scale;
            let across = 18.0 + long;
            let at = vec2(strip.x + 12.0 + long / 2.0, middle(strip).y);
            Shown::new(at, scale).draw(ink, letters, &props.prints, face);
            let style = Style::new(21.0, WORDS).weight(0.175).lightest();
            let said = facts::text(clue, world.secret);
            let room = vec2(strip.w - across - 18.0, strip.h - 10.0);
            let block = words::fit(letters, &said, &style, room);
            block.write_middle(ink, letters, vec2(strip.x + across + 8.0, middle(strip).y));
        }
    }

    fn choices(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        let colours = colours(world.number);
        let head = Style::new(27.0, mix(colours.mount, INK, 0.15))
            .weight(0.2)
            .spread(0.02);
        letters.write(ink, "WHERE IS IT FROM?", vec2(CHOICES.x + 4.0, 78.0), &head);
        self.worth(ink, letters, vec2(1_198.0, 83.0), 33.0);

        let count = world.page.len();
        for (k, &country) in world.page.iter().enumerate() {
            let place = choice(k, count);
            let arrival = match world.phase {
                Phase::Arriving => eased(
                    world.phase_time - 0.55 - 0.5 * k as f32 / count as f32,
                    0.25,
                ),
                _ => 1.0,
            };
            if arrival <= 0.0 {
                continue;
            }
            let tried = world.tried.contains(&country);
            let chosen = self.spot == Spot::Choice(k) && world.phase == Phase::Reading;
            let place = Rect::new(place.x, place.y + 20.0 * (1.0 - arrival), place.w, place.h);
            let colour = if tried {
                mix(SHADE, hex(0x8c7c9c), 0.45)
            } else {
                colours.mount
            };
            mount(ink, place, colour, chosen);
            let light = if chosen {
                hex(0xffdc70)
            } else {
                mix(colour, WHITE, 0.16)
            };
            ghost(
                ink,
                vec2(place.x, place.y) + 9.0,
                vec2(place.w, place.h) - 18.0,
                light,
            );
            let corner = if chosen { hex(0x7c3410) } else { hex(0x140c24) };
            photo_corners(ink, place, if count > 9 { 13.0 } else { 18.0 }, corner);
            let paint = match (chosen, tried) {
                (true, _) => WORDS,
                (_, true) => mix(WORDS, SHADE, 0.2),
                _ => WHITE,
            };
            let most = match count {
                0..=4 => 46.0,
                5..=6 => 38.0,
                7..=9 => 27.0,
                10..=12 => 25.0,
                _ => 21.0,
            };
            let style = Style::new(most, paint).weight(0.185).centred();
            // Small letters need fewer corners.
            let style = if count > 12 {
                style.lightest()
            } else {
                style.light()
            };
            let name = facts::countries()[country].name;
            let room = vec2(place.w - 14.0, place.h - 28.0);
            let block = words::fit(letters, name, &style, room);
            block.write_middle(ink, letters, middle(place));
            if tried {
                let fresh = self.show.mistaken == Some(country);
                let t = if fresh {
                    eased(self.show.wrong, 0.2)
                } else {
                    1.0
                };
                // In the corner, so that the name can still be read.
                let corner = vec2(place.right() - 21.0, place.y + 21.0);
                self.refused(ink, letters, corner, 28.0 * (2.4 - 1.4 * t));
            }
        }
    }

    /// The mark of the rubber stamp on a country that it is not.
    fn refused(&self, ink: &mut Ink, letters: &Lettering, at: Vec2, size: f32) {
        let red = fade(RED, 0.9);
        let radius = (size * 0.8).min(46.0);
        ink.ring(at, radius, radius * 0.13, red);
        let bar = vec2(0.72, -0.72) * radius;
        ink.line(at - bar, at + bar, radius * 0.13, red);
        let tag = Rect::new(
            at.x - radius * 0.62,
            at.y - radius * 0.34,
            radius * 1.24,
            radius * 0.68,
        );
        ink.rect(tag.x, tag.y, tag.w, tag.h, RED);
        let style = Style::new(radius * 0.44, WHITE).weight(0.22).centred();
        letters.write(ink, "NO", at - vec2(0.0, radius * 0.22), &style);
    }

    fn worth(&self, ink: &mut Ink, letters: &Lettering, at: Vec2, radius: f32) {
        let pulse = (1.0 - self.show.clue.max(0.0) * 2.5).max(0.0);
        seal(ink, letters, at, radius, self.world.worth(), pulse);
    }

    fn more(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        let mut place = self.more_place();
        let left = world.clues.len() - world.shown;
        if self.show.refused < 0.3 {
            place.x += 5.0 * (self.show.refused * 60.0).sin();
        }
        let chosen = self.spot == Spot::More && world.phase == Phase::Reading;
        let (text, colour) = if left == 0 {
            ("NO MORE CLUES", hex(0x7c6c8c))
        } else {
            ("NEXT CLUE", RED)
        };
        button(ink, letters, place, (text, "C"), colour, chosen);
    }

    /// How he feels, and where he is.
    fn postmaster(&self, ink: &mut Ink) {
        let show = &self.show;
        let t = (show.hop / HOP).clamp(0.0, 1.0);
        let up = if t < 1.0 {
            (t * 3.0 * std::f32::consts::PI).sin().abs() * 30.0
        } else {
            0.0
        };
        let at = show.from.at.lerp(show.to.at, t);
        let size = show.from.size + (show.to.size - show.from.size) * t;
        // Now and then he hops on the spot.
        let idle = self.world.time % 6.3;
        let up = if t >= 1.0 && idle < 0.35 && show.wrong > SORRY {
            (idle / 0.35 * std::f32::consts::PI).sin() * 16.0 * size
        } else {
            up
        };
        let mood = if show.wrong < SORRY * 0.5 {
            Mood::Shocked
        } else if show.wrong < SORRY {
            Mood::Sad
        } else if self.world.phase == Phase::Arriving {
            Mood::Glad
        } else if t < 1.0 {
            Mood::Calm
        } else {
            Mood::Thinking
        };
        let head = at - vec2(0.0, 84.0 * size);
        let look = ((self.pointer - head) / 260.0).clamp(Vec2::splat(-1.0), Vec2::ONE);
        // He goes on looking at the clue when nobody points at anything.
        let look = if self.pointer == Vec2::ZERO {
            vec2(-0.7, 0.4)
        } else {
            vec2(look.x, -look.y)
        };
        robin::shadow(ink, at + vec2(4.0, 1.0), 46.0 * size);
        let pose = Pose {
            mood,
            look,
            time: self.world.time,
        };
        robin(ink, at - vec2(0.0, up), size, &pose);
    }

    fn map(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let colours = colours(world.number);
        self.telegram(ink, letters, props);

        // The country to look for.
        let room = if self.chart > 0 { 750.0 } else { 980.0 };
        let small = Style::new(17.0, RED).weight(0.2).spread(0.04).light();
        letters.write(ink, "FIND", vec2(MAP.x + 6.0, 78.0), &small);
        let style = Style::new(39.0, WORDS).weight(0.19).light();
        let name = facts::countries()[world.secret].name;
        let block = words::fit(letters, name, &style, vec2(room - 74.0, 44.0));
        block.write_middle(ink, letters, vec2(MAP.x + 72.0, 86.0));

        let lit = Lit {
            continent: world
                .seen()
                .contains(&Clue::Continent)
                .then_some(world.secret),
            neighbours: world
                .seen()
                .contains(&Clue::Neighbours)
                .then_some(world.secret),
        };
        let print = props.charts.get(self.chart, lit);
        let edge = book::grown(MAP, 5.0);
        ink.rect(edge.x + 5.0, edge.y + 6.0, edge.w, edge.h, fade(INK, 0.45));
        ink.rect(edge.x, edge.y, edge.w, edge.h, WHITE);
        // It unfolds from the part of the world that was pointed at.
        let start = if world.phase == Phase::Arriving {
            0.6
        } else {
            0.0
        };
        let clock = if start > 0.0 {
            world.phase_time - start
        } else {
            self.show.unfolded
        };
        let t = eased(clock, 0.3);
        if t < 1.0 {
            ink.rect(MAP.x, MAP.y, MAP.w, MAP.h, charts::SEA);
            let from = if self.chart > 0 {
                charts::frame(self.chart)
            } else {
                Rect::new(middle(MAP).x - 40.0, MAP.y, 80.0, MAP.h)
            };
            let mixed = |a: f32, b: f32| a + (b - a) * t;
            let (x, y) = (mixed(from.x, MAP.x), mixed(from.y, MAP.y));
            let size = vec2(mixed(from.w, MAP.w), mixed(from.h, MAP.h)) / vec2(MAP.w, MAP.h);
            ink.print_by(&print, |at| vec2(x, y) + at * size);
            return;
        }
        ink.print_at(&print, vec2(MAP.x, MAP.y), 1.0);

        let reading = world.phase == Phase::Reading;
        match self.spot {
            Spot::Pin(country) if reading => charts::glow(ink, self.chart, country, world.time),
            Spot::Chart(chart) if self.chart == 0 => {
                charts::frames(ink, letters, reading.then_some(chart), world.time);
            }
            _ if self.chart == 0 => charts::frames(ink, letters, None, world.time),
            _ => {}
        }
        for &country in &world.tried {
            charts::cross(ink, self.chart, country);
        }

        let mood = if self.show.wrong < SORRY {
            Mood::Shocked
        } else {
            Mood::Calm
        };
        let flight = &self.show.flight;
        ink.ellipse(
            flight.at + vec2(9.0, 26.0),
            vec2(24.0, 9.0),
            fade(INK, 0.28),
        );
        plane(ink, flight.at, 0.62, flight.heading, mood, world.time);

        // Where we are, on the paper under the map.
        let place = match self.spot {
            Spot::Chart(chart) if self.chart == 0 => map::charts()[chart].name,
            _ => map::charts()[self.chart].name,
        };
        let style = Style::new(17.0, mix(colours.mount, INK, 0.2))
            .weight(0.2)
            .spread(0.03)
            .lightest();
        let what = if self.chart == 0 {
            "CHOOSE A PART OF THE WORLD"
        } else {
            "CHOOSE THE COUNTRY"
        };
        words::write(ink, letters, place, vec2(MAP.x, 688.0), &style);
        words::write(ink, letters, what, vec2(MAP.right(), 688.0), &style.right());
        if self.chart > 0 {
            let chosen = self.spot == Spot::Out;
            button(ink, letters, OUT, ("THE WORLD", "B"), hex(0x1858a8), chosen);
        }
    }

    /// Beside the map: what the letter is worth, and the clues so far.
    fn telegram(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let (left, wide) = (28.0, 216.0);
        self.worth(ink, letters, vec2(74.0, 110.0), 44.0);
        let said = Style::new(17.0, WORDS).weight(0.19).lightest();
        let hint = match self.show.mistaken.filter(|_| self.show.wrong < 5.0) {
            Some(country) => format!(
                "No, that is {}.",
                facts::with_the(facts::countries()[country].name)
            ),
            None => "The rain washed the stamp off this one!".to_owned(),
        };
        let ink_colour = if hint.starts_with("No,") { RED } else { WORDS };
        words::fit(letters, &hint, &said, vec2(114.0, 92.0))
            .coloured(ink_colour)
            .write_middle(ink, letters, vec2(130.0, 110.0));

        let mut y = 172.0;
        for (k, &clue) in world.seen().iter().enumerate() {
            let tall = match clue {
                Clue::Continent => 76.0,
                Clue::Shape => 132.0,
                _ => 176.0,
            };
            let card = Rect::new(left - 4.0, y, wide + 8.0, tall - 8.0);
            let fresh = k + 1 == world.shown;
            ink.rect(card.x + 3.0, card.y + 4.0, card.w, card.h, fade(INK, 0.3));
            ink.rect(card.x, card.y, card.w, card.h, hex(0xfff8e8));
            let edge: Color = if fresh {
                RED
            } else {
                colours(world.number).light
            };
            ink.rect(card.x, card.y, 6.0, card.h, edge);
            let room = Rect::new(card.x + 16.0, card.y + 8.0, card.w - 26.0, card.h - 16.0);
            if clue == Clue::Shape {
                // The map stands for its own words, on a mount as white paper needs one.
                ink.rect(
                    card.x + 6.0,
                    card.y,
                    card.w - 6.0,
                    card.h,
                    colours(world.number).mount,
                );
                let face = Face::Clue(clue, world.secret);
                let scale = (card.h - 10.0) / STAMP.y;
                Shown::new(middle(card) + vec2(3.0, 0.0), scale).draw(
                    ink,
                    letters,
                    &props.prints,
                    face,
                );
                y += tall;
                continue;
            }
            let style = Style::new(21.0, WORDS).weight(0.18).lightest();
            let text = facts::text(clue, world.secret);
            let block = words::fit(letters, &text, &style, vec2(room.w, room.h));
            block.write_middle(ink, letters, vec2(room.x, middle(card).y));
            y += tall;
        }
        // The letter itself, while there is room for it.
        let left_over = MORE_BY_MAP.y - 16.0 - y;
        if left_over > 140.0 {
            let place = Rect::new(
                left + 8.0,
                y + (left_over - 140.0) / 2.0,
                wide - 16.0,
                140.0,
            );
            envelope(ink, letters, place, colours(world.number).light);
        }
        // The rule that parts the panel from the map.
        ink.rect(
            left - 4.0,
            162.0,
            wide + 8.0,
            2.0,
            mix(PAPER, colours(world.number).mount, 0.5),
        );
    }
}
