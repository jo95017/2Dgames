//! Explosions, smoke, splashes, ribbons and floating points: strong shapes that come
//! quickly and go quickly.

use std::collections::HashMap;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::View;
use super::palette::{AMBER, INK, PAPER, Palette, RUST, WHITE_HOT};
use crate::shared::ink::{Ink, Place, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::storm_petrel::aircraft::{Damage, Flight, SONIC_SPEED};
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::random::{Random, hash};
use crate::storm_petrel::{Blast, Event, Phase, World};

/// The most particles alive at once.
const MOST: usize = 400;

/// Seconds a missile's ribbon hangs in the air, and the Petrel's.
const TRAIL_LIFE: f32 = 1.1;
const VAPOUR_LIFE: f32 = 0.75;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Smoke,
    /// Dark smoke from damage and wreckage.
    Soot,
    Flame,
    Spark,
    Debris,
    Drop,
}

struct Particle {
    look: Look,
    pos: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

/// The star at the heart of an explosion. A negative age has yet to start.
struct Burst {
    pos: Vec2,
    age: f32,
    size: f32,
    seed: i64,
}

struct Fountain {
    pos: Vec2,
    age: f32,
    size: f32,
}

struct Popup {
    pos: Vec2,
    age: f32,
    text: String,
    size: f32,
    colour: Color,
}

pub struct Effects {
    particles: Vec<Particle>,
    bursts: Vec<Burst>,
    fountains: Vec<Fountain>,
    popups: Vec<Popup>,
    /// Ribbons behind rockets and missiles, by serial number: places and their ages.
    trails: HashMap<u32, Vec<(Vec2, f32)>>,
    /// The ribbon from the Petrel's wing: places, ages and strengths.
    vapour: Vec<(Vec2, f32, f32)>,
    /// Seconds since the sound barrier was broken.
    boom: f32,
    random: Random,
    until_smoke: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self::new()
    }
}

