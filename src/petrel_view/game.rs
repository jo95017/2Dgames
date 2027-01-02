//! The running game: which screen is showing, the camera, and what moves between the
//! rules, the pictures and the sound.

use std::path::{Path, PathBuf};

use macroquad::math::{Vec2, vec2};

use super::controls::{self, Keys};
use super::effects::Effects;
use super::instruments::{self, Panel};
use super::machines::{self, Machines};
use super::palette::Palette;
use super::petrel::{Petrel, Pose};
use super::screens::{Kit, MENU};
use super::sound::Sound;
use super::{LOWEST, SCENE, View, backdrop, landscape};
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::Lettering;
use crate::shared::options::Options;
use crate::shared::random::{hash, noise};
use crate::shared::run;
pub use crate::shared::run::Wish;
use crate::shared::scores::{self, Entry, Table};
use crate::shared::screens::Signature;
use crate::shared::skill::Choice;
use crate::shared::stage::STEP;
use crate::storm_petrel::aircraft::{CEILING, Damage, Flight, TOP_SPEED};
use crate::storm_petrel::course::FINISH;
use crate::storm_petrel::{Blast, Event, Input, Phase, World};

pub const SCREENS: &str = "title, scores, mission, pause, debrief, gameover";

/// Seconds from the end of a mission to its debrief.
const LINGER: f32 = 2.6;

enum Screen {
    Title {
        item: usize,
        scores: bool,
    },
    Mission {
        paused: Option<usize>,
    },
    End {
        signature: Option<Signature>,
        place: Option<usize>,
        age: f32,
    },
}

pub struct Game {
    screen: Screen,
    world: World,
    choice: Choice,
    seed: u64,
    autopilot: bool,

    table: Table,
    /// Where the table is kept. None while testing, so that a test never saves.
    file: Option<PathBuf>,

    effects: Effects,
    letters: Lettering,
    petrel: Petrel,
    machines: Machines,

    /// Triggers tapped since the last step.
    tapped: Input,
    corner: Vec2,
    /// How far across the picture the aircraft sits.
    lead: f32,
    shake: f32,
    /// Steps for which the action holds still after a heavy blow.
    held: u32,
    time: f32,
    caption: f32,
    hit: f32,
    ended: f32,
    muted: bool,
    full_screen: bool,
}

/// The game with its sound, as the window runs it.
pub struct Show {
    pub game: Game,
    pub sound: Sound,
}

impl run::Show for Show {
    fn update(&mut self, _pointer: Vec2, steps: u32) -> Wish {
        self.game.update(&controls::read(), steps, &mut self.sound)
    }

    fn shake(&self) -> Vec2 {
        self.game.shake()
    }

    fn draw_scene(&self, ink: &mut Ink) {
        self.game.draw_scene(ink);
    }

    fn draw_front(&self, ink: &mut Ink) {
        self.game.draw_front(ink);
    }
}

impl Game {
    pub fn new(options: &Options) -> Result<Self, String> {
        let folder = scores::data_folder("storm-petrel");
        if !options.is_test() {
            return Self::keeping_in(options, folder.as_deref());
        }
        // The real scores can be looked at, and are never changed.
        let mut game = Self::keeping_in(options, None)?;
        if let Some(folder) = folder {
            game.table = Table::load(&folder.join("scores.txt"));
        }
        Ok(game)
    }

    /// Keeps high scores and the skill level in `folder`. Without one, nothing is saved.
    pub fn keeping_in(options: &Options, folder: Option<&Path>) -> Result<Self, String> {
        let file = folder.map(|folder| folder.join("scores.txt"));
        let choice = Choice::open(options.skill, folder);

        let mut game = Self {
            screen: Screen::Title {
                item: 0,
                scores: false,
            },
            world: World::new(choice.level(), options.seed),
            choice,
            seed: options.seed,
            autopilot: options.autopilot,
            table: file.as_deref().map(Table::load).unwrap_or_default(),
            file,
            effects: Effects::new(),
            letters: Lettering::new(),
            petrel: Petrel::new(),
            machines: Machines::new(),
            tapped: Input::default(),
            corner: Vec2::ZERO,
            lead: 0.0,
            shake: 0.0,
            held: 0,
            time: 0.0,
            caption: 0.0,
            hit: 10.0,
            ended: 0.0,
            muted: false,
            full_screen: options.fullscreen,
        };
        game.start_mission();
        game.open(options)?;
        Ok(game)
    }

