//! What they say. Nobody needs to read any of it to play.

use macroquad::math::{Vec2, vec2};

use super::palette::{SOOT, WHITE};
use super::tokens::plate;
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Artist,
    Critic,
    Ladybird,
    Lettuce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// The first picture of all.
    Opening,
    NewPicture,
    SetOff,
    Hurried,
    Strayed,
    WrongOrder,
    NotFinished,
    FewTries,
    LastTry,
    Right,
    Spent,
    LastLettuce,
    /// The programme cannot be read.
    Senseless,
    /// There is no programme.
    Blank,
    PadFull,
    No,
    Idle,
}

use Who::{Artist, Critic, Ladybird, Lettuce};

fn lines(cue: Cue) -> &'static [(Who, &'static str)] {
    match cue {
        Cue::Opening => &[(Artist, "SILENCE! I FEEL A MASTERPIECE COMING.")],
        Cue::NewPicture => &[
            (Ladybird, "THIS ONE NEXT, MAESTRO! SORRY. SORRY!"),
            (Artist, "AN EMPTY PATIO. IT TREMBLES BEFORE ME."),
            (Critic, "I HAVE SHARPENED MY PENCIL. IMPRESS ME."),
            (Artist, "TODAY, GENIUS. TOMORROW, LUNCH."),
            (Ladybird, "I HELD IT THE RIGHT WAY UP THIS TIME!"),
            (Artist, "I SHALL NEED QUIET, AND A SNACK."),
        ],
        Cue::SetOff => &[
            (Artist, "STAND BACK! I AM ABOUT TO OOZE."),
            (Artist, "WATCH CLOSELY. I DO THIS WITH MY FOOT."),
            (Critic, "HE IS OFF! SLOWLY."),
            (Artist, "ART IS COMING OUT OF ME!"),
            (Lettuce, "GO ON, GO ON, GO ON..."),
        ],
        Cue::Hurried => &[
            (Artist, "ONE DOES NOT RUSH A SNAIL!"),
            (Artist, "I AM A BLUR! I AM A BLUR!"),
            (Artist, "MY HAT! MIND MY HAT!"),
        ],
        Cue::Strayed => &[
            (Ladybird, "OH NO. OH NO, NO, NO."),
            (Critic, "BOLD. WRONG, BUT BOLD."),
            (Artist, "THE PATIO MOVED."),
            (Lettuce, "I CAN'T LOOK."),
        ],
        Cue::WrongOrder => &[
            (Ladybird, "IT WENT WRONG HERE. PLEASE DON'T SHOUT."),
            (Ladybird, "THIS ONE, MAESTRO. I ONLY HOLD THE PICTURES!"),
            (Artist, "I MEANT TO DO THAT. MEND IT AT ONCE."),
            (Critic, "MY MONOCLE! IT HAS LEFT ME."),
        ],
        Cue::NotFinished => &[
            (Ladybird, "LOVELY SO FAR! IS THERE ANY MORE?"),
            (Artist, "UNFINISHED, LIKE ALL GREAT WORKS."),
            (Critic, "I GIVE IT HALF A STAR, FOR HALF A PICTURE."),
        ],
        Cue::FewTries => &[
            (Lettuce, "TWO TRIES LEFT. I FEEL RATHER CRISP."),
            (Artist, "WHEN I AM SAD, I EAT SALAD."),
        ],
        Cue::LastTry => &[
            (Lettuce, "LAST TRY! TELL MY ROOTS I LOVE THEM."),
            (Lettuce, "HE'S LOOKING AT ME. WHY IS HE LOOKING AT ME?"),
        ],
        Cue::Right => &[
            (Critic, "FIVE STARS! SIX, IF I HAD SIX!"),
            (Critic, "I WEPT. MY MONOCLE IS FULL."),
            (Artist, "YES. I KNOW."),
            (Ladybird, "WE DID IT! I MEAN, YOU DID IT, MAESTRO!"),
            (Lettuce, "SAVED! LEAF FIVE, EVERYBODY!"),
            (Artist, "HANG IT WHERE THE SUN CAN ADMIRE IT."),
        ],
        Cue::Spent => &[
            (Artist, "MMF. CRUNCHY. I FEEL INSPIRED."),
            (Lettuce, "IT WAS A GOOD SALAD DAY."),
            (Lettuce, "QUICK! LOOK LIKE A CABBAGE."),
        ],
        Cue::LastLettuce => &[(Artist, "THAT WAS THE LAST ONE. I AM FINISHED.")],
        Cue::Senseless => &[
            (Ladybird, "NEARLY, MAESTRO! JUST THIS BIT."),
            (Artist, "IS IT POETRY? I DO NOT SLIDE TO POETRY."),
            (Critic, "I TURNED MY NOTEBOOK ROUND. STILL NO."),
        ],
        Cue::Blank => &[
            (Artist, "A BLANK PAGE. HOW MODERN. NOW WRITE ON IT."),
            (Ladybird, "HE NEEDS SOMETHING TO DO, PLEASE!"),
        ],
        Cue::PadFull => &[(Ladybird, "THERE'S NO ROOM LEFT ON THE PAD!")],
        Cue::No => &[
            (Artist, "NON."),
            (Artist, "NON, NON, NON."),
            (Artist, "I DO NOT DO THAT."),
        ],
        Cue::Idle => &[
            (Artist, "I AM THINKING. IT LOOKS LIKE SLEEP."),
            (Lettuce, "NO HURRY. REALLY. TAKE ALL YEAR."),
            (Critic, "THE SUSPENSE IS IN MY NOTEBOOK."),
        ],
    }
}