impl Effects {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            bursts: Vec::new(),
            fountains: Vec::new(),
            popups: Vec::new(),
            trails: HashMap::new(),
            vapour: Vec::new(),
            boom: 10.0,
            random: Random::new(77),
            until_smoke: 0.0,
        }
    }

    fn particle(&mut self, look: Look, pos: Vec2, vel: Vec2, life: f32, size: f32) {
        if self.particles.len() < MOST {
            self.particles.push(Particle {
                look,
                pos,
                vel,
                age: 0.0,
                life,
                size,
            });
        }
    }

    /// Throws particles out from a point.
    fn spray(&mut self, look: Look, at: Vec2, count: usize, speed: f32, life: f32, size: f32) {
        for _ in 0..count {
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let vel = way * speed * self.random.range(0.35, 1.0);
            let life = life * self.random.range(0.6, 1.1);
            let size = size * self.random.range(0.6, 1.2);
            self.particle(look, at + way * size * 0.5, vel, life, size);
        }
    }

    fn burst(&mut self, pos: Vec2, delay: f32, size: f32) {
        let seed = (self.random.unit() * 1000.0) as i64;
        self.bursts.push(Burst {
            pos,
            age: -delay,
            size,
            seed,
        });
    }

    fn popup(&mut self, pos: Vec2, text: String, size: f32, colour: Color) {
        self.popups.push(Popup {
            pos,
            age: 0.0,
            text,
            size,
            colour,
        });
    }

    fn explode(&mut self, at: Vec2, size: Blast) {
        let (radius, bits) = match size {
            Blast::Small => (30.0, 4),
            Blast::Medium => (62.0, 9),
            Blast::Large => (125.0, 16),
        };

        self.burst(at, 0.0, radius);
        self.spray(Look::Smoke, at, bits, radius * 1.5, 0.9, radius * 0.34);
        self.spray(Look::Spark, at, bits, radius * 6.0, 0.42, radius * 0.3);
        self.spray(
            Look::Debris,
            at,
            bits,
            radius * 4.2,
            1.2,
            4.0 + radius * 0.06,
        );

        if size == Blast::Large {
            for i in 1..5 {
                let off = vec2(self.random.spread(90.0), self.random.range(-15.0, 70.0));
                self.burst(at + off, 0.09 * i as f32, radius * 0.55);
                self.spray(Look::Soot, at + off, 4, 70.0, 1.8, 30.0);
            }
        }
    }

    pub fn react(&mut self, event: &Event, world: &World) {
        match *event {
            Event::Explosion { at, size } => self.explode(at, size),
            Event::Flak { at } => {
                self.burst(at, 0.0, 34.0);
                self.spray(Look::Soot, at, 5, 60.0, 0.8, 13.0);
            }
            Event::Splash { at, big } => self.fountains.push(Fountain {
                pos: vec2(at.x, 0.0),
                age: 0.0,
                size: if big { 1.0 } else { 0.32 },
            }),
            Event::Struck { at } => self.spray(Look::Spark, at, 3, 240.0, 0.2, 9.0),
            Event::Dust { at } => self.spray(Look::Smoke, at, 1, 40.0, 0.35, 6.0),
            Event::PlayerHit { .. } => {
                let at = world.aircraft.pos;
                self.burst(at, 0.0, 30.0);
                self.spray(Look::Spark, at, 9, 330.0, 0.35, 12.0);
            }
            Event::Scraped { at, water: true } => self.fountains.push(Fountain {
                pos: at,
                age: 0.0,
                size: 0.8,
            }),
            Event::Scraped { at, water: false } => {
                self.spray(Look::Spark, at, 12, 380.0, 0.4, 13.0);
                self.spray(Look::Smoke, at, 5, 90.0, 0.7, 12.0);
            }
            Event::Touchdown { gentle } => {
                let at = world.aircraft.pos - vec2(0.0, 15.0);
                self.spray(Look::Smoke, at, 6, 90.0, 0.6, 9.0);
                if !gentle {
                    self.spray(Look::Spark, at, 12, 300.0, 0.4, 13.0);
                }
            }
            Event::NearMiss { points, .. } => {
                let at = world.aircraft.pos + vec2(-10.0, 34.0);
                // Several at once would print over each other.
                self.popups.retain(|popup| !popup.text.starts_with("CLOSE"));
                self.popup(at, format!("CLOSE +{points}"), 14.0, PAPER);
            }
            Event::Kill {
                at,
                points,
                combo,
                dome,
            } => {
                let grown = 15.0 + 2.0 * combo as f32 + if dome { 14.0 } else { 0.0 };
                let colour = if combo >= 4 || dome { AMBER } else { PAPER };
                self.popup(at + vec2(0.0, 30.0), points.to_string(), grown, colour);
            }
            Event::SonicBoom => self.boom = 0.0,
            Event::RocketAway => {
                let at = world.aircraft.pos - vec2(20.0, 8.0);
                self.spray(Look::Smoke, at, 4, 60.0, 0.4, 9.0);
            }
            Event::MissileAway { at } => self.spray(Look::Smoke, at, 6, 70.0, 0.6, 11.0),
            Event::Relaunched => {
                self.trails.clear();
                self.vapour.clear();
            }
            _ => {}
        }
    }

    /// Moves everything on by one step.
    pub fn step(&mut self, world: &World, dt: f32) {
        self.boom += dt;
        self.follow_missiles(world, dt);
        self.follow_petrel(world, dt);

        for particle in &mut self.particles {
            particle.age += dt;
            match particle.look {
                Look::Smoke | Look::Soot => {
                    particle.vel *= 1.0 - 3.2 * dt;
                    particle.vel.y += 26.0 * dt;
                }
                Look::Spark | Look::Flame => particle.vel *= 1.0 - 2.0 * dt,
                Look::Debris | Look::Drop => particle.vel.y -= 520.0 * dt,
            }
            particle.pos += particle.vel * dt;
        }
        self.particles.retain(|particle| {
            particle.age < particle.life
                && (particle.look != Look::Debris
                    || particle.pos.y > world.course.surface(particle.pos.x))
        });

        for burst in &mut self.bursts {
            burst.age += dt;
        }
        self.bursts.retain(|burst| burst.age < 0.42);

        for fountain in &mut self.fountains {
            fountain.age += dt;
        }
        self.fountains.retain(|fountain| fountain.age < 0.9);

        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|popup| popup.age < 1.0);
    }

    fn follow_missiles(&mut self, world: &World, dt: f32) {
        for trail in self.trails.values_mut() {
            for point in trail.iter_mut() {
                point.1 += dt;
            }
            trail.retain(|point| point.1 < TRAIL_LIFE);
        }
        self.trails.retain(|_, trail| !trail.is_empty());

        let rockets = world.rockets.iter().map(|r| (r.serial, r.pos, r.vel));
        let missiles = world.missiles.iter().map(|m| (m.serial, m.pos, m.vel()));
        for (serial, pos, vel) in rockets.chain(missiles) {
            let tail = pos - vel.normalize_or(Vec2::X) * 20.0;
            self.trails.entry(serial).or_default().push((tail, 0.0));
        }
    }

    fn follow_petrel(&mut self, world: &World, dt: f32) {
        for point in &mut self.vapour {
            point.1 += dt;
        }
        self.vapour.retain(|point| point.1 < VAPOUR_LIFE);

        let craft = &world.aircraft;
        let there = matches!(world.phase, Phase::Flying);
        if there {
            // The harder the turn and the faster the flight, the thicker the ribbon.
            let effort = (craft.vel.y.abs() / 230.0).powi(2) * (craft.vel.x / 330.0).min(1.4);
            let speed = ((craft.vel.x - 420.0) / 200.0).clamp(0.0, 1.0);
            let tip = craft.pos + Vec2::from_angle(craft.pitch).rotate(vec2(-30.0, -4.0));
            self.vapour.push((tip, 0.0, (effort + speed).min(1.0)));
        }

        self.until_smoke -= dt;
        if !there || self.until_smoke > 0.0 {
            return;
        }
        let tail = craft.pos + Vec2::from_angle(craft.pitch).rotate(vec2(-42.0, 4.0));
        let tail = tail + vec2(self.random.spread(6.0), self.random.spread(4.0));
        let drift = vec2(craft.vel.x * 0.25, self.random.range(0.0, 50.0));
        let puff = self.random.range(0.75, 1.35);
        let falling = craft.flight == Flight::Falling;
        match craft.damage() {
            Damage::None => {}
            Damage::Light => {
                self.particle(Look::Smoke, tail, drift, 0.7, 6.0 * puff);
                self.until_smoke = 0.05 * puff;
            }
            Damage::Heavy => {
                self.particle(Look::Soot, tail, drift, 1.0, 9.0 * puff);
                self.until_smoke = 0.035 * puff;
            }
            Damage::Critical | Damage::Wrecked => {
                self.particle(
                    Look::Soot,
                    tail,
                    drift,
                    1.3,
                    puff * if falling { 20.0 } else { 12.0 },
                );
                let flame = puff * if falling { 17.0 } else { 10.0 };
                self.particle(Look::Flame, tail, drift, 0.3, flame);
                self.until_smoke = 0.05 * puff;
            }
        }

        // Low and fast over the sea, the jet throws up spray.
        let low = craft.pos.y < 75.0 && world.course.is_water(craft.pos.x) && !world.over_deck();
        if low && craft.vel.x > 200.0 {
            let kick = vec2(craft.vel.x * 0.2, self.random.range(70.0, 170.0));
            self.particle(Look::Drop, vec2(craft.pos.x - 40.0, 2.0), kick, 0.5, 5.0);
        }
    }

    /// Ribbons and vapour, which belong behind the machines.
    pub fn draw_behind(&self, ink: &mut Ink, view: &View, palette: &Palette) {
        let smoke = mix(palette.cloud_lit, PAPER, 0.5);

        for trail in self.trails.values() {
            let points: Vec<Vec2> = trail.iter().map(|(at, _)| view.place(*at)).collect();
            for (extra, colour) in [(4.0, mix(palette.sky[5], INK, 0.4)), (0.0, smoke)] {
                ink.ribbon(&points, |i| {
                    let old = trail[i].1 / TRAIL_LIFE;
                    let width = 4.0 + 13.0 * old.sqrt();
                    (
                        (width * (1.0 - old) + extra).max(0.1),
                        fade(colour, 1.0 - old),
                    )
                });
            }
        }

        let points: Vec<Vec2> = self.vapour.iter().map(|p| view.place(p.0)).collect();
        ink.ribbon(&points, |i| {
            let (_, age, strength) = self.vapour[i];
            let old = age / VAPOUR_LIFE;
            (
                1.0 + 7.0 * strength,
                fade(PAPER, 0.85 * strength * (1.0 - old)),
            )
        });
    }

    pub fn draw(&self, ink: &mut Ink, view: &View, palette: &Palette) {
        for fountain in &self.fountains {
            draw_fountain(ink, view, fountain, palette);
        }
        for particle in &self.particles {
            draw_particle(ink, view, particle, palette);
        }
        for burst in self.bursts.iter().filter(|burst| burst.age >= 0.0) {
            draw_burst(ink, view, burst);
        }
    }

    pub fn draw_popups(&self, ink: &mut Ink, letters: &Lettering, view: &View) {
        for popup in &self.popups {
            // It jumps up, hangs, and shrinks away.
            let rise = 34.0 * (1.0 - (1.0 - popup.age.min(0.35) / 0.35).powi(3));
            let size = popup.size * (1.0 - ((popup.age - 0.75) / 0.25).clamp(0.0, 1.0));
            if size < 2.0 {
                continue;
            }
            let at = view.place(popup.pos) - vec2(0.0, rise);
            let style = Style::new(size, INK).centred();
            for off in [
                vec2(2.2, 0.0),
                vec2(-2.2, 0.0),
                vec2(0.0, 2.2),
                vec2(0.0, -2.2),
            ] {
                letters.write(ink, &popup.text, at + off, &style);
            }
            letters.write(
                ink,
                &popup.text,
                at,
                &Style {
                    colour: popup.colour,
                    ..style
                },
            );
        }
    }

    /// The cone of vapour that forms near the speed of sound, and the shock ring as it
    /// is passed.
    pub fn draw_cone(&self, ink: &mut Ink, view: &View, world: &World) {
        let craft = &world.aircraft;
        let place = Place::new(view.place(craft.pos)).turned(craft.pitch);
        let strength = ((craft.vel.x - SONIC_SPEED + 45.0) / 50.0).clamp(0.0, 1.0);

        if strength > 0.0 && craft.flight == Flight::Flying {
            let flutter = 1.0 + 0.06 * (world.time * 40.0).sin();
            for (x, size, alpha) in [(20.0, 1.0, 0.7), (-14.0, 0.6, 0.45)] {
                for side in [1.0, -1.0] {
                    // Swept back from the body and thinning to nothing.
                    let sheet: [Vec2; 7] = std::array::from_fn(|i| {
                        let t = i as f32 / 6.0;
                        let out = 7.0 + 62.0 * size * flutter * strength * t.powf(0.75);
                        place.apply(vec2(x - 66.0 * size * t.powf(1.4), out * side))
                    });
                    ink.ribbon(&sheet, |i| {
                        let t = i as f32 / 6.0;
                        let clear = alpha * strength * (1.0 - t);
                        ((20.0 * size * (1.0 - t)).max(1.0), fade(PAPER, clear))
                    });
                }
            }
        }

        if self.boom < 0.5 {
            let t = self.boom / 0.5;
            let out = 1.0 - (1.0 - t).powi(3);
            let at = view.place(craft.pos) - vec2(craft.vel.x * self.boom, 0.0);
            ink.ring(
                at,
                30.0 + 210.0 * out,
                16.0 * (1.0 - t) + 0.5,
                fade(PAPER, 1.0 - t),
            );
        }
    }
}