    /// Opens the screen asked for on the command line.
    fn open(&mut self, options: &Options) -> Result<(), String> {
        let default = if options.autopilot {
            "mission"
        } else {
            "title"
        };

        self.screen = match options.screen.as_deref().unwrap_or(default) {
            "title" => Screen::Title {
                item: 0,
                scores: false,
            },
            "scores" => Screen::Title {
                item: 2,
                scores: true,
            },
            "mission" => Screen::Mission { paused: None },
            "pause" => Screen::Mission { paused: Some(0) },
            "debrief" => {
                self.rehearse(|world| world.autopilot());
                self.end_screen()
            }
            "gameover" => {
                self.rehearse(|world| Input {
                    // Flies for a while, then throws every aircraft away.
                    eject: world.progress() > 0.5,
                    ..world.autopilot()
                });
                self.end_screen()
            }
            other => return Err(format!("--screen {other}: choose from {SCREENS}")),
        };
        Ok(())
    }

    /// Plays a game to its end at once, to have a real result to show.
    fn rehearse(&mut self, fly: impl Fn(&World) -> Input) {
        while !self.world.is_finished() && self.world.time < 900.0 {
            let input = fly(&self.world);
            self.world.step(&input, STEP);
            self.world.take_events();
        }
    }

    fn start_mission(&mut self) {
        self.world = World::new(self.choice.level(), self.seed);
        self.effects = Effects::new();
        self.screen = Screen::Mission { paused: None };
        self.caption = 0.0;
        self.hit = 10.0;
        self.ended = 0.0;
        self.held = 0;
        self.shake = 0.0;
        self.snap_camera();
    }

    fn end_screen(&self) -> Screen {
        let signature = self.table.admits(self.world.score).then(Signature::default);
        Screen::End {
            signature,
            place: None,
            age: 0.0,
        }
    }

