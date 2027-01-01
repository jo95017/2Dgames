//! Words and gauges: the place, the score, the way down, the goose's remarks, the countdown
//! and the board of results. None of them covers the way ahead.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::captions::{Captions, SHOWN};
use super::goose::commentator;
use super::kitten::{self, CATS, Mood, Pose, RIM, YOU, token};
use super::palette::{
    CORAL, EMPTY, GOLD, MINT, NIGHT, PAPER, RUBY, SKY, SOOT, WHITE, mountain, pen,
};
use super::riders::{order, sled};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{button, panel, pressed, raised};
use crate::shared::stage::WIDTH;
use crate::tea_tray_derby::{Phase, READY, RIVALS, RUNS, SHOWN as RESULTS, World};

const PLACES: [&str; 5] = ["1ST", "2ND", "3RD", "4TH", "5TH"];
pub const TRAYS: u32 = 3;

fn style(size: f32, colour: Color) -> Style {
    let style = Style::new(size, colour).weight(0.2).spread(0.04);
    // Small words do not need smooth curves.
    if size < 25.0 { style.light() } else { style }
}

/// The two corners at the top, and the way down at the left.
pub fn gauges(ink: &mut Ink, letters: &Lettering, world: &World) {
    let place = world.place.unwrap_or_else(|| world.standing());
    panel(ink, vec2(14.0, 10.0), vec2(262.0, 92.0), NIGHT);
    // Nobody is ahead of anybody on the starting line.
    let waiting = world.phase == Phase::Ready;
    let beaten = if waiting { 0 } else { RIVALS + 1 - place };
    let (words, size, colour) = match beaten >= world.skill.to_beat {
        _ if waiting => ("READY", 27.0, GOLD),
        true => (PLACES[place - 1], 46.0, MINT),
        false => (PLACES[place - 1], 46.0, CORAL),
    };
    let top = vec2(32.0, 55.0 - size / 2.0);
    raised(ink, letters, words, top, &style(size, colour), pressed());
    if world.skill.to_beat > 0 {
        letters.write(ink, "BEAT", vec2(162.0, 30.0), &style(13.0, SKY));
        for k in 0..world.skill.to_beat {
            let at = vec2(174.0 + 31.0 * k as f32, 68.0);
            ink.circle(at, 13.5, if k < beaten { MINT } else { EMPTY });
            if k < beaten {
                ink.stroke(
                    &[
                        at + vec2(-6.0, 0.0),
                        at + vec2(-1.5, 5.0),
                        at + vec2(6.5, -5.5),
                    ],
                    4.4,
                    SOOT,
                    false,
                );
            } else {
                paw(ink, at, mix(NIGHT, SKY, 0.5));
            }
        }
    } else {
        // Anything will do, so there is only a flag to get to.
        flag(ink, vec2(190.0, 34.0), 1.35);
    }

    let corner = vec2(WIDTH - 276.0, 10.0);
    panel(ink, corner, vec2(262.0, 92.0), NIGHT);
    let score = world.score.to_string();
    letters.write(
        ink,
        &score,
        vec2(WIDTH - 32.0, 30.0),
        &style(28.0, PAPER).right(),
    );
    let run = format!("RUN {} OF {RUNS}", world.number);
    letters.write(ink, &run, corner + vec2(18.0, 58.0), &style(13.0, SKY));
    for k in 0..TRAYS {
        tray(
            ink,
            vec2(WIDTH - 110.0 + 33.0 * k as f32, 76.0),
            k < world.trays,
        );
    }
    course(ink, world);
}

fn paw(ink: &mut Ink, at: Vec2, colour: Color) {
    ink.ellipse(at + vec2(0.0, 3.4), vec2(5.4, 4.2), colour);
    for x in [-5.4, 0.0, 5.4] {
        ink.circle(at + vec2(x, -4.0 + 0.2 * x.abs()), 2.1, colour);
    }
}

/// A spare tea tray, or the place of one that is spent.
fn tray(ink: &mut Ink, at: Vec2, here: bool) {
    let (edge, face) = if here {
        (GOLD, RUBY)
    } else {
        (EMPTY, mix(NIGHT, SOOT, 0.5))
    };
    ink.ellipse(at, vec2(15.0, 9.6), edge);
    ink.ellipse(at, vec2(11.4, 6.6), face);
}

/// A chequered flag.
fn flag(ink: &mut Ink, at: Vec2, size: f32) {
    let point = |x: f32, y: f32| at + vec2(x, y) * size;
    ink.line(point(0.0, -2.0), point(0.0, 34.0), 3.0 * size, GOLD);
    for row in 0..3 {
        for k in 0..4 {
            let (x, y) = (
                2.0 + 8.0 * k as f32,
                7.0 * row as f32 + 1.5 * (k as f32 * 1.4).sin(),
            );
            let colour = if (row + k) % 2 == 0 { SOOT } else { WHITE };
            ink.convex(
                &[
                    point(x, y),
                    point(x + 8.2, y),
                    point(x + 8.2, y + 7.2),
                    point(x, y + 7.2),
                ],
                colour,
            );
        }
    }
}

