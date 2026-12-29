//! Playground Tag for the shared shell: from keys to rules, and from rules to pictures.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::WHITE;

use super::blocks::Blocks;
use super::child::{CAST, STRIDE};
use super::effects::{self, Effects};
use super::naming::Naming;
use super::palette::{IT, MARBLES, SAFE, STAR, THEME, Weather, YOU, look};
use super::sound::Sound;
use super::{Message, front, ground, place, players, screens};
use crate::playground_tag::maze::Dir;
use crate::playground_tag::names::Names;
use crate::playground_tag::{CHILDREN, Event, Input, PLAYER, Phase, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::scores;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

const FOLDER: &str = "playground-tag";

/// Seconds a message stays up.
const MESSAGE: f32 = 2.2;

pub struct PlaygroundTag {
    world: World,
    names: Names,
    seed: u64,
    blocks: Blocks,
    effects: Effects,
    sound: Sound,
    message: Option<Message>,

    /// Which ways were held at the last look, and which was pressed last.
    held: [bool; 4],
    latest: Option<Dir>,
    fire: bool,
    /// Pressed since the last step.
    tapped: Input,

    /// Where each child's legs are in their swing.
    strides: [f32; CHILDREN],
    time: f32,
    shake: f32,
}

impl PlaygroundTag {
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Notes the keys. Between two ways held at once, the later press counts.
    fn listen(&mut self, keys: &Keys) {
        let down = Dir::ALL.map(|dir| match dir {
            Dir::Up => keys.upward > 0.0 || keys.up,
            Dir::Left => keys.across < 0.0 || keys.left,
            Dir::Down => keys.upward < 0.0 || keys.down,
            Dir::Right => keys.across > 0.0 || keys.right,
        });
        for (i, dir) in Dir::ALL.into_iter().enumerate() {
            if down[i] && !self.held[i] {
                self.latest = Some(dir);
                self.tapped.want = Some(dir);
            }
        }
        self.held = down;

        let holding = |dir: &Dir| Dir::ALL.iter().zip(down).any(|(d, held)| d == dir && held);
        self.latest = self
            .latest
            .filter(holding)
            .or_else(|| Dir::ALL.into_iter().find(holding));

        self.tapped.dash |= keys.space || (keys.fire && !self.fire);
        self.fire = keys.fire;
    }

    fn step(&mut self, audio: &mut Audio) {
        let tapped = std::mem::take(&mut self.tapped);
        let input = Input {
            want: tapped.want.or(self.latest),
            dash: tapped.dash,
        };
        let before = std::array::from_fn::<_, CHILDREN, _>(|who| self.world.children[who].at());
        self.world.step(&input, STEP);

        for (who, before) in before.into_iter().enumerate() {
            let after = self.world.children[who].at();
            self.strides[who] += self.world.maze.gap(before, after).min(1.0) * STRIDE;
        }
        self.time += STEP;
        self.shake = (self.shake - STEP * 1.8).max(0.0);
        self.sound.pass_time(STEP);
        self.effects.pass_time(STEP);
        if let Some(message) = &mut self.message {
            message.age += STEP;
        }
        self.message.take_if(|message| message.age > MESSAGE);

        for event in self.world.take_events() {
            self.sound.react(&event, &self.world, audio);
            self.react(&event);
        }
        self.kick_up_dust();
    }

    fn announce(&mut self, text: String, colour: macroquad::prelude::Color) {
        self.message = Some(Message {
            text,
            colour,
            age: 0.0,
        });
    }

    fn react(&mut self, event: &Event) {
        let me = players::feet(&self.world, PLAYER) - vec2(0.0, 26.0);
        match *event {
            Event::Opens => {
                self.blocks = Blocks::new(&self.world.maze);
                self.effects.clear();
                self.message = None;
            }
            Event::Marble { at } => {
                let (deep, light) = MARBLES[ground::marble_kind(at)];
                self.effects
                    .sparkle(place(at.centre()), &[deep, light, WHITE], 9, 130.0);
            }
            Event::TreatArrives { at } => {
                self.effects
                    .sparkle(place(at.centre()), &[YOU, WHITE], 14, 170.0);
            }
            Event::TreatEaten { .. } => {
                let colours = [hex(0xff5f8f), YOU, WHITE, SAFE];
                self.effects.sparkle(me, &colours, 26, 240.0);
                self.effects.say("FAST!".into(), me - vec2(0.0, 40.0), YOU);
            }
            Event::Tagged { by, who } => {
                let at = players::feet(&self.world, who) - vec2(0.0, 24.0);
                self.effects.stars(at, 8);
                self.effects
                    .sparkle(at, &[CAST[who].top, CAST[by].top, WHITE], 14, 220.0);
                if who == PLAYER {
                    self.shake = 0.5;
                    self.announce("YOU ARE IT!".into(), YOU);
                } else {
                    if by == PLAYER {
                        self.shake = 0.25;
                        self.effects
                            .say("GOT YOU!".into(), at - vec2(0.0, 44.0), YOU);
                    }
                    self.announce(format!("{} IS IT!", self.names.of(who)), WHITE);
                }
            }
            Event::Chase => {
                if self.world.it == PLAYER {
                    self.announce("CATCH SOMEONE!".into(), YOU);
                }
            }
            Event::Dash => {
                for _ in 0..8 {
                    self.effects.puff(me + vec2(0.0, 24.0), WHITE);
                }
            }
            Event::StarLost => self.effects.sparkle(me, &[STAR, IT], 12, 160.0),
            Event::StarWon => self.effects.stars(me, 10),
            Event::TooLong => {
                self.shake = 0.4;
                self.announce("TOO SLOW! TRY AGAIN".into(), YOU);
            }
            Event::Bell { .. } => self.message = None,
            Event::Count { .. } | Event::Tick => {}
        }
    }

    /// Whoever is running fast leaves puffs of dust.
    fn kick_up_dust(&mut self) {
        let every = ((self.time / STEP) as u32).is_multiple_of(5);
        if !every || self.world.phase != Phase::Playing {
            return;
        }
        let colour = look(self.world.round).speck;
        for who in 0..CHILDREN {
            let child = &self.world.children[who];
            let quick = if who == PLAYER {
                self.world.is_dashing() || self.world.boost > 0.0
            } else {
                child.mind.sprint > 0.0
            };
            if quick && child.heading.is_some() {
                self.effects.puff(players::feet(&self.world, who), colour);
            }
        }
    }
}

/// The keys that give the rules an input.
fn keys_for(input: Input) -> Keys {
    let step = input.want.map_or(Vec2::ZERO, Dir::step);
    Keys {
        across: step.x,
        upward: -step.y,
        fire: input.dash,
        ..Keys::default()
    }
}

impl Act for PlaygroundTag {
    const FOLDER: &'static str = FOLDER;
    const EXTRA: Option<&'static str> = Some("NAMES");
    const SKILLS: [&'static str; 5] = ["EASY", "GENTLE", "LIVELY", "QUICK", "WILD"];
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "RUN"),
        ("SPACE", "DASH"),
        ("P", "PAUSE"),
        ("M", "SOUND ON/OFF"),
        ("RED", "IS IT. RUN AWAY!"),
        ("YELLOW", "IS YOU"),
        ("F11", "FULL SCREEN"),
        ("ESC", "BACK"),
    ];
    const THEME: Theme = THEME;

    type Props = Naming;

    fn props(testing: bool) -> Naming {
        let folder = if testing {
            None
        } else {
            scores::data_folder(FOLDER)
        };
        Naming::new(folder.map(|folder| folder.join("names.txt")))
    }

    fn new(level: u8, seed: u64, props: &Naming) -> Self {
        let world = World::new(level, seed);
        Self {
            blocks: Blocks::new(&world.maze),
            world,
            names: props.names.clone(),
            seed,
            effects: Effects::default(),
            sound: Sound::default(),
            message: None,
            held: [false; 4],
            latest: None,
            fire: false,
            tapped: Input::default(),
            strides: [0.0; CHILDREN],
            time: 0.0,
            shake: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            self.step(audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = self.world.autopilot();
        keys_for(Input {
            dash: input.dash && self.world.dash_rest <= 0.0,
            ..input
        })
    }

    fn give_up(&self) -> Keys {
        keys_for(self.world.give_up())
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.is_won()
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        let force = self.shake * self.shake * 26.0;
        vec2(noise(1, self.time * 22.0), noise(2, self.time * 22.0)) * force
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Naming, time: f32) {
        screens::title(ink, letters, &props.names, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, _props: &Naming) {
        let world = &self.world;
        let look = look(world.round);
        ground::tarmac(ink, look);
        let seed = self.seed.wrapping_add(world.round as u64 * 7);
        ground::chalk(ink, letters, &world.maze, look, seed);
        self.blocks.draw(ink, look, self.time);
        ground::marbles(ink, &world.marbles, self.time, world.it != PLAYER);
        if let Some(treat) = world.treat {
            ground::treat(ink, look, place(treat.cell.centre()), self.time, treat.left);
        }
        if look.weather == Weather::Bunting {
            screens::bunting(ink, 84.0, self.time);
        }
        players::draw(ink, world, look, &self.strides, self.time);
        self.blocks.draw_tunnels(ink);
        self.effects.draw(ink, letters);
        effects::weather(ink, look, self.time);
        players::signs(ink, letters, world, &self.names, self.time);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _props: &Naming) {
        front::board(ink, letters, &self.world, &self.names, self.time);
        if let Some(message) = &self.message {
            front::message(ink, letters, message);
        }
        match self.world.phase {
            Phase::Ready => front::opening(ink, letters, &self.world, &self.names),
            Phase::Rest(outcome) => front::closing(ink, letters, &self.world, outcome),
            Phase::Playing | Phase::Finished => {}
        }
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, _props: &Naming, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, &self.names, age);
        } else {
            screens::lost(ink, letters, &self.world, &self.names, age);
        }
    }

    fn draw_icon(ink: &mut Ink, letters: &Lettering, _props: &Naming) {
        screens::icon(ink, letters);
    }

    fn update_extra(props: &mut Naming, keys: &Keys, audio: &mut Audio) -> bool {
        props.update(keys, audio)
    }

    fn draw_extra(ink: &mut Ink, letters: &Lettering, props: &Naming, time: f32) {
        props.draw(ink, letters, time);
    }
}