/// Somebody is saying something.
#[derive(Debug, Clone, Copy)]
pub struct Talk {
    pub who: Who,
    pub text: &'static str,
    pub age: f32,
}

/// Seconds that a line stays up.
const STAYS: f32 = 4.2;

#[derive(Default)]
pub struct Quips {
    pub talk: Option<Talk>,
    /// How often each kind has been heard, so that each line gets its turn.
    heard: Vec<(Cue, usize)>,
}

impl Quips {
    pub fn say(&mut self, cue: Cue) {
        let known = self.heard.iter().position(|&(other, _)| other == cue);
        let at = known.unwrap_or_else(|| {
            self.heard.push((cue, 0));
            self.heard.len() - 1
        });
        let all = lines(cue);
        let (who, text) = all[self.heard[at].1 % all.len()];
        self.heard[at].1 += 1;
        self.talk = Some(Talk {
            who,
            text,
            age: 0.0,
        });
    }

    pub fn step(&mut self, dt: f32) {
        if let Some(talk) = &mut self.talk {
            talk.age += dt;
        }
        self.talk = self.talk.filter(|talk| talk.age < STAYS);
    }

    pub fn speaks(&self, who: Who) -> bool {
        self.talk
            .is_some_and(|talk| talk.who == who && talk.age < 2.0)
    }
}

/// A bubble in the vegetable bed, between the critic and the ladybird. Its tail points at
/// whoever speaks.
pub fn bubble(ink: &mut Ink, letters: &Lettering, talk: &Talk, tails: impl Fn(Who) -> Vec2) {
    let grow = (talk.age / 0.12).min(1.0);
    let style = Style::new(13.5, SOOT).weight(0.19).centred().light();
    let lines = letters.lines(talk.text, &style, 222.0);
    let wide = lines
        .iter()
        .map(|line| letters.width(line, &style))
        .fold(0.0, f32::max)
        + 30.0;
    let high = 20.0 * lines.len() as f32 + 17.0;
    let middle = vec2(468.0, 666.0);
    let size = vec2(wide, high) * (0.7 + 0.3 * grow);
    let tip = tails(talk.who);
    // From the nearest part of the bubble, so that the tail is short.
    let room = size / 2.0 - vec2(20.0, 12.0);
    let edge = tip.clamp(middle - room, middle + room);
    let tip = edge + (tip - edge).clamp_length_max(44.0);
    let side = (tip - edge).normalize_or_zero().perp() * 10.0;
    let corner = middle - size / 2.0;
    ink.convex(&plate(corner + vec2(4.0, 5.0), size, 9.0), fade(SOOT, 0.45));
    ink.convex(&[edge + side, tip, edge - side], WHITE);
    ink.convex(&plate(corner, size, 9.0), WHITE);
    if grow < 1.0 {
        return;
    }
    for (k, line) in lines.iter().enumerate() {
        let y = corner.y + 12.0 + 20.0 * k as f32;
        letters.write(ink, line, vec2(middle.x, y), &style);
    }
}
