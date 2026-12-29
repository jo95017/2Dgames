//! The enemy's machines and the *Fulmar*, cut from flat shapes.
//!
//! The Combine's machines are dark and angular with teal lights. Each has a pale edge
//! printed behind it, so it stands out against every background.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::View;
use super::palette::{AMBER, INK, PAPER, PAPER_SHADE, Palette, RUST, RUST_SHADE, TEAL, WHITE_HOT};
use crate::shared::ink::{Ink, Place, Shape, fade, hex, mix};
use crate::storm_petrel::World;
use crate::storm_petrel::enemies::{Enemy, Kind};
use crate::storm_petrel::weapons::{Bomb, Missile, Shell, Shot};
use crate::storm_petrel::world::{DECK_HEIGHT, Ship};

const DARK: Color = hex(0x1c2038);
const PLATE: Color = hex(0x343b5e);
const EDGE: Color = hex(0x5c6690);
const HOT: Color = hex(0xff5a3c);

struct Part {
    shape: Shape,
    colour: Color,
}

/// Several flat parts that make one picture.
struct Cutout(Vec<Part>);

impl Cutout {
    fn new(parts: &[(Color, &[(f32, f32)])]) -> Self {
        Self(
            parts
                .iter()
                .map(|&(colour, points)| Part {
                    shape: Shape::new(points),
                    colour,
                })
                .collect(),
        )
    }

    fn draw(&self, ink: &mut Ink, place: &Place, edge: Color) {
        for part in &self.0 {
            ink.outline(&part.shape, place, 5.0, edge);
        }
        for part in &self.0 {
            ink.shape(&part.shape, place, part.colour);
        }
    }
}

pub struct Machines {
    boat: Cutout,
    corvette: Cutout,
    pit: Cutout,
    launcher: Cutout,
    helicopter: Cutout,
    fighter: Cutout,
    shed: Cutout,
    truck: Cutout,
    freighter: Cutout,
    crane: Cutout,
    ship: Cutout,
    tower: Cutout,
}

impl Default for Machines {
    fn default() -> Self {
        Self::new()
    }
}

