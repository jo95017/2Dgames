//! The album itself: a place for the stamp of every country in the world.

use std::sync::LazyLock;

use macroquad::math::{Rect, Vec2, vec2};

use super::book::{
    self, GOLD, LEFT, PAPER, RED, RIGHT, SHADE, WORDS, button, middle, photo_corners,
};
use super::country::{NEXT, Page, Why};
use super::kit::{INK, WHITE};
use super::props::Props;
use super::robin::{self, Mood, Pose, robin};
use super::screens::confetti;
use super::sound::{Cue, cue};
use super::stamps::{Face, STAMP, Shown};
use super::words;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::keys::{Keys, Way};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::stamp_mystery::{Album, facts};

const CONTINENTS: [&str; 6] = [
    "Europe",
    "Africa",
    "Asia",
    "North America",
    "South America",
    "Oceania",
];
/// Places on a page, and on the two that lie open.
const PAGE: usize = 9;
const OPEN: usize = PAGE * 2;

/// A stamp in the album is this times its own size.
const SCALE: f32 = 0.62;

const TABS: Rect = Rect::new(22.0, 8.0, 1_052.0, 46.0);
const LEAVE: Rect = Rect::new(1_092.0, 6.0, 168.0, 42.0);
const BEFORE: Rect = Rect::new(38.0, 652.0, 190.0, 42.0);
const AFTER: Rect = Rect::new(1_052.0, 652.0, 190.0, 42.0);

/// Two pages of one continent. The last two are for the stamp that comes after all others.
struct Leaf {
    /// A place in [`CONTINENTS`], or one beyond.
    part: usize,
    countries: Vec<usize>,
}

static LEAVES: LazyLock<Vec<Leaf>> = LazyLock::new(|| {
    let all = facts::countries();
    let mut leaves = Vec::new();
    for (part, name) in CONTINENTS.into_iter().enumerate() {
        // One that lies in two is put with the first.
        let mut here: Vec<usize> = (0..all.len())
            .filter(|&i| all[i].continents[0] == name)
            .collect();
        here.sort_by_key(|&i| all[i].name.trim_start_matches("The "));
        leaves.extend(here.chunks(OPEN).map(|some| Leaf {
            part,
            countries: some.to_vec(),
        }));
    }
    leaves.push(Leaf {
        part: CONTINENTS.len(),
        countries: Vec::new(),
    });
    leaves
});

/// How many times the album can be opened at another place.
pub fn leaves() -> usize {
    LEAVES.len()
}

/// The countries with a place on these two pages.
pub fn on_leaf(leaf: usize) -> &'static [usize] {
    &LEAVES[leaf].countries
}

/// Where the player is in the album.
#[derive(Debug, Clone, Default)]
pub struct Browse {
    leaf: usize,
    /// The place that is chosen, or pointed at.
    spot: Option<usize>,
    /// A stamp taken out, to read about its country, and since when.
    out: Option<(usize, f32)>,
    pointer: Vec2,
    /// Whether the player has been shown the last page since the album was full.
    praised: bool,
}

/// The middle of a place's stamp.
pub fn place(k: usize) -> Vec2 {
    let page = if k < PAGE { LEFT } else { RIGHT };
    let (column, row) = ((k % 3) as f32, (k % PAGE / 3) as f32);
    vec2(
        page.x + 112.0 + 194.0 * column,
        page.y + 116.0 + 181.0 * row,
    )
}

fn cell(k: usize) -> Rect {
    let at = place(k);
    Rect::new(at.x - 90.0, at.y - 72.0, 180.0, 176.0)
}

fn tab(part: usize) -> Rect {
    let wide = TABS.w / (CONTINENTS.len() + 1) as f32;
    Rect::new(TABS.x + wide * part as f32, TABS.y, wide - 6.0, TABS.h)
}

impl Browse {
    pub fn leaf(&self) -> usize {
        self.leaf
    }

    pub fn spot(&self) -> Option<usize> {
        self.spot
    }

    /// The country that is being read about.
    pub fn reading(&self) -> Option<usize> {
        self.out.map(|(country, _)| country)
    }