    /// The screen on show, by the name `--screen` uses.
    pub fn showing(&self) -> &'static str {
        match &self.screen {
            Screen::Title { scores: true, .. } => "scores",
            Screen::Title { .. } => "title",
            Screen::Mission { paused: Some(_) } => "pause",
            Screen::Mission { paused: None } => "mission",
            Screen::End { .. } if self.world.phase == Phase::Over => "gameover",
            Screen::End { .. } => "debrief",
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn scores(&self) -> &Table {
        &self.table
    }

    // --- one frame ---------------------------------------------------------------

    /// Answers the keyboard and runs the steps due this frame.
    pub fn update(&mut self, keys: &Keys, steps: u32, sound: &mut Sound) -> Wish {
        // An M typed in a name is only a letter.
        let signing = matches!(
            self.screen,
            Screen::End {
                signature: Some(_),
                ..
            }
        );
        if keys.mute && !signing {
            self.muted = !self.muted;
            sound.audio.set_muted(self.muted);
        }
        if keys.full_screen {
            self.full_screen = !self.full_screen;
            return Wish::FullScreen(self.full_screen);
        }

        let dt = steps as f32 * STEP;
        self.time += dt;

        match self.screen {
            Screen::Title { .. } => return self.update_title(keys, sound),
            Screen::Mission { paused: Some(item) } => self.update_pause(keys, item, sound),
            Screen::Mission { paused: None } => self.update_mission(keys, steps, sound),
            Screen::End { .. } => self.update_end(keys, dt, sound),
        }
        Wish::Nothing
    }

    fn update_title(&mut self, keys: &Keys, sound: &mut Sound) -> Wish {
        sound.audio.play_music("music_title", 0.55);
        let Screen::Title { item, scores } = &mut self.screen else {
            return Wish::Nothing;
        };

        if *scores {
            if keys.confirm || keys.back {
                *scores = false;
                sound.play("ui_select", 0.6);
            }
            return Wish::Nothing;
        }

        let moved = i32::from(keys.down) - i32::from(keys.up);
        if moved != 0 {
            *item = (*item as i32 + moved).rem_euclid(MENU.len() as i32) as usize;
            sound.play("ui_move", 0.7);
        }

        if MENU[*item] == "SKILL" {
            let up = keys.right || keys.confirm;
            if up || keys.left {
                // Enter goes round and round; the arrows stop at the ends.
                let level = match self.choice.level() {
                    5 if keys.confirm => 1,
                    level if up => (level + 1).min(5),
                    level => level.saturating_sub(1).max(1),
                };
                self.choice.choose(level);
                sound.play("ui_move", 0.7);
            }
            return Wish::Nothing;
        }
        if !keys.confirm {
            return Wish::Nothing;
        }

        sound.play("ui_select", 0.7);
        match MENU[*item] {
            "FLY" => {
                // Each game from the title has a different landscape.
                self.seed = self.seed.wrapping_add(1);
                self.start_mission();
            }
            "HIGH SCORES" => *scores = true,
            _ => return Wish::Quit,
        }
        Wish::Nothing
    }

    fn update_pause(&mut self, keys: &Keys, item: usize, sound: &mut Sound) {
        sound.hush();

        let moved = i32::from(keys.down) - i32::from(keys.up);
        let item = (item as i32 + moved).rem_euclid(3) as usize;
        if moved != 0 {
            sound.play("ui_move", 0.7);
        }
        self.screen = Screen::Mission { paused: Some(item) };

        if keys.pause || (keys.confirm && item == 0) {
            self.screen = Screen::Mission { paused: None };
            // The key that chose "carry on" must not also fire the cannon.
            self.tapped = Input::default();
        } else if keys.confirm && item == 1 {
            self.start_mission();
        } else if keys.confirm {
            self.screen = Screen::Title {
                item: 0,
                scores: false,
            };
        }
        if keys.confirm || keys.pause {
            sound.play("ui_select", 0.6);
        }
    }

    fn update_mission(&mut self, keys: &Keys, steps: u32, sound: &mut Sound) {
        if keys.pause {
            self.screen = Screen::Mission { paused: Some(0) };
            sound.play("ui_select", 0.6);
            return;
        }
        if self.world.is_finished() {
            sound.audio.stop_music();
        } else {
            sound.audio.play_music("music_mission", 0.42);
        }

        self.tapped.cannon |= keys.flying.cannon;
        self.tapped.bomb |= keys.flying.bomb;

        for _ in 0..steps {
            if self.held > 0 {
                self.held -= 1;
                continue;
            }

            let input = if self.autopilot {
                self.world.autopilot()
            } else {
                // A held key goes on; a tap that is already over counts for one step.
                Input {
                    cannon: self.tapped.cannon || keys.flying.cannon,
                    bomb: self.tapped.bomb || keys.flying.bomb,
                    ..keys.flying
                }
            };
            self.tapped = Input::default();
            self.step(&input, sound);
        }
        sound.follow(&self.world, steps as f32 * STEP);

        if self.world.is_finished() {
            self.ended += steps as f32 * STEP;
            if self.ended > LINGER {
                sound.hush();
                self.screen = self.end_screen();
            }
        }
    }

    fn step(&mut self, input: &Input, sound: &mut Sound) {
        self.world.step(input, STEP);
        self.caption += STEP;
        self.hit += STEP;
        self.shake = (self.shake - 1.9 * STEP).max(0.0);

        for event in self.world.take_events() {
            let view = self.view();
            sound.react(&event, &self.world, &view);
            self.effects.react(&event, &self.world);
            self.feel(&event);
        }
        self.effects.step(&self.world, STEP);
        self.follow();
    }

    /// Shakes the picture and holds the action for a moment, for heavy blows only.
    fn feel(&mut self, event: &Event) {
        let near = |at: Vec2| self.view().shows(at, 100.0);
        let (shake, held) = match *event {
            Event::Explosion {
                at,
                size: Blast::Large,
            } if near(at) => (0.75, 6),
            Event::Explosion {
                at,
                size: Blast::Medium,
            } if near(at) => (0.22, 2),
            Event::PlayerHit { damage } => (0.3 + damage * 0.014, 3),
            Event::Scraped { .. } => (0.35, 0),
            Event::Touchdown { gentle: false } => (0.45, 2),
            Event::SonicBoom => (0.3, 0),
            _ => (0.0, 0),
        };
        self.shake = self.shake.max(shake).min(1.0);
        self.held = self.held.max(held);

        match event {
            Event::StageEntered(_) | Event::Lifted => self.caption = 0.0,
            Event::PlayerHit { .. } => self.hit = 0.0,
            Event::Relaunched => {
                self.caption = 0.0;
                self.snap_camera();
            }
            _ => {}
        }
    }

    fn update_end(&mut self, keys: &Keys, dt: f32, sound: &mut Sound) {
        let Screen::End {
            signature,
            place,
            age,
        } = &mut self.screen
        else {
            return;
        };
        *age += dt;

        let Some(signed) = signature else {
            if (keys.enter || keys.back) && *age > 0.5 {
                sound.play("ui_select", 0.6);
                self.screen = Screen::Title {
                    item: 0,
                    scores: false,
                };
            }
            return;
        };

        if signed.edit(keys.letter, keys.up, keys.down, keys.left, keys.right) {
            sound.play("ui_move", 0.7);
        }
        if keys.letter.is_some() {
            return;
        }

        if keys.enter && *age > 0.5 {
            sound.play("ui_select", 0.7);
            *place = self.table.insert(Entry {
                name: signed.name(),
                score: self.world.score,
                skill: self.world.skill.level,
            });
            *signature = None;
            if let Some(file) = &self.file
                && let Err(error) = self.table.save(file)
            {
                eprintln!("the high scores were not saved: {error}");
            }
        }
    }

    // --- the camera ------------------------------------------------------------------

    fn view(&self) -> View {
        View {
            corner: self.corner,
        }
    }

    /// Where the camera would like to be: further ahead the faster the aircraft goes.
    fn wanted_camera(&self) -> (f32, f32) {
        let craft = &self.world.aircraft;
        let speed = (craft.vel.x / TOP_SPEED).clamp(0.0, 1.0);
        let mut lead = 480.0 - 190.0 * speed;
        if self.world.ship.home && self.world.over_deck() {
            lead = 600.0;
        }

        let rise = craft.vel.y * 0.22;
        let height = (craft.pos.y + rise - 300.0).clamp(LOWEST, CEILING - SCENE + 70.0);
        (lead, height)
    }

    fn snap_camera(&mut self) {
        let (lead, height) = self.wanted_camera();
        self.lead = lead;
        self.corner = vec2(self.world.aircraft.pos.x - lead, height);
    }

    fn follow(&mut self) {
        // While one aircraft is lost the camera drifts to a stop where it was.
        if let Phase::Lost { left, .. } = self.world.phase {
            self.corner.x += 200.0 * (left - 1.6).max(0.0) * STEP;
            return;
        }

        let (lead, height) = self.wanted_camera();
        self.lead += (lead - self.lead) * 1.5 * STEP;
        self.corner.x = self.world.aircraft.pos.x - self.lead;
        self.corner.y += (height - self.corner.y) * 4.0 * STEP;
    }

    // --- drawing -----------------------------------------------------------------------

    /// How far to move the whole picture for a shake.
    pub fn shake(&self) -> Vec2 {
        if !matches!(self.screen, Screen::Mission { paused: None }) {
            return Vec2::ZERO;
        }
        let size = self.shake * self.shake * 13.0;
        vec2(noise(800, self.time * 31.0), noise(801, self.time * 31.0)) * size
    }

    /// Draws the scene, which shakes.
    pub fn draw_scene(&self, ink: &mut Ink) {
        let kit = self.kit();
        match &self.screen {
            Screen::Title { item, scores } => {
                let table = scores.then_some(&self.table);
                kit.title(ink, self.time, *item, self.choice.level(), table);
            }
            Screen::Mission { .. } => self.draw_mission(ink),
            Screen::End { age, .. } => {
                if self.world.phase == Phase::Over {
                    kit.game_over(ink, &self.world, *age);
                } else {
                    kit.debrief(ink, &self.world, *age);
                }
            }
        }
    }

    /// Draws the words and instruments, which hold still.
    pub fn draw_front(&self, ink: &mut Ink) {
        match &self.screen {
            Screen::Title { .. } => {}
            Screen::Mission { paused } => {
                let panel = Panel {
                    letters: &self.letters,
                    petrel: &self.petrel,
                    world: &self.world,
                    best: self.table.best(),
                    caption: self.caption,
                    hit: self.hit,
                };
                panel.draw_messages(ink, &self.view());
                panel.draw(ink);
                if let Some(item) = paused {
                    self.kit().sheets().pause(ink, *item);
                }
            }
            Screen::End {
                signature, place, ..
            } => self
                .kit()
                .sheets()
                .sign(ink, signature.as_ref(), *place, self.time),
        }
        instruments::frame(ink);
    }

    fn kit(&self) -> Kit<'_> {
        Kit {
            letters: &self.letters,
            petrel: &self.petrel,
            machines: &self.machines,
        }
    }