impl Machines {
    #[rustfmt::skip]
    pub fn new() -> Self {
        Self {
            // These two face left, towards the player.
            boat: Cutout::new(&[
                (PLATE, &[(-20., 2.), (-12., 17.), (16., 17.), (24., 2.)]),
                (DARK, &[(-64., 7.), (-46., -20.), (52., -20.), (62., 3.), (20., 3.), (-20., 3.)]),
                (EDGE, &[(-64., 7.), (-60., 1.), (60., -2.), (62., 3.), (20., 3.), (-20., 3.)]),
                (TEAL, &[(-13., 12.), (-11., 15.), (4., 15.), (4., 12.)]),
            ]),
            corvette: Cutout::new(&[
                (PLATE, &[(-62., -6.), (-44., 26.), (-6., 26.), (2., 44.), (24., 44.), (34., 20.), (74., 20.), (84., -8.)]),
                (EDGE, &[(-6., 26.), (2., 44.), (24., 44.), (28., 34.), (6., 34.), (2., 26.)]),
                (DARK, &[(-172., 2.), (-138., -44.), (150., -44.), (168., -8.), (84., -8.), (-60., -6.)]),
                (EDGE, &[(-172., 2.), (-166., -6.), (166., -13.), (168., -8.), (84., -8.), (-60., -6.)]),
                (TEAL, &[(-42., 18.), (-39., 23.), (-8., 23.), (-8., 18.)]),
                (HOT, &[(-152., -26.), (-138., -44.), (150., -44.), (153., -38.), (-134., -36.)]),
            ]),
            pit: Cutout::new(&[
                (DARK, &[(-42., -26.), (-34., 2.), (-20., 10.), (20., 10.), (34., 2.), (42., -26.)]),
                (PLATE, &[(-34., 2.), (-20., 10.), (20., 10.), (34., 2.), (28., -2.), (-28., -2.)]),
                (TEAL, &[(-24., -10.), (-24., -6.), (24., -6.), (24., -10.)]),
            ]),
            launcher: Cutout::new(&[
                (DARK, &[(-44., -28.), (-38., -8.), (38., -8.), (44., -28.)]),
                (PLATE, &[(-30., -8.), (-22., 6.), (26., 6.), (32., -8.)]),
                (TEAL, &[(-34., -18.), (-32., -14.), (32., -14.), (34., -18.)]),
            ]),
            // Faces left.
            helicopter: Cutout::new(&[
                (PLATE, &[(48., 2.), (56., 22.), (64., 22.), (62., 0.)]),
                (DARK, &[(-46., -4.), (-34., 8.), (-14., 15.), (12., 15.), (24., 7.), (64., 4.), (64., -1.), (22., -8.), (10., -14.), (-30., -14.), (-44., -9.)]),
                (EDGE, &[(-14., 15.), (-8., 20.), (10., 20.), (12., 15.)]),
                (PLATE, &[(-8., -6.), (-4., -1.), (18., -1.), (14., -6.)]),
                (TEAL, &[(-40., 0.), (-33., 6.), (-18., 11.), (-16., 1.)]),
            ]),
            // Faces right, like the player.
            fighter: Cutout::new(&[
                (PLATE, &[(-30., 6.), (-46., 24.), (-36., 24.), (-6., 7.)]),
                (DARK, &[(48., -3.), (16., 7.), (-24., 9.), (-46., 4.), (-42., -5.), (-8., -9.), (24., -7.)]),
                (EDGE, &[(48., -3.), (16., 7.), (-24., 9.), (-46., 4.), (-20., 3.), (14., 1.)]),
                (PLATE, &[(14., -3.), (-34., -20.), (-44., -20.), (-26., -3.)]),
                (TEAL, &[(28., 0.), (18., 5.), (6., 6.), (10., 1.)]),
            ]),
            shed: Cutout::new(&[
                (DARK, &[
                    (-98., -34.), (-98., 12.), (-66., 32.), (-66., 12.), (-33., 32.), (-33., 12.),
                    (0., 32.), (0., 12.), (33., 32.), (33., 12.), (66., 32.), (66., 12.), (98., 32.), (98., -34.),
                ]),
                (PLATE, &[(-98., 6.), (-98., 12.), (98., 12.), (98., 6.)]),
            ]),
            // These two face left.
            truck: Cutout::new(&[
                (DARK, &[(-30., -8.), (-30., 0.), (-25., 8.), (-15., 8.), (-15., -8.)]),
                (PLATE, &[(-12., -8.), (-12., 11.), (-7., 14.), (25., 14.), (30., 11.), (30., -8.)]),
                (EDGE, &[(-12., 7.), (-12., 11.), (-7., 14.), (25., 14.), (30., 11.), (30., 7.)]),
                (TEAL, &[(-27., 0.), (-23., 5.), (-19., 5.), (-19., 0.)]),
            ]),
            freighter: Cutout::new(&[
                (PLATE, &[(72., 0.), (72., 34.), (76., 40.), (108., 40.), (112., 0.)]),
                (HOT, &[(94., 40.), (94., 54.), (106., 54.), (106., 40.)]),
                (TEAL, &[(76., 27.), (76., 33.), (104., 33.), (104., 27.)]),
                (EDGE, &[(-96., 0.), (-96., 17.), (-58., 17.), (-58., 0.)]),
                (RUST_SHADE, &[(-54., 0.), (-54., 26.), (-16., 26.), (-16., 0.)]),
                (PLATE, &[(-12., 0.), (-12., 17.), (26., 17.), (26., 0.)]),
                (EDGE, &[(30., 0.), (30., 26.), (66., 26.), (66., 0.)]),
                (DARK, &[(-140., 10.), (-118., 2.), (134., 2.), (138., -6.), (126., -34.), (-118., -34.)]),
                (HOT, &[(-122., -26.), (-118., -34.), (126., -34.), (129., -26.)]),
            ]),
            crane: Cutout::new(&[
                (DARK, &[(-40., -88.), (-30., 48.), (-20., 48.), (-28., -88.)]),
                (DARK, &[(28., -88.), (20., 48.), (30., 48.), (40., -88.)]),
                (PLATE, &[(-92., 48.), (-92., 58.), (60., 62.), (60., 48.)]),
                (EDGE, &[(-92., 55.), (-92., 58.), (60., 62.), (60., 58.)]),
                (DARK, &[(-6., 60.), (6., 60.), (14., 84.), (8., 84.)]),
                (HOT, &[(26., 48.), (26., 36.), (48., 36.), (48., 48.)]),
            ]),
            ship: Cutout::new(&[
                (hex(0x2b3a5c), &[(-312., 62.), (330., 62.), (352., 74.), (356., 68.), (300., -4.), (284., -24.), (-284., -24.), (-300., 24.)]),
                (hex(0x1f2a47), &[(-292., 4.), (302., 4.), (284., -24.), (-284., -24.)]),
                (PAPER, &[(-312., 56.), (-312., 64.), (326., 64.), (352., 76.), (356., 68.), (330., 56.)]),
                (RUST, &[(-305., 38.), (-303., 32.), (322., 32.), (327., 38.)]),
            ]),
            tower: Cutout::new(&[
                (PAPER_SHADE, &[(-206., 62.), (-200., 104.), (-186., 104.), (-180., 138.), (-128., 138.), (-120., 104.), (-88., 104.), (-80., 62.)]),
                (PAPER, &[(-206., 62.), (-200., 104.), (-186., 104.), (-180., 138.), (-160., 138.), (-164., 62.)]),
                (RUST, &[(-184., 114.), (-182., 124.), (-124., 124.), (-122., 114.)]),
                (INK, &[(-176., 128.), (-175., 133.), (-133., 133.), (-131., 128.)]),
                (hex(0x2b3a5c), &[(-156., 138.), (-155., 186.), (-151., 186.), (-150., 138.)]),
                (hex(0x2b3a5c), &[(-170., 166.), (-170., 169.), (-136., 169.), (-136., 166.)]),
            ]),
        }
    }