    /// For tests and pictures.
    pub fn turn_to(&mut self, leaf: usize) {
        self.leaf = leaf.min(LEAVES.len() - 1);
        self.spot = None;
        self.praised = true;
    }

    fn turn(&mut self, leaf: usize, audio: &mut Audio) {
        if leaf != self.leaf && leaf < LEAVES.len() {
            self.leaf = leaf;
            self.spot = None;
            cue(audio, Cue::Page);
        }
    }

    fn choose(&mut self, spot: Option<usize>, audio: &mut Audio) {
        if spot != self.spot {
            self.spot = spot;
            if spot.is_some() {
                cue(audio, Cue::Point);
            }
        }
    }

    /// Answers the player. Returns false to leave the album.
    pub fn update(&mut self, album: &Album, keys: &Keys, audio: &mut Audio) -> bool {
        if album.is_full() && !self.praised {
            self.turn_to(LEAVES.len() - 1);
        }
        let pointed = keys.pointer != self.pointer || keys.click;
        self.pointer = keys.pointer;
        if self.out.is_some() {
            if keys.confirm || keys.back || keys.click {
                self.out = None;
                cue(audio, Cue::Fold);
            }
            return true;
        }
        if keys.back || (keys.click && LEAVE.contains(keys.pointer)) {
            cue(audio, Cue::Fold);
            return false;
        }

        let here = &LEAVES[self.leaf].countries;
        if pointed {
            let under = (0..here.len()).find(|&k| cell(k).contains(keys.pointer));
            self.choose(under, audio);
        }
        if keys.click {
            let parts = 0..=CONTINENTS.len();
            if let Some(part) = parts.into_iter().find(|&k| tab(k).contains(keys.pointer)) {
                let first = LEAVES.iter().position(|leaf| leaf.part == part);
                self.turn(first.unwrap_or(0), audio);
                return true;
            }
            if BEFORE.contains(keys.pointer) {
                self.turn(self.leaf.saturating_sub(1), audio);
                return true;
            }
            if AFTER.contains(keys.pointer) {
                self.turn(self.leaf + 1, audio);
                return true;
            }
        }
        if let Some(way) = keys.way {
            self.go(way, audio);
        }
        if (keys.confirm || keys.click)
            && let Some(&country) = self.spot.and_then(|k| here.get(k))
        {
            if album.has(country) {
                self.out = Some((country, 0.0));
                cue(audio, Cue::Unfold);
            } else {
                cue(audio, Cue::Refused);
            }
        }
        true
    }

    /// From place to place, and over the edge to other pages.
    fn go(&mut self, way: Way, audio: &mut Audio) {
        let count = LEAVES[self.leaf].countries.len();
        let Some(spot) = self.spot else {
            match way {
                Way::Right if count == 0 => self.turn(self.leaf + 1, audio),
                Way::Left if count == 0 => self.turn(self.leaf.saturating_sub(1), audio),
                _ if count > 0 => self.choose(Some(0), audio),
                _ => {}
            }
            return;
        };
        let (mut column, mut row) = (
            (spot % 3 + 3 * (spot / PAGE)) as i32,
            (spot % PAGE / 3) as i32,
        );
        match way {
            Way::Left => column -= 1,
            Way::Right => column += 1,
            Way::Up => row -= 1,
            Way::Down => row += 1,
        }
        let next = (row * 3 + column % 3 + column / 3 * PAGE as i32) as usize;
        if (0..3).contains(&row) && (0..6).contains(&column) && next < count {
            self.choose(Some(next), audio);
        } else if way == Way::Right {
            self.turn(self.leaf + 1, audio);
            self.start(false);
        } else if way == Way::Left && self.leaf > 0 {
            self.turn(self.leaf - 1, audio);
            self.start(true);
        }
    }

    /// Chooses the first place, or the last, so that the arrows can go on.
    fn start(&mut self, last: bool) {
        let count = LEAVES[self.leaf].countries.len();
        self.spot = (count > 0).then_some(if last { count - 1 } else { 0 });
    }
}

pub fn draw(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    opened(
        ink,
        letters,
        props,
        (&props.browse, &props.kept.album()),
        time,
    );
}