    fn draw_mission(&self, ink: &mut Ink) {
        let world = &self.world;
        let view = self.view();
        let palette = Palette::at(view.x(500.0).min(FINISH));
        let time = world.time;

        // Lightning strikes about every five seconds, and flickers as it fades.
        let strike = (time / 5.3).floor();
        let since = time - strike * 5.3 - 3.0 * hash(600, strike as i64);
        let stormy = palette.rain > 0.6 && (0.0..0.4).contains(&since);
        let flash = if stormy {
            (1.0 - since / 0.4)
                * if (since * 30.0) as i32 % 3 == 1 {
                    0.4
                } else {
                    1.0
                }
        } else {
            0.0
        };

        backdrop::draw(ink, &view, &palette, time, flash);
        if stormy && since < 0.22 {
            backdrop::lightning(ink, &view, strike as i64, 1.0 - since / 0.3);
        }

        self.effects.draw_behind(ink, &view, &palette);
        landscape::plants(ink, &view, &palette, &world.course);
        self.machines
            .draw_ship(ink, &view, &world.ship, time, &palette);
        self.machines.draw_enemies(ink, &view, &palette, world);
        landscape::draw(ink, &view, &palette, &world.course, time);

        self.draw_flying_things(ink, &view);
        self.draw_petrel(ink, &view);
        if let Some(pilot) = world.parachute {
            draw_parachute(ink, view.place(pilot), time);
        }
        self.effects.draw(ink, &view, &palette);
        self.effects.draw_popups(ink, &self.letters, &view);
        backdrop::weather(ink, &view, &palette, time, world.aircraft.vel.x);
    }