    pub fn draw_enemies(&self, ink: &mut Ink, view: &View, palette: &Palette, world: &World) {
        let edge = mix(palette.sky[0], WHITE_HOT, 0.35);
        for enemy in &world.enemies {
            if view.shows(enemy.pos, 220.0) {
                self.draw_enemy(ink, view, enemy, world, edge);
            }
        }
    }

    fn draw_enemy(&self, ink: &mut Ink, view: &View, enemy: &Enemy, world: &World, edge: Color) {
        let at = view.place(enemy.pos);
        let half = enemy.kind.half_size();
        let place = Place::new(at);
        let gap = world.aircraft.pos - enemy.pos;
        let time = world.time;

        match enemy.kind {
            Kind::Boat => {
                let rock = (enemy.age * 1.8).sin();
                let place = Place::new(at + vec2(0.0, rock * 2.0)).turned(rock * 0.025);
                gun(
                    ink,
                    place.apply(vec2(-34.0, 8.0)),
                    gap,
                    24.0,
                    enemy.windup,
                    edge,
                );
                self.boat.draw(ink, &place, edge);
                wake(ink, place.apply(vec2(-52.0, -17.0)), time, 1.0);
            }
            Kind::Corvette => {
                let place = Place::new(at).turned((enemy.age * 0.9).sin() * 0.008);
                gun(
                    ink,
                    place.apply(vec2(-104.0, 4.0)),
                    gap,
                    34.0,
                    enemy.windup,
                    edge,
                );
                self.corvette.draw(ink, &place, edge);
                dish(ink, place.apply(vec2(13.0, 58.0)), 24.0, time, edge);
                ink.line(
                    place.apply(vec2(13., 44.)),
                    place.apply(vec2(13., 58.)),
                    3.0,
                    DARK,
                );
                lock_light(ink, place.apply(vec2(52.0, 27.0)), enemy.lock, time);
                wake(ink, place.apply(vec2(-150.0, -40.0)), time, 1.8);
            }
            Kind::GunPit => {
                gun(
                    ink,
                    place.apply(vec2(0.0, 8.0)),
                    gap,
                    34.0,
                    enemy.windup,
                    edge,
                );
                self.pit.draw(ink, &place, edge);
            }
            Kind::Mast => mast(ink, &place, time, edge),
            Kind::Launcher => {
                let aim = vec2(gap.x.signum() * 0.75, 1.0).normalize();
                let root = place.apply(vec2(0.0, 4.0));
                let tip = root + vec2(aim.x, -aim.y) * 40.0;
                ink.line(root, tip, 18.0, edge);
                ink.line(root, tip, 13.0, PLATE);
                ink.line(root.lerp(tip, 0.25), tip, 5.0, mix(HOT, AMBER, enemy.lock));
                self.launcher.draw(ink, &place, edge);
                lock_light(ink, place.apply(vec2(0.0, -1.0)), enemy.lock, time);
            }
            Kind::Helicopter => {
                let place = Place::new(at + vec2(0.0, (enemy.age * 1.6).sin() * 3.0)).turned(0.06);
                gun(
                    ink,
                    place.apply(vec2(-26.0, -14.0)),
                    gap,
                    20.0,
                    enemy.windup,
                    edge,
                );
                self.helicopter.draw(ink, &place, edge);
                rotor(ink, &place, time, edge);
            }
            Kind::Truck => {
                let place = place.turned(world.course.slope(enemy.pos.x).atan());
                for x in [-21.0, 6.0, 21.0] {
                    ink.circle(place.apply(vec2(x, -8.0)), 7.5, edge);
                    ink.circle(place.apply(vec2(x, -8.0)), 5.5, DARK);
                }
                self.truck.draw(ink, &place, edge);
            }
            Kind::Freighter => {
                let place = Place::new(at).turned((enemy.age * 0.8).sin() * 0.008);
                self.freighter.draw(ink, &place, edge);
                wake(ink, place.apply(vec2(-128.0, -31.0)), time, 1.4);
            }
            Kind::Fighter => self.fighter(ink, enemy, at, world, edge),
            Kind::Crane => {
                self.crane.draw(ink, &place, edge);
                let sway = (time * 0.8 + enemy.pos.x).sin() * 5.0;
                let (from, to) = (vec2(-66.0, 48.0), vec2(-66.0 + sway, -6.0));
                ink.line(place.apply(from), place.apply(to), 2.0, DARK);
                let load = place.apply(to);
                ink.rect(load.x - 20.0, load.y, 40.0, 17.0, RUST_SHADE);
                blinker(ink, place.apply(vec2(11.0, 86.0)), time, HOT);
            }
            Kind::Dome => dome(
                ink,
                at,
                half,
                time,
                enemy.toughness / Kind::Dome.toughness(),
                edge,
            ),
            Kind::Shed => {
                self.shed.draw(ink, &place, edge);
                for i in 0..6 {
                    let corner = place.apply(vec2(-84.0 + 30.0 * i as f32, -6.0));
                    ink.rect(
                        corner.x,
                        corner.y,
                        17.0,
                        9.0,
                        if i == 3 { TEAL } else { AMBER },
                    );
                }
            }
        }
    }

