//! A country's own page: its stamp, its name, its flag, where it is and something to know.

use macroquad::math::{Rect, vec2};

use super::book::{
    self, Colours, GOLD, LEFT, PAPER, RED, RIGHT, WORDS, button, mount, photo_corners, postmark,
};
use super::kit::INK;
use super::props::Props;
use super::robin::{self, Mood, Pose, robin, stamper};
use super::stamps::{Face, STAMP, Shown, little_world};
use super::{flag, words};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::stamp_mystery::facts;
use crate::stamp_mystery::flags;

/// The button that goes on.
pub const NEXT: Rect = Rect::new(840.0, 628.0, 392.0, 62.0);

/// When the page lies flat, when the stamp is on it, and when the rubber stamp comes down.
const FLAT: f32 = 0.42;
const DROPPED: f32 = 0.72;
pub const THUMP: f32 = 1.12;

/// What the page is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Solved {
        points: u32,
        new: bool,
    },
    /// The last ink pad is gone.
    Missed,
    /// Opened in the album.
    Kept,
}

pub struct Page<'a> {
    pub country: usize,
    pub why: Why,
    pub colours: Colours,
    /// Seconds since it was opened.
    pub age: f32,
    pub time: f32,
    pub props: &'a Props,
    /// How many stamps are in the album.
    pub count: usize,
    pub pointed: bool,
}

impl<'a> Page<'a> {
    /// The page once everything on it has come to rest, for tests.
    pub fn for_test(country: usize, why: Why, props: &'a Props) -> Self {
        Self {
            country,
            why,
            colours: book::colours(1),
            age: 9.0,
            time: 1.0,
            props,
            count: 1,
            pointed: true,
        }
    }
}