    fn draw_flying_things(&self, ink: &mut Ink, view: &View) {
        let world = &self.world;
        for bomb in &world.bombs {
            machines::draw_bomb(ink, view, bomb);
        }
        for missile in &world.missiles {
            machines::draw_missile(ink, view, missile, world.time);
        }
        for shot in &world.shots {
            machines::draw_shot(ink, view, shot, world.time);
        }
    }

    fn draw_petrel(&self, ink: &mut Ink, view: &View) {
        let world = &self.world;
        if matches!(world.phase, Phase::Lost { .. } | Phase::Over) {
            return;
        }

        let craft = &world.aircraft;
        // It blinks while nothing can hurt it.
        if craft.shielded > 0.0 && (world.time * 11.0).fract() < 0.35 {
            return;
        }

        let low = 1.0 - ((world.height() - 45.0) / 70.0).clamp(0.0, 1.0);
        let slow = 1.0 - ((craft.vel.x - 130.0) / 80.0).clamp(0.0, 1.0);
        let running = craft.fuel > 0.0 && craft.flight == Flight::Flying;
        let pose = Pose {
            pitch: craft.pitch,
            roll: craft.roll,
            hover: craft.hover(),
            thrust: if running {
                0.2 + 0.8 * craft.throttle
            } else {
                0.0
            },
            wheels: low * slow,
            scorched: craft.damage() >= Damage::Critical,
        };
        self.effects.draw_cone(ink, view, world);
        self.petrel
            .draw(ink, view.place(craft.pos), 1.0, &pose, world.time);
    }
}

fn draw_parachute(ink: &mut Ink, at: Vec2, time: f32) {
    use super::palette::{INK, PAPER, RUST};

    let sway = vec2((time * 1.6).sin() * 5.0, 0.0);
    let canopy = at - vec2(0.0, 44.0) + sway;
    for x in [-24.0, -8.0, 8.0, 24.0] {
        ink.line(canopy + vec2(x, 0.0), at, 1.4, fade(INK, 0.8));
    }
    ink.disc_above(canopy, vec2(31.0, 24.0), canopy.y, INK);
    ink.disc_above(canopy, vec2(28.0, 21.0), canopy.y, PAPER);
    ink.disc_above(canopy, vec2(11.0, 21.0), canopy.y, RUST);
    ink.circle(at, 5.0, INK);
    ink.rect(at.x - 3.5, at.y, 7.0, 11.0, INK);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::audio::Audio;

    #[test]
    fn typing_an_m_mutes_except_while_signing() {
        let mut sound = Sound::new(Audio::silent());
        let typed = Keys {
            mute: true,
            letter: Some(b'M'),
            ..Keys::default()
        };
        let mut after = |screen: &str| {
            let options = Options {
                screen: Some(screen.into()),
                ..Options::default()
            };
            let mut game = Game::new(&options).unwrap();
            game.table = Table::default();
            game.screen = match game.screen {
                Screen::End { .. } => game.end_screen(),
                other => other,
            };
            game.update(&typed, 1, &mut sound);
            let signed = match &game.screen {
                Screen::End { signature, .. } => signature.map(|s| s.name()),
                _ => None,
            };
            (game.muted, signed)
        };

        assert_eq!(after("debrief"), (false, Some("MAA".to_owned())));
        assert_eq!(after("mission"), (true, None));
    }
}