    fn fighter(&self, ink: &mut Ink, enemy: &Enemy, at: Vec2, world: &World, edge: Color) {
        // It always flies left, towards the player.
        let place = Place::new(at).scaled(-1.0, 1.0);

        let flicker = 0.8 + 0.2 * (world.time * 63.0 + enemy.pos.x).sin();
        let flame = [
            vec2(-44., 4.),
            vec2(-44. - 38. * flicker, 0.),
            vec2(-42., -4.),
        ];
        ink.convex(&flame.map(|p| place.apply(p)), TEAL);
        self.fighter.draw(ink, &place, edge);

        if enemy.windup > 0.0 {
            glow(ink, place.apply(vec2(50.0, -3.0)), enemy.windup);
        }
        lock_light(ink, at, enemy.lock, world.time);
    }

    pub fn draw_ship(&self, ink: &mut Ink, view: &View, ship: &Ship, time: f32, palette: &Palette) {
        let at = view.place(vec2(ship.x, 0.0));
        if !(-420.0..1700.0).contains(&at.x) {
            return;
        }

        let place = Place::new(at);
        let edge = mix(palette.sky[0], WHITE_HOT, 0.35);
        self.tower.draw(ink, &place, edge);
        dish(ink, place.apply(vec2(-153.0, 190.0)), 20.0, time, edge);
        self.ship.draw(ink, &place, edge);

        // A lit circle marks where to set down, with lamps running towards it.
        let deck = place.apply(vec2(0.0, DECK_HEIGHT)).y;
        ink.rect(at.x - 70.0, deck, 140.0, 5.0, RUST);
        for i in -9..=9 {
            let x = at.x + i as f32 * 30.0;
            let chase = (time * 2.0 - i as f32 * 0.16).rem_euclid(1.0) < 0.25;
            let colour = if chase { WHITE_HOT } else { AMBER };
            ink.circle(vec2(x, deck - 1.0), if chase { 3.6 } else { 2.4 }, colour);
        }
        for x in [-250.0, -210.0, 60.0, 100.0, 140.0, 180.0, 220.0] {
            ink.circle(place.apply(vec2(x, 20.0)), 3.2, fade(AMBER, 0.9));
        }
        blinker(ink, place.apply(vec2(-153.0, 200.0)), time, RUST);
        wake(ink, place.apply(vec2(294.0, -4.0)), time, -2.4);
    }
}