fn draw_particle(ink: &mut Ink, view: &View, particle: &Particle, palette: &Palette) {
    if !view.shows(particle.pos, 60.0) {
        return;
    }

    let at = view.place(particle.pos);
    let t = particle.age / particle.life;
    match particle.look {
        Look::Smoke | Look::Soot => {
            // Swells, then closes up like a hole: no fading, so the shapes stay strong.
            let swell = (t * 5.0).min(1.0);
            let size = particle.size * (0.5 + 0.8 * swell) * (1.0 - t * t);
            let (lit, shade) = if particle.look == Look::Smoke {
                (
                    mix(PAPER, palette.cloud_lit, 0.4),
                    mix(palette.cloud_shade, PAPER, 0.25),
                )
            } else {
                (
                    mix(INK, palette.cloud_shade, 0.42),
                    mix(INK, palette.cloud_shade, 0.12),
                )
            };
            ink.circle(at, size, shade);
            ink.circle(at + vec2(size * 0.16, -size * 0.2), size * 0.74, lit);
        }
        Look::Flame => {
            let size = particle.size * (1.0 - t);
            ink.circle(at, size, mix(AMBER, RUST, t));
            ink.circle(at, size * 0.5, mix(WHITE_HOT, AMBER, t));
        }
        Look::Spark => {
            let way = vec2(particle.vel.x, -particle.vel.y).normalize_or(Vec2::X);
            let length = particle.size * (1.0 - t);
            ink.line(
                at - way * length,
                at,
                3.4 * (1.0 - t) + 0.4,
                mix(WHITE_HOT, AMBER, t),
            );
        }
        Look::Debris => {
            let place = Place::new(at).turned(particle.age * 11.0 + particle.size);
            let size = particle.size;
            let chip = [
                vec2(-size, -size * 0.6),
                vec2(size, 0.0),
                vec2(-size * 0.3, size * 0.8),
            ];
            ink.convex(
                &chip.map(|p| place.apply(p)),
                if t < 0.25 { RUST } else { INK },
            );
        }
        Look::Drop => ink.circle(at, particle.size * (1.0 - t), palette.foam),
    }
}