/// Any album, opened anywhere.
pub fn opened(
    ink: &mut Ink,
    letters: &Lettering,
    props: &Props,
    (browse, album): (&Browse, &Album),
    time: f32,
) {
    let leaf = &LEAVES[browse.leaf];
    ink.print(&props.spread(leaf.part + 1, true));

    if let Some((country, _)) = browse.out {
        let page = Page {
            country,
            why: Why::Kept,
            colours: book::colours(leaf.part + 1),
            age: 9.0,
            time,
            props,
            count: album.count(),
            pointed: NEXT.contains(browse.pointer),
        };
        page.draw(ink, letters);
        return;
    }

    tabs(ink, letters, leaf.part);
    let over = LEAVE.contains(browse.pointer);
    button(ink, letters, LEAVE, ("CLOSE", "ESC"), RED, over);
    if leaf.countries.is_empty() {
        last_page(ink, letters, props, album, time);
    } else {
        places(ink, letters, props, (browse, album), leaf);
    }
    let blue = book::colours(leaf.part + 1).light;
    if browse.leaf > 0 {
        let over = BEFORE.contains(browse.pointer);
        button(ink, letters, BEFORE, ("BEFORE", "<"), blue, over);
        arrow(ink, BEFORE, -1.0);
    }
    if browse.leaf + 1 < LEAVES.len() {
        let over = AFTER.contains(browse.pointer);
        button(ink, letters, AFTER, ("TURN", ">"), blue, over);
        arrow(ink, AFTER, 1.0);
    }
}

/// On the key of a button, which is empty because no letter looks like it.
fn arrow(ink: &mut Ink, place: Rect, way: f32) {
    let at = vec2(place.right() - 23.5, place.y + place.h / 2.0 - 2.5);
    ink.convex(
        &[
            at + vec2(6.0 * way, 0.0),
            at + vec2(-5.0 * way, -7.0),
            at + vec2(-5.0 * way, 7.0),
        ],
        WORDS,
    );
}

fn tabs(ink: &mut Ink, letters: &Lettering, open: usize) {
    for part in 0..=CONTINENTS.len() {
        let place = tab(part);
        let colours = book::colours(part + 1);
        let here = part == open;
        let up = if here { 0.0 } else { 7.0 };
        let (left, right, top) = (place.x, place.right(), place.y + up);
        let paper = if here { PAPER } else { colours.mount };
        ink.convex(
            &[
                vec2(left + 7.0, top),
                vec2(right - 7.0, top),
                vec2(right, top + 9.0),
                vec2(right, place.bottom() + 4.0),
                vec2(left, place.bottom() + 4.0),
                vec2(left, top + 9.0),
            ],
            paper,
        );
        let paint = if here { WORDS } else { WHITE };
        let style = Style::new(16.0, paint).weight(0.2).centred().light();
        let name = CONTINENTS.get(part).copied().unwrap_or("The last page");
        words::fit(letters, name, &style, vec2(place.w - 14.0, 18.0)).write_middle(
            ink,
            letters,
            vec2(left + place.w / 2.0, top + 22.0),
        );
    }
}

fn places(
    ink: &mut Ink,
    letters: &Lettering,
    props: &Props,
    (browse, album): (&Browse, &Album),
    leaf: &Leaf,
) {
    let mount = book::colours(leaf.part + 1).mount;
    let head = Style::new(18.0, mix(mount, INK, 0.2))
        .weight(0.2)
        .spread(0.05)
        .light();
    let title = CONTINENTS[leaf.part];
    letters.write(ink, title, vec2(LEFT.x + 24.0, LEFT.y + 18.0), &head);
    let text = format!("{} OF {} STAMPS", album.count(), facts::countries().len());
    let right = vec2(RIGHT.right() - 24.0, RIGHT.y + 18.0);
    letters.write(ink, &text, right, &head.right());

    for (k, &country) in leaf.countries.iter().enumerate() {
        let at = place(k);
        let chosen = browse.spot == Some(k);
        let half = STAMP * SCALE / 2.0;
        let edge = Rect::new(at.x - half.x, at.y - half.y, half.x * 2.0, half.y * 2.0);
        if chosen {
            let gold = book::grown(edge, 7.0);
            ink.rect(gold.x + 4.0, gold.y + 6.0, gold.w, gold.h, fade(INK, 0.4));
            ink.rect(gold.x, gold.y, gold.w, gold.h, GOLD);
        }
        if album.has(country) {
            let tilt = (hash(3, country as i64) - 0.5) * 0.05;
            Shown::new(at, SCALE).turned(tilt).draw(
                ink,
                letters,
                &props.prints,
                Face::Country(country),
            );
        } else {
            empty(ink, letters, edge);
        }
        let name = facts::countries()[country].name;
        let style = Style::new(15.0, WORDS).weight(0.185).centred().lightest();
        words::fit(letters, name, &style, vec2(184.0, 34.0)).write(
            ink,
            letters,
            vec2(at.x, edge.bottom() + 9.0),
        );
    }
}