/// A barrel that follows the aircraft, and glows before it fires.
fn gun(ink: &mut Ink, at: Vec2, gap: Vec2, length: f32, windup: f32, edge: Color) {
    let aim = gap.normalize_or(Vec2::Y);
    let tip = at + vec2(aim.x, -aim.y.max(0.05)) * length;
    ink.line(at, tip, 11.0, edge);
    ink.line(at, tip, 6.5, DARK);
    ink.circle(at, 9.0, DARK);
    if windup > 0.0 {
        glow(ink, tip, windup);
    }
}

/// Blades turning too fast to follow: a pale blur with two dark ends flickering in it.
fn rotor(ink: &mut Ink, place: &Place, time: f32, edge: Color) {
    let hub = vec2(1.0, 27.0);
    ink.line(
        place.apply(hub - vec2(0.0, 8.0)),
        place.apply(hub),
        5.0,
        DARK,
    );
    let reach = 30.0 + 28.0 * (time * 41.0).cos().abs();
    let blade = |half: f32| [hub - vec2(half, 0.0), hub + vec2(half, 0.0)].map(|p| place.apply(p));
    let [from, to] = blade(60.0);
    ink.line(from, to, 6.0, fade(edge, 0.6));
    let [from, to] = blade(reach);
    ink.line(from, to, 3.5, DARK);

    let tail = place.apply(vec2(61.0, 14.0));
    let turn = Vec2::from_angle(time * 37.0) * 12.0;
    ink.circle(tail, 13.0, fade(edge, 0.45));
    ink.line(tail - turn, tail + turn, 3.0, DARK);
}

/// A light that swells just before a shot.
fn glow(ink: &mut Ink, at: Vec2, strength: f32) {
    ink.circle(at, 5.0 + 12.0 * strength, fade(AMBER, 0.45 * strength));
    ink.circle(at, 2.0 + 5.0 * strength, mix(AMBER, WHITE_HOT, strength));
}