/// The whole course down the left side, with everyone on it.
fn course(ink: &mut Ink, world: &World) {
    const TOP: f32 = 138.0;
    const LONG: f32 = 520.0;
    let length = world.course.length;
    let at = |along: f32| {
        let along = along.clamp(0.0, length);
        vec2(
            36.0 + (world.course.middle(along) - 640.0) * 0.045,
            TOP + LONG * along / length,
        )
    };
    let path: Vec<Vec2> = (0..=22).map(|k| at(length * k as f32 / 22.0)).collect();
    ink.stroke(&path, 15.0, SOOT, false);
    ink.stroke(&path, 10.0, WHITE, false);
    let gone = (world.player.along / length).clamp(0.0, 1.0);
    let mut done: Vec<Vec2> = (0..=(gone * 22.0) as usize).map(|k| path[k]).collect();
    done.push(at(world.player.along));
    if done.len() > 1 {
        ink.stroke(&done, 10.0, GOLD, false);
    }
    flag(ink, path[22] + vec2(-3.0, -2.0), 1.05);
    for who in order(world).into_iter().rev().filter(|&who| who != YOU) {
        token(ink, at(sled(world, who).along), who, 9.0);
    }
    token(ink, at(world.player.along), YOU, 13.0);
}

/// The goose, leaning in at the top, and what it has to say.
pub fn remark(ink: &mut Ink, letters: &Lettering, captions: &Captions, run: usize, time: f32) {
    let Some(now) = &captions.now else { return };
    let inward = (now.age / 0.18).min(1.0);
    let outward = ((SHOWN - now.age) / 0.18).clamp(0.0, 1.0);
    let shown = inward.min(outward);
    let words = style(17.0, SOOT).spread(0.02);
    let lines = letters.lines(&now.text, &words, 268.0);
    let wide = lines
        .iter()
        .map(|line| letters.width(line, &words))
        .fold(0.0, f32::max);
    let tall = 24.0 + 25.0 * lines.len() as f32;
    // Between the two corners, on the side where the player is not.
    let left = if now.side < 0.0 {
        378.0
    } else {
        966.0 - wide - 36.0
    };
    let lift = -140.0 * (1.0 - shown);
    let corner = vec2(left, 12.0 + lift);
    let size = vec2(wide + 36.0, tall);
    bubble(ink, corner, size);
    for (k, line) in lines.iter().enumerate() {
        letters.write(
            ink,
            line,
            corner + vec2(18.0, 16.0 + 25.0 * k as f32),
            &words,
        );
    }
    let talk = if now.age < 1.5 {
        (time * 17.0).sin().abs()
    } else {
        0.0
    };
    let foot = vec2(left - 52.0, 98.0 + lift);
    commentator(
        &mut pen(ink, mountain(run).light, foot, 1.12),
        now.spirits,
        talk,
        time,
    );
}

fn bubble(ink: &mut Ink, corner: Vec2, size: Vec2) {
    let cut = |grow: f32| {
        let (a, b, c) = (corner - grow, corner + size + grow, 11.0);
        [
            vec2(a.x + c, a.y),
            vec2(b.x - c, a.y),
            vec2(b.x, a.y + c),
            vec2(b.x, b.y - c),
            vec2(b.x - c, b.y),
            vec2(a.x + c, b.y),
            vec2(a.x, b.y - c),
            vec2(a.x, a.y + c),
        ]
    };
    let y = corner.y + 24.0;
    ink.convex(
        &[
            vec2(corner.x - 19.0, y + 9.0),
            vec2(corner.x + 2.0, y - 8.0),
            vec2(corner.x + 2.0, y + 14.0),
        ],
        SOOT,
    );
    ink.convex(&cut(3.0), SOOT);
    ink.convex(&cut(0.0), WHITE);
    ink.convex(
        &[
            vec2(corner.x - 13.0, y + 7.0),
            vec2(corner.x + 3.0, y - 4.0),
            vec2(corner.x + 3.0, y + 10.0),
        ],
        WHITE,
    );
}