/// A star that leaps out and is eaten away from the middle.
fn draw_burst(ink: &mut Ink, view: &View, burst: &Burst) {
    let at = view.place(burst.pos);
    let t = burst.age / 0.42;
    let out = 1.0 - (1.0 - t).powi(4);
    let gone = ((t - 0.35) / 0.65).clamp(0.0, 1.0);

    // White-hot at first, then the colours show from the outside in.
    let core = if burst.age < 0.05 { 0.72 } else { 0.36 };
    let layers = [(1.0, INK), (0.88, RUST), (0.64, AMBER), (core, WHITE_HOT)];
    for (i, (share, colour)) in layers.into_iter().enumerate() {
        let shrink = (1.0 - gone * (1.0 + 0.35 * i as f32)).max(0.0);
        let radius = burst.size * share * (0.6 + 0.65 * out) * shrink;
        if radius > 1.0 {
            star(ink, at, radius, burst.seed + i as i64 / 2, colour);
        }
    }

    ink.ring(
        at,
        burst.size * (0.8 + 1.5 * out),
        burst.size * 0.12 * (1.0 - t) + 0.3,
        fade(PAPER, 0.9 * (1.0 - t)),
    );
}

/// A disc with uneven spikes. Each spike is its own sliver, so the star may be hollow
/// between them.
fn star(ink: &mut Ink, at: Vec2, radius: f32, seed: i64, colour: Color) {
    const SPIKES: i64 = 11;
    let turn =
        |i: f32| Vec2::from_angle((i / SPIKES as f32 + hash(400, seed)) * std::f32::consts::TAU);

    ink.circle(at, radius * 0.66, colour);
    for i in 0..SPIKES {
        let reach = radius * (0.78 + 0.42 * hash(401, seed * 13 + i));
        ink.convex(
            &[
                at + turn(i as f32 - 0.62) * radius * 0.5,
                at + turn(i as f32) * reach,
                at + turn(i as f32 + 0.62) * radius * 0.5,
            ],
            colour,
        );
    }
}