/// Rings close in on a launcher as it locks on.
fn lock_light(ink: &mut Ink, at: Vec2, lock: f32, time: f32) {
    if lock <= 0.0 {
        return;
    }
    let blink = (time * (6.0 + 12.0 * lock)).sin() > 0.0;
    ink.ring(at, 58.0 - 40.0 * lock, 3.0, HOT);
    ink.circle(at, 7.0, if blink { WHITE_HOT } else { HOT });
}

fn blinker(ink: &mut Ink, at: Vec2, time: f32, colour: Color) {
    if time % 1.2 < 0.6 {
        ink.circle(at, 9.0, fade(colour, 0.3));
        ink.circle(at, 3.6, colour);
    }
}

/// A turning dish, which looks narrower as it turns side-on.
fn dish(ink: &mut Ink, at: Vec2, width: f32, time: f32, edge: Color) {
    let turn = (time * 1.9).cos();
    let radii = vec2((width * turn.abs()).max(3.0), width * 0.42);
    ink.ellipse(at, radii + 2.5, edge);
    ink.ellipse(at, radii, if turn > 0.0 { EDGE } else { DARK });
    ink.circle(at, 3.0, TEAL);
}

fn mast(ink: &mut Ink, place: &Place, time: f32, edge: Color) {
    let left = [vec2(-22., -82.), vec2(-5., 56.)].map(|p| place.apply(p));
    let right = [vec2(22., -82.), vec2(5., 56.)].map(|p| place.apply(p));

    let braces: Vec<Vec2> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            let side = if i % 2 == 0 { &left } else { &right };
            side[0].lerp(side[1], t)
        })
        .collect();

    for (width, colour) in [(9.0, edge), (4.5, DARK)] {
        ink.stroke(&left, width, colour, false);
        ink.stroke(&right, width, colour, false);
        ink.stroke(&braces, width * 0.6, colour, false);
    }
    dish(ink, place.apply(vec2(0.0, 66.0)), 32.0, time, edge);

    // Its sweep, for the player to see that it is watching.
    let pulse = (time * 0.7).fract();
    ink.ring(
        place.apply(vec2(0.0, 66.0)),
        20.0 + 70.0 * pulse,
        2.0,
        fade(TEAL, 0.6 * (1.0 - pulse)),
    );
}

/// A fuel dome. Its bands go dark as its armour fails.
fn dome(ink: &mut Ink, at: Vec2, half: Vec2, time: f32, health: f32, edge: Color) {
    let foot = at.y + half.y;
    let base = vec2(at.x, foot - 12.0);
    let radii = vec2(half.x, half.y * 2.0 - 12.0);

    ink.disc_above(base, radii + 3.0, foot, edge);
    ink.disc_above(base, radii, foot, DARK);
    ink.disc_above(
        base + vec2(-9.0, 4.0),
        radii * vec2(0.86, 0.88),
        base.y,
        PLATE,
    );
    ink.disc_above(
        base + vec2(-24.0, 6.0),
        radii * vec2(0.54, 0.68),
        base.y,
        EDGE,
    );

    for i in 0..3 {
        let lift = 0.24 + 0.24 * i as f32;
        let wide = radii.x * (1.0 - lift * lift).sqrt() - 7.0;
        let lit = health > i as f32 / 3.0;
        let pulse = 0.75 + 0.25 * (time * 2.6 - i as f32 * 0.9).sin();
        let colour = if lit { mix(DARK, TEAL, pulse) } else { DARK };
        let y = base.y - radii.y * lift;
        ink.line(vec2(at.x - wide, y), vec2(at.x + wide, y), 4.0, colour);
    }

    ink.rect(
        at.x - half.x - 10.0,
        foot - 13.0,
        half.x * 2.0 + 20.0,
        15.0,
        DARK,
    );
    ink.rect(
        at.x - half.x - 10.0,
        foot - 13.0,
        half.x * 2.0 + 20.0,
        3.5,
        AMBER,
    );
    blinker(ink, vec2(at.x, base.y - radii.y - 6.0), time, TEAL);
}