/// What goes across the middle before the off: the event, what must be done, and the count.
pub fn poster(ink: &mut Ink, letters: &Lettering, world: &World) {
    if world.phase == Phase::Racing && world.phase_time < 0.8 {
        let t = world.phase_time / 0.8;
        let size = 150.0 * (t * 9.0).min(1.0) * (1.0 - t.powi(6));
        let big = style(size.max(1.0), GOLD).centred();
        raised(
            ink,
            letters,
            "GO!",
            vec2(WIDTH / 2.0, 420.0 - size / 2.0),
            &big,
            SOOT,
        );
    }
    if world.phase != Phase::Ready {
        return;
    }
    let size = vec2(760.0, 158.0);
    let corner = vec2((WIDTH - size.x) / 2.0, 478.0);
    panel(ink, corner, size, NIGHT);
    let run = format!("RUN {} OF {RUNS}", world.number);
    letters.write(
        ink,
        &run,
        vec2(WIDTH / 2.0, corner.y + 24.0),
        &style(16.0, SKY).centred(),
    );
    let name = mountain(world.number).name;
    raised(
        ink,
        letters,
        name,
        vec2(WIDTH / 2.0, corner.y + 50.0),
        &style(38.0, GOLD).centred(),
        pressed(),
    );
    let task = match world.skill.to_beat {
        0 => "JUST GET TO THE BOTTOM",
        1 => "BEAT ONE KITTEN",
        2 => "BEAT TWO KITTENS",
        _ => "BEAT THREE KITTENS",
    };
    letters.write(
        ink,
        task,
        vec2(WIDTH / 2.0, corner.y + 110.0),
        &style(20.0, PAPER).centred(),
    );

    // The same without words: what to press, and whom to beat or where to go.
    let (left, right) = (corner.x + 84.0, corner.x + size.x - 84.0);
    for side in [-1.0, 1.0] {
        let key = vec2(left + 29.0 * side, corner.y + 92.0);
        button(ink, key - 23.0, vec2(46.0, 42.0), PAPER, false);
        let tip =
            [(13.0, 0.0), (-3.0, -11.0), (-3.0, 11.0)].map(|(x, y)| key + vec2(x * side, y - 2.0));
        ink.convex(&tip, SOOT);
        ink.line(
            key + vec2(-12.0 * side, -2.0),
            key + vec2(0.0, -2.0),
            7.0,
            SOOT,
        );
    }
    match world.skill.to_beat {
        0 => flag(ink, vec2(right - 24.0, corner.y + 66.0), 1.6),
        count => {
            for k in 0..count {
                let x = right + 40.0 * (k as f32 - (count - 1) as f32 / 2.0);
                token(ink, vec2(x, corner.y + 78.0), k, 15.0);
                let tick = vec2(x, corner.y + 112.0);
                ink.circle(tick, 11.0, MINT);
                ink.stroke(
                    &[
                        tick + vec2(-5.0, 0.0),
                        tick + vec2(-1.2, 4.2),
                        tick + vec2(5.4, -4.6),
                    ],
                    3.6,
                    SOOT,
                    false,
                );
            }
        }
    }

    // The count, on a rosette.
    let left = READY - world.phase_time;
    let number = left.ceil().clamp(1.0, READY);
    let pop = 1.0 + 0.25 * (1.0 - ((number - left) / 0.16).min(1.0));
    let at = vec2(WIDTH / 2.0, 392.0);
    for x in [-1.0, 1.0] {
        let tail = [
            vec2(8.0 * x, 30.0),
            vec2(44.0 * x, 96.0),
            vec2(26.0 * x, 90.0),
            vec2(14.0 * x, 104.0),
            vec2(-8.0 * x, 34.0),
        ];
        ink.convex(&tail.map(|p| at + p), mix(RUBY, SOOT, 0.3));
    }
    let petals: Vec<Vec2> = (0..32)
        .map(|k| {
            let out = if k % 2 == 0 { 70.0 } else { 61.0 };
            at + Vec2::from_angle(k as f32 / 32.0 * std::f32::consts::TAU) * out * pop
        })
        .collect();
    ink.convex(&petals, RUBY);
    ink.circle(at, 52.0 * pop, GOLD);
    ink.circle(at, 46.0 * pop, PAPER);
    let tall = 62.0 * pop;
    let digit = style(tall, SOOT).centred();
    letters.write(ink, &number.to_string(), at - vec2(0.0, tall / 2.0), &digit);
}