/// A column of water in three plumes, which rises fast and falls back.
fn draw_fountain(ink: &mut Ink, view: &View, fountain: &Fountain, palette: &Palette) {
    let foot = view.place(fountain.pos);
    let t = fountain.age / 0.9;
    let height = (t.sqrt() * (1.0 - t) * 2.6).min(1.0) * 118.0 * fountain.size;
    let wide = 15.0 * fountain.size * (1.0 - t * 0.5);

    let shade = mix(palette.foam, palette.sea_far, 0.5);
    for (lean, share, colour) in [
        (-0.42, 0.62, shade),
        (0.45, 0.7, shade),
        (0.02, 1.0, palette.foam),
    ] {
        let tip = foot + vec2(lean * height * 0.8, -height * share);
        ink.convex(
            &[
                foot + vec2(lean * 26.0 - wide, 2.0),
                foot.lerp(tip, 0.55) + vec2(-wide * 0.85, 0.0),
                tip,
                foot.lerp(tip, 0.55) + vec2(wide * 0.85, 0.0),
                foot + vec2(lean * 26.0 + wide, 2.0),
            ],
            colour,
        );
    }
    let ring = vec2(30.0 + 70.0 * t, 5.0 * (1.0 - t)) * fountain.size;
    ink.ellipse(foot + vec2(0.0, 3.0), ring, fade(palette.foam, 1.0 - t));
}

/// The caption's roman number for a stage.
pub fn numeral(stage: Stage) -> &'static str {
    match stage {
        Stage::Sea => "I",
        Stage::Shelf => "II",
        Stage::Caldera => "III",
        Stage::Harbour => "IV",
        Stage::Storm => "V",
    }
}