/// Foam where a hull meets the sea. A negative size points the other way.
fn wake(ink: &mut Ink, at: Vec2, time: f32, size: f32) {
    let lift = 7.0 + 2.0 * (time * 7.0).sin();
    let points = [
        vec2(-18.0 * size, 5.0),
        vec2(-4.0 * size, -lift),
        vec2(24.0 * size, 1.0),
        vec2(60.0 * size, 6.0),
    ];
    ink.convex(&points.map(|p| at + p), fade(PAPER, 0.9));
}

// --- things in flight ------------------------------------------------------------

pub fn draw_shot(ink: &mut Ink, view: &View, shot: &Shot, time: f32) {
    let at = view.place(shot.pos);
    let way = vec2(shot.vel.x, -shot.vel.y).normalize_or(Vec2::X);

    match shot.shell {
        Shell::Round => {
            ink.line(at - way * 34.0, at, 5.5, RUST);
            ink.line(at - way * 24.0, at, 2.8, WHITE_HOT);
        }
        Shell::Tracer => {
            ink.line(at - way * 26.0, at, 6.0, fade(HOT, 0.55));
            ink.circle(at, 8.5, WHITE_HOT);
            ink.circle(at, 6.0, HOT);
        }
        Shell::Flak => {
            let blink = (time * 26.0).sin() > 0.0;
            ink.line(at - way * 20.0, at, 4.0, fade(INK, 0.4));
            ink.circle(at, 9.0, WHITE_HOT);
            ink.circle(at, 7.0, INK);
            ink.circle(at, 3.2, if blink { HOT } else { AMBER });
        }
    }
}

pub fn draw_bomb(ink: &mut Ink, view: &View, bomb: &Bomb) {
    let place = Place::new(view.place(bomb.pos)).turned(bomb.vel.to_angle());
    let body = [
        vec2(14., 0.),
        vec2(8., 5.),
        vec2(-7., 5.),
        vec2(-12., 0.),
        vec2(-7., -5.),
        vec2(8., -5.),
    ];
    let fin = [vec2(-7., 0.), vec2(-17., 7.), vec2(-17., -7.)];
    ink.stroke(&body.map(|p| place.apply(p)), 4.0, PAPER, true);
    ink.convex(&fin.map(|p| place.apply(p)), RUST);
    ink.convex(&body.map(|p| place.apply(p)), INK);
}

pub fn draw_missile(ink: &mut Ink, view: &View, missile: &Missile, time: f32) {
    let at = view.place(missile.pos);
    let pulse = 0.5 + 0.5 * (time * 22.0).sin();
    ink.ring(at, 21.0 + 4.0 * pulse, 2.5, fade(HOT, 0.75));

    let place = Place::new(at).turned(missile.angle).scaled(1.25, 1.25);
    let hull = [
        vec2(18., 0.),
        vec2(11., 3.5),
        vec2(-16., 3.5),
        vec2(-16., -3.5),
        vec2(11., -3.5),
    ];
    let tail = [vec2(-8., 0.), vec2(-19., 9.), vec2(-19., -9.)];
    let tip = [vec2(18., 0.), vec2(9., 3.8), vec2(9., -3.8)];
    let flame = [vec2(-16., 3.), vec2(-36., 0.), vec2(-16., -3.)];

    ink.convex(&flame.map(|p| place.apply(p)), AMBER);
    ink.stroke(&hull.map(|p| place.apply(p)), 4.5, WHITE_HOT, true);
    ink.convex(&tail.map(|p| place.apply(p)), HOT);
    ink.convex(&hull.map(|p| place.apply(p)), DARK);
    ink.convex(&tip.map(|p| place.apply(p)), HOT);
}