impl Page<'_> {
    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        self.stamp(ink, letters);
        self.words(ink, letters);
        self.postmaster(ink, letters);
        if self.why != Why::Kept {
            book::turning(ink, self.age / FLAT);
        }
    }

    fn stamp(&self, ink: &mut Ink, letters: &Lettering) {
        let place = Rect::new(LEFT.x + 126.0, LEFT.y + 62.0, 362.0, 386.0);
        let title = match self.why {
            Why::Solved { new: true, .. } => "A NEW STAMP FOR THE ALBUM!",
            Why::Solved { .. } => "ONE MORE FOR THE ALBUM",
            Why::Missed => "THE INK IS ALL GONE",
            Why::Kept => "FROM THE ALBUM",
        };
        let middle = book::middle(place);
        let style = Style::new(24.0, mix(self.colours.mount, INK, 0.2))
            .weight(0.2)
            .spread(0.05)
            .centred();
        words::fit(letters, title, &style, vec2(540.0, 30.0)).write(
            ink,
            letters,
            vec2(middle.x, LEFT.y + 24.0),
        );
        mount(ink, place, self.colours.mount, false);
        let t = match self.why {
            Why::Kept => 1.0,
            _ => ((self.age - FLAT) / (DROPPED - FLAT)).clamp(0.0, 1.0),
        };
        if t > 0.0 {
            let far = (1.0 - t) * (1.0 - t);
            let lean = if self.why == Why::Missed { -0.05 } else { 0.02 };
            Shown::new(middle, 1.62 + 0.7 * far)
                .turned(lean + far * 0.5)
                .lifted(60.0 * far)
                .draw(
                    ink,
                    letters,
                    &self.props.prints,
                    Face::Country(self.country),
                );
        }
        photo_corners(ink, place, 26.0, hex(0x140c24));
        let marked = match self.why {
            Why::Solved { .. } => self.age > THUMP,
            Why::Kept => true,
            Why::Missed => false,
        };
        if marked {
            let at = middle + STAMP * vec2(0.5, 0.5) * 1.62 - vec2(96.0, 34.0);
            postmark(ink, letters, at, 58.0, "ROBIN POST", hex(0x24186c));
        }
    }

    fn words(&self, ink: &mut Ink, letters: &Lettering) {
        let known = &facts::countries()[self.country];
        let (left, wide) = (RIGHT.x + 28.0, RIGHT.w - 56.0);
        let head = match self.why {
            Why::Solved { .. } => "YES! IT IS",
            Why::Missed => "THE LETTER WAS FOR",
            Why::Kept => "THIS IS",
        };
        let small = Style::new(19.0, RED).weight(0.2).spread(0.05);
        letters.write(ink, head, vec2(left, RIGHT.y + 26.0), &small);
        let style = Style::new(54.0, WORDS).weight(0.19);
        let name = words::fit(letters, known.name, &style, vec2(wide, 108.0));
        name.write_middle(ink, letters, vec2(left, RIGHT.y + 114.0));

        // The flag is shown as it is, with nothing on it.
        let room = vec2(248.0, 164.0);
        let flag = flags::large(self.country);
        let shown = flag.size * (room / flag.size).min_element();
        let middle = vec2(left + 132.0, RIGHT.y + 272.0);
        let frame = book::grown(
            Rect::new(
                middle.x - shown.x / 2.0,
                middle.y - shown.y / 2.0,
                shown.x,
                shown.y,
            ),
            6.0,
        );
        ink.rect(
            frame.x + 5.0,
            frame.y + 7.0,
            frame.w,
            frame.h,
            fade(INK, 0.4),
        );
        ink.rect(frame.x, frame.y, frame.w, frame.h, hex(0x24205c));
        let made = self
            .props
            .flag(self.country, || flag::print(flag, room, 1.5));
        ink.print_at(&made, middle, 1.0);

        let map = Rect::new(left + 284.0, RIGHT.y + 190.0, wide - 284.0, 152.0);
        ink.rect(map.x + 5.0, map.y + 7.0, map.w, map.h, fade(INK, 0.4));
        ink.rect(map.x, map.y, map.w, map.h, hex(0x14286c));
        little_world(ink, vec2(map.x, map.y + 2.0), map.w, self.country);

        let label = Style::new(17.0, mix(self.colours.mount, INK, 0.2)).weight(0.19);
        let capital = facts::text(facts::Clue::Capital, self.country);
        words::fit(letters, &capital, &label, vec2(wide, 48.0)).write(
            ink,
            letters,
            vec2(left, RIGHT.y + 372.0),
        );
        ink.rect(
            left,
            RIGHT.y + 424.0,
            wide,
            2.0,
            mix(PAPER, self.colours.mount, 0.5),
        );
        let style = Style::new(32.0, WORDS).weight(0.175).light();
        words::fit(letters, known.fact, &style, vec2(wide, 118.0)).write(
            ink,
            letters,
            vec2(left, RIGHT.y + 438.0),
        );

        let text = if self.why == Why::Kept {
            "BACK TO THE ALBUM"
        } else {
            "GO ON"
        };
        let ready = self.why == Why::Kept || self.age > THUMP;
        if ready {
            button(
                ink,
                letters,
                NEXT,
                (text, "ENTER"),
                self.colours.light,
                self.pointed,
            );
        }
    }

    fn postmaster(&self, ink: &mut Ink, letters: &Lettering) {
        let ground = LEFT.bottom() - 16.0;
        match self.why {
            Why::Kept => {
                let pose = Pose {
                    mood: Mood::Calm,
                    look: vec2(-0.2, 0.6),
                    time: self.time,
                };
                robin::shadow(ink, vec2(140.0, ground), 44.0);
                robin(ink, vec2(140.0, ground), 0.86, &pose);
            }
            Why::Missed => {
                let at = vec2(150.0, ground);
                ink.ellipse(at + vec2(10.0, 2.0), vec2(110.0, 17.0), hex(0x3048b8));
                ink.ellipse(at + vec2(-14.0, -1.0), vec2(74.0, 9.0), hex(0x5c78e0));
                let pose = Pose {
                    mood: Mood::Sad,
                    look: vec2(0.3, -0.5),
                    time: self.time,
                };
                robin(ink, at, 1.12, &pose);
                let style = Style::new(23.0, WORDS).weight(0.18).light();
                let kind = "NEVER MIND! NOW WE KNOW, AND THERE IS ALWAYS MORE POST.";
                words::fit(letters, kind, &style, vec2(300.0, 110.0)).write(
                    ink,
                    letters,
                    vec2(296.0, ground - 116.0),
                );
            }
            Why::Solved { points, .. } => {
                let place = Rect::new(LEFT.x + 126.0, LEFT.y + 62.0, 362.0, 386.0);
                let mark = vec2(place.right() - 78.0, place.bottom() - 34.0);
                let home = vec2(496.0, ground - 8.0);
                // Down it comes, stays a moment, and is put away.
                let (at, squash) = match self.age {
                    age if age < DROPPED => (vec2(mark.x, -160.0), 1.0),
                    age if age < THUMP => {
                        let t = (age - DROPPED) / (THUMP - DROPPED);
                        (vec2(mark.x, -160.0 + (mark.y + 160.0) * t * t), 1.06)
                    }
                    age if age < THUMP + 0.3 => {
                        let t = (age - THUMP) / 0.3;
                        (mark, 1.0 - 0.16 * (1.0 - t) * (1.0 - t))
                    }
                    age => {
                        let t = ((age - THUMP - 0.3) / 0.45).clamp(0.0, 1.0);
                        let up = 90.0 * 4.0 * t * (1.0 - t);
                        (mark.lerp(home, t) - vec2(0.0, up), 1.0)
                    }
                };
                let done = self.age > THUMP + 0.75;
                if done {
                    robin::shadow(ink, home + vec2(8.0, 6.0), 78.0);
                }
                stamper(ink, at, 1.0 * squash, hex(0x24186c));
                let pose = Pose {
                    mood: if done { Mood::Glad } else { Mood::Riding },
                    look: vec2(0.0, -0.4),
                    time: self.time,
                };
                robin(ink, at - vec2(0.0, 99.0 * squash), 0.74, &pose);

                let left = LEFT.x + 26.0;
                if self.age > THUMP {
                    let style = Style::new(52.0, RED).weight(0.21);
                    letters.write(
                        ink,
                        &format!("+{points}"),
                        vec2(left, ground - 116.0),
                        &style,
                    );
                    let style = Style::new(18.0, WORDS).weight(0.19).spread(0.02);
                    let all = facts::countries().len();
                    let text = format!("{} OF {all} STAMPS ARE IN THE ALBUM", self.count);
                    words::fit(letters, &text, &style, vec2(300.0, 60.0)).write(
                        ink,
                        letters,
                        vec2(left, ground - 46.0),
                    );
                    ink.rect(left, ground - 54.0, 300.0, 3.0, GOLD);
                }
            }
        }
    }
}