/// The finishing order, with everybody's face.
pub fn results(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    let age = match world.phase {
        Phase::Home | Phase::Short => world.phase_time,
        Phase::Won | Phase::Lost => RESULTS,
        _ => return,
    };
    let rise = ((age - 0.35) / 0.4).clamp(0.0, 1.0);
    if rise <= 0.0 {
        return;
    }
    let rise = 1.0 - (1.0 - rise).powi(3);
    let size = vec2(860.0, 264.0);
    let corner = vec2((WIDTH - size.x) / 2.0, 424.0 + 330.0 * (1.0 - rise));
    panel(ink, corner, size, NIGHT);

    let short = matches!(world.phase, Phase::Short | Phase::Lost);
    let heading = match world.place {
        _ if short && world.trays == 0 => "NO TRAYS LEFT".to_owned(),
        _ if short => "TOO SLOW! TRY AGAIN".to_owned(),
        Some(place) => format!(
            "{}!",
            ["FIRST", "SECOND", "THIRD", "FOURTH", "FIFTH"][place - 1]
        ),
        None => return,
    };
    let colour = if short { CORAL } else { GOLD };
    raised(
        ink,
        letters,
        &heading,
        vec2(WIDTH / 2.0, corner.y + 24.0),
        &style(34.0, colour).centred(),
        pressed(),
    );

    let light = mountain(world.number).light;
    for (k, who) in order(world).into_iter().enumerate() {
        let middle = corner + vec2(size.x * (k as f32 + 0.5) / 5.0, 0.0);
        let you = who == YOU;
        if you {
            ink.rect(
                middle.x - 76.0,
                corner.y + 70.0,
                152.0,
                176.0,
                mix(NIGHT, GOLD, 0.34),
            );
        }
        letters.write(
            ink,
            PLACES[k],
            middle + vec2(0.0, 82.0),
            &style(20.0, if you { GOLD } else { PAPER }).centred(),
        );
        let mood = match k {
            _ if you && short => Mood::Cross,
            _ if you => Mood::Merry,
            0 => Mood::Glee,
            1 | 2 => CATS[who].nature,
            _ => Mood::Cross,
        };
        let hop = if matches!(mood, Mood::Merry | Mood::Glee) {
            5.0 * (time * 7.0).sin().abs()
        } else {
            0.0
        };
        let mut pen = pen(ink, light, middle + vec2(0.0, 178.0 - hop), 2.0);
        kitten::face(
            &mut pen,
            who,
            Vec2::ZERO,
            &Pose::still(mood, time + k as f32),
        );
        letters.write(
            ink,
            CATS[who].name,
            middle + vec2(0.0, 222.0),
            &style(13.0, if you { GOLD } else { PAPER })
                .lightest()
                .centred(),
        );
    }
}

/// The flaps of a striped tent, which hide the change from one mountain to the next.
/// `shut` runs from 0 to 1.
pub fn curtains(ink: &mut Ink, shut: f32) {
    const STRIPES: usize = 8;
    if shut <= 0.0 {
        return;
    }
    let shut = shut * shut * (3.0 - 2.0 * shut);
    let reach = (WIDTH / 2.0 + 30.0) * shut;
    for side in [-1.0, 1.0] {
        let x = |share: f32, low: bool| {
            // Gathered back at the foot until they meet.
            let long = reach * (1.0 - if low { 0.35 * (1.0 - shut) } else { 0.0 });
            WIDTH / 2.0 + side * (WIDTH / 2.0 + 24.0 - long * share)
        };
        for k in 0..STRIPES {
            let (a, b) = (k as f32 / STRIPES as f32, (k + 1) as f32 / STRIPES as f32);
            let colour = if k % 2 == 0 { RUBY } else { PAPER };
            let flap = [
                vec2(x(a, false), -24.0),
                vec2(x(b, false), -24.0),
                vec2(x(b, true), 744.0),
                vec2(x(a, true), 744.0),
            ];
            ink.convex(&flap, colour);
            let fold = a + (b - a) * 0.68;
            ink.convex(
                &[
                    vec2(x(fold, false), -24.0),
                    flap[1],
                    flap[2],
                    vec2(x(fold, true), 744.0),
                ],
                mix(colour, SOOT, 0.2),
            );
        }
        ink.line(
            vec2(x(1.0, false), -24.0),
            vec2(x(1.0, true), 744.0),
            9.0,
            GOLD,
        );
    }
}

/// How far the curtains are shut.
pub fn shut(world: &World) -> f32 {
    const TAKES: f32 = 0.45;
    let last = match world.phase {
        Phase::Home => world.number == RUNS,
        Phase::Short => world.trays == 0,
        _ => false,
    };
    match world.phase {
        // The first run of a game has nothing to hide.
        Phase::Ready if world.time > world.phase_time => 1.0 - world.phase_time / TAKES,
        Phase::Home | Phase::Short if !last => 1.0 - (RESULTS - world.phase_time) / TAKES,
        _ => 0.0,
    }
    .clamp(0.0, 1.0)
}

/// Everyone in every mood, for whoever draws them.
pub fn cast(ink: &mut Ink, time: f32) {
    ink.rect(-20.0, -20.0, WIDTH + 40.0, 760.0, SKY);
    let light = mountain(1).light;
    for who in 0..=RIVALS {
        for (k, mood) in Mood::ALL.into_iter().enumerate() {
            let at = vec2(66.0 + 114.0 * k as f32, 128.0 + 142.0 * who as f32);
            let pose = Pose {
                wind: k as f32 / 10.0,
                ..Pose::still(mood, time)
            };
            kitten::rider(&mut pen(ink, light, at, 1.75), who, &pose, RIM);
        }
    }
}