/// A place that waits for its stamp.
fn empty(ink: &mut Ink, letters: &Lettering, place: Rect) {
    ink.rect(place.x, place.y, place.w, place.h, mix(PAPER, SHADE, 0.6));
    let inner = book::grown(place, -6.0);
    ink.rect(inner.x, inner.y, inner.w, inner.h, mix(PAPER, SHADE, 0.3));
    photo_corners(ink, place, 14.0, mix(SHADE, INK, 0.45));
    let style = Style::new(44.0, mix(PAPER, SHADE, 0.85))
        .weight(0.2)
        .centred()
        .light();
    letters.write(ink, "?", middle(place) - vec2(0.0, 22.0), &style);
}

/// The place for the stamp that comes when all the others are there.
fn last_page(ink: &mut Ink, letters: &Lettering, props: &Props, album: &Album, time: f32) {
    let all = facts::countries().len();
    let full = album.is_full();
    let left = LEFT.x + 40.0;
    let (title, text) = if full {
        (
            "The whole world is here!",
            format!(
                "You have every one of the {all} stamps. So the postmaster has had this one printed, and there is only one of it."
            ),
        )
    } else {
        (
            "The last place",
            format!(
                "One stamp is still missing after all the others. It comes when all {all} countries are in the album."
            ),
        )
    };
    let style = Style::new(52.0, RED).weight(0.21).light();
    let head = words::fit(letters, title, &style, vec2(530.0, 170.0));
    head.write(ink, letters, vec2(left, LEFT.y + 52.0));
    let style = Style::new(28.0, WORDS).weight(0.18).light();
    let y = LEFT.y + 52.0 + head.tall + 36.0;
    words::fit(letters, &text, &style, vec2(530.0, 200.0)).write(ink, letters, vec2(left, y));
    let count = format!("{} OF {all}", album.count());
    let style = Style::new(44.0, book::colours(7).mount).weight(0.2);
    letters.write(
        ink,
        &count,
        vec2(left + 160.0, LEFT.bottom() - 146.0),
        &style,
    );
    let ground = vec2(left + 60.0, LEFT.bottom() - 72.0);
    robin::shadow(ink, ground, 50.0);
    let pose = Pose {
        mood: if full { Mood::Glad } else { Mood::Calm },
        look: vec2(0.9, 0.3),
        time,
    };
    robin(ink, ground, 0.9, &pose);

    let at = middle(RIGHT) - vec2(0.0, 12.0);
    let half = STAMP * 1.9 / 2.0;
    let place = Rect::new(at.x - half.x, at.y - half.y, half.x * 2.0, half.y * 2.0);
    if full {
        for k in 0..24 {
            let way = Vec2::from_angle(k as f32 / 24.0 * std::f32::consts::TAU + time * 0.08);
            let side = way.perp() * 20.0;
            let far = if k % 2 == 0 { 300.0 } else { 270.0 };
            ink.convex(&[at + side, at + way * far, at - side], GOLD);
        }
        Shown::new(at, 1.9).turned(0.03 * (time * 1.3).sin()).draw(
            ink,
            letters,
            &props.prints,
            Face::Robin,
        );
        confetti(ink, time, 34);
    } else {
        book::mount(ink, place, book::colours(7).mount, false);
        photo_corners(ink, place, 30.0, hex(0x140c24));
        let style = Style::new(150.0, book::colours(7).light)
            .weight(0.2)
            .centred();
        letters.write(ink, "?", at - vec2(0.0, 75.0), &style);
    }
}
