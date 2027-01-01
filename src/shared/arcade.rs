//! The shell around a game: its title, high scores, pause sheet and endings, and the way
//! between them. A game supplies its rules and pictures as an [`Act`].

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::math::{Rect, Vec2};

use super::audio::Audio;
use super::finish;
use super::ink::Ink;
use super::keys::{self, Keys};
use super::lettering::Lettering;
use super::options::Options;
use super::run::{self, Wish};
use super::scores::{self, Entry, Table};
use super::screens::{self, PAUSE, Sheets, Signature, Theme};
use super::skill::Choice;
use super::stage::STEP;

/// Longest game, in seconds, played at once to show an ending.
const LONGEST: f32 = 1_800.0;

/// One game's rules and pictures.
pub trait Act: Sized {
    /// Names the game's folder of assets, and the one that keeps its scores.
    const FOLDER: &'static str;
    /// The menu's word for starting.
    const START: &'static str = "PLAY";
    /// Other ways to start, listed under [`START`](Self::START). Each starts a game, after
    /// [`choose_mode`](Self::choose_mode) has been told which it is.
    const MODES: &'static [&'static str] = &[];
    /// Another item for the menu, which opens the game's own screen.
    const EXTRA: Option<&'static str> = None;
    const SKILLS: [&'static str; 5];
    /// Shown along the bottom of the title: a key and its job. Seven or eight fit.
    const KEYS: &'static [(&'static str, &'static str)];
    const THEME: Theme;
    /// Shown in an empty high-score table.
    const NOBODY: &'static str = "NOBODY YET";
    /// Whether the menus answer the mouse.
    const MOUSE: bool = false;
    /// Whether letters are part of play. Then only Escape pauses, and M does not mute.
    const TYPING: bool = false;
    /// A button during play that turns the sound off and on, for a game where M is a letter.
    const SPEAKER: Option<Rect> = None;

    /// Shapes cut once, and whatever is remembered between games.
    type Props;

    /// A game was asked for from the menu: one of [`MODES`](Self::MODES), or None for START.
    fn choose_mode(_props: &mut Self::Props, _mode: Option<usize>) {}

    /// Another name for `--screen`, which starts a game set up in its own way, for captures.
    /// Returns false if the name is not known.
    fn set_up(_props: &mut Self::Props, _name: &str) -> bool {
        false
    }

    /// `testing` is true when nothing of the player's may be read or saved.
    fn props(testing: bool) -> Self::Props;

    fn new(level: u8, seed: u64, props: &Self::Props) -> Self;

    /// Answers the player and runs `steps` steps of [`STEP`] seconds, with their sounds.
    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio);

    /// What a steady player would press now, for tests and captures.
    fn autopilot(&self) -> Keys;

    /// What to press to lose, for a picture of losing.
    fn give_up(&self) -> Keys;

    /// The game is about to stand still, for a game that follows something being held.
    fn paused(&mut self) {}

    /// True once the game is over and its last moments have been seen.
    fn is_finished(&self) -> bool;
    fn is_won(&self) -> bool;
    fn score(&self) -> u32;

    /// The tune for the end. None if the game has played one of its own, as for a draw.
    fn jingle(&self) -> Option<&'static str> {
        Some(if self.is_won() {
            "jingle_win"
        } else {
            "jingle_lose"
        })
    }

    /// Whether this game is played for a place in the high scores.
    fn is_scored(&self) -> bool {
        true
    }

    fn shake(&self) -> Vec2 {
        Vec2::ZERO
    }

    /// Draws the title's picture and the game's name. The menu goes at the lower left,
    /// from 54 to 418 across and 384 to 607 down, and the keys along the bottom from 616.
    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Self::Props, time: f32);

    /// Draws the scene, which shakes.
    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Self::Props);

    /// Draws the words and gauges, which hold still.
    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Self::Props);

    /// Draws the ending, won or lost, `age` seconds after it opened. The strip for signing
    /// covers everything below 616.
    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Self::Props, age: f32);

    /// Draws the desktop icon in the square 720 units wide in the middle of the picture.
    fn draw_icon(ink: &mut Ink, letters: &Lettering, props: &Self::Props);

    /// Works the extra screen. Returns false to leave it.
    fn update_extra(_props: &mut Self::Props, _keys: &Keys, _audio: &mut Audio) -> bool {
        false
    }

    fn draw_extra(_ink: &mut Ink, _letters: &Lettering, _props: &Self::Props, _time: f32) {}

    /// Whether the player left the extra screen by a button of its own, and wants no game.
    fn left_extra(_props: &Self::Props) -> bool {
        false
    }

    /// Whether the extra screen comes before a game, because something must be asked first.
    fn asks_first(_props: &Self::Props) -> bool {
        false
    }

    /// Another name for `--screen`, which shows a sheet of the game's pictures to whoever
    /// draws them. No menu leads to it.
    const SHEET: Option<&'static str> = None;

    fn draw_sheet(_ink: &mut Ink, _letters: &Lettering, _props: &Self::Props, _time: f32) {}
}

enum Screen {
    Title {
        item: usize,
    },
    Scores,
    Extra {
        /// Whether a game follows it.
        then_play: bool,
    },
    Play,
    Pause {
        item: usize,
    },
    End {
        signature: Option<Signature>,
        place: Option<usize>,
        age: f32,
    },
    Icon,
    Sheet,
}

pub struct Shell<A: Act> {
    screen: Screen,
    act: A,
    props: A::Props,
    letters: Lettering,
    audio: Audio,
    choice: Choice,
    seed: u64,
    autopilot: bool,
    table: Table,
    /// Where the table is kept. None while testing, so that a test never saves.
    file: Option<PathBuf>,
    time: f32,
    /// The menu's item that started the game, to go back to.
    began: usize,
    pointer: Vec2,
    muted: bool,
    full_screen: bool,
}

/// Opens a window and plays a game in it. `icon` is a PNG.
pub fn main<A: Act + 'static>(title: &str, icon: &[u8]) {
    run::run(
        title,
        A::FOLDER,
        icon,
        Options::from_env(),
        finish::plain,
        |options| {
            let sounds = super::assets_dir(A::FOLDER).join("audio");
            Shell::<A>::new(options, Audio::load(&sounds, options.mute))
        },
    );
}

impl<A: Act> Shell<A> {
    pub fn new(options: &Options, audio: Audio) -> Result<Self, String> {
        let folder = if options.is_test() {
            None
        } else {
            scores::data_folder(A::FOLDER)
        };
        Self::keeping_in(options, audio, folder.as_deref())
    }

    /// Keeps high scores and the skill level in `folder`. Without one, nothing is saved.
    fn keeping_in(options: &Options, audio: Audio, folder: Option<&Path>) -> Result<Self, String> {
        let testing = options.is_test();
        let file = folder.map(|folder| folder.join("scores.txt"));
        let choice = Choice::open(options.skill, folder);
        let props = A::props(testing);
        // A new set of games each time the program opens, except when testing.
        let seed = if testing {
            options.seed
        } else {
            options.seed.wrapping_add(clock())
        };

        let mut shell = Self {
            screen: Screen::Title { item: 0 },
            act: A::new(choice.level(), seed, &props),
            props,
            letters: Lettering::new(),
            audio,
            choice,
            seed,
            autopilot: options.autopilot,
            table: file.as_deref().map(Table::load).unwrap_or_default(),
            file,
            time: 0.0,
            began: 0,
            pointer: Vec2::ZERO,
            muted: false,
            full_screen: options.fullscreen,
        };

        let default = if options.autopilot { "play" } else { "title" };
        shell.screen = match options.screen.as_deref().unwrap_or(default) {
            "title" => Screen::Title { item: 0 },
            "scores" => Screen::Scores,
            "play" => Screen::Play,
            "pause" => Screen::Pause { item: 0 },
            "won" => shell.rehearse(A::autopilot),
            "lost" => shell.rehearse(A::give_up),
            "icon" => Screen::Icon,
            "extra" if Self::has_extra() => Screen::Extra {
                then_play: A::EXTRA.is_none(),
            },
            other if Some(other) == A::SHEET => Screen::Sheet,
            other if A::set_up(&mut shell.props, other) => {
                shell.start();
                Screen::Play
            }
            other => {
                return Err(format!(
                    "--screen {other}: choose from title, scores, play, pause, won, lost, icon{}{}",
                    if Self::has_extra() { ", extra" } else { "" },
                    A::SHEET.map(|name| format!(", {name}")).unwrap_or_default()
                ));
            }
        };
        Ok(shell)
    }

    /// Plays a game to its end at once, to have a real result to show.
    fn rehearse(&mut self, press: fn(&A) -> Keys) -> Screen {
        let mut silence = Audio::silent();
        let mut steps = 0.0;
        while !self.act.is_finished() && steps * STEP < LONGEST {
            let keys = press(&self.act);
            self.act.play(&keys, 1, &mut silence);
            steps += 1.0;
        }
        self.end_screen()
    }

    fn end_screen(&self) -> Screen {
        Screen::End {
            signature: (self.act.is_scored() && self.table.admits(self.act.score()))
                .then(Signature::default),
            place: None,
            age: 0.0,
        }
    }

    fn start(&mut self) {
        self.act = A::new(self.choice.level(), self.seed, &self.props);
        self.screen = Screen::Play;
    }

    /// The screen on show, by the name `--screen` uses.
    pub fn showing(&self) -> &'static str {
        match self.screen {
            Screen::Title { .. } => "title",
            Screen::Scores => "scores",
            Screen::Extra { .. } => "extra",
            Screen::Play => "play",
            Screen::Pause { .. } => "pause",
            Screen::End { .. } if self.act.is_won() => "won",
            Screen::End { .. } => "lost",
            Screen::Icon => "icon",
            Screen::Sheet => A::SHEET.unwrap_or_default(),
        }
    }

    pub fn props(&self) -> &A::Props {
        &self.props
    }

    pub fn act(&self) -> &A {
        &self.act
    }

    pub fn level(&self) -> u8 {
        self.choice.level()
    }

    /// Whether the game has a screen of its own, from the menu or on the way to a game.
    fn has_extra() -> bool {
        A::EXTRA.is_some() || !A::MODES.is_empty()
    }

    fn menu() -> Vec<&'static str> {
        let mut menu = vec![A::START];
        menu.extend(A::MODES);
        menu.push("SKILL");
        menu.extend(A::EXTRA);
        menu.extend(["HIGH SCORES", "QUIT"]);
        menu
    }

    /// Answers the player and runs the steps due this frame.
    pub fn answer(&mut self, keys: &Keys, steps: u32) -> Wish {
        let letters_play = A::TYPING && matches!(self.screen, Screen::Play);
        let signing = matches!(
            self.screen,
            Screen::End {
                signature: Some(_),
                ..
            }
        );
        let by_key =
            keys.mute && !letters_play && !signing && !matches!(self.screen, Screen::Extra { .. });
        let by_button = keys.click
            && matches!(self.screen, Screen::Play | Screen::Pause { .. })
            && A::SPEAKER.is_some_and(|place| place.contains(keys.pointer));
        if by_key || by_button {
            self.muted = !self.muted;
            self.audio.set_muted(self.muted);
        }
        if keys.full_screen {
            self.full_screen = !self.full_screen;
            return Wish::FullScreen(self.full_screen);
        }

        let dt = steps as f32 * STEP;
        self.time += dt;
        let pointed = A::MOUSE && (keys.pointer != self.pointer || keys.click);
        self.pointer = keys.pointer;

        match self.screen {
            Screen::Title { item } => return self.answer_title(keys, item, pointed),
            Screen::Scores => {
                if keys.confirm || keys.back || (A::MOUSE && keys.click) {
                    self.audio.play("ui_select", 0.6, 0.0, 1.0);
                    let item = Self::menu().len() - 2;
                    self.screen = Screen::Title { item };
                }
            }
            Screen::Extra { then_play } => {
                if !A::update_extra(&mut self.props, keys, &mut self.audio) {
                    if then_play && !keys.escape && !A::left_extra(&self.props) {
                        self.start();
                    } else {
                        self.screen = Screen::Title {
                            item: if then_play {
                                self.began
                            } else {
                                A::MODES.len() + 2
                            },
                        };
                    }
                }
            }
            Screen::Play => {
                if keys.escape || (keys.pause && !A::TYPING) {
                    self.audio.stop_loops();
                    self.audio.play("ui_select", 0.6, 0.0, 1.0);
                    self.act.paused();
                    self.screen = Screen::Pause { item: 0 };
                    return Wish::Nothing;
                }
                self.answer_play(keys, steps);
            }
            Screen::Pause { item } => self.answer_pause(keys, item, pointed),
            Screen::End { .. } => self.answer_end(keys, dt),
            Screen::Icon | Screen::Sheet => {}
        }
        Wish::Nothing
    }

    fn answer_title(&mut self, keys: &Keys, item: usize, pointed: bool) -> Wish {
        self.audio.play_music("music_title", 0.5);
        let menu = Self::menu();
        let under = if pointed {
            screens::menu_at(keys.pointer, menu.len())
        } else {
            None
        };

        let moved = i32::from(keys.down) - i32::from(keys.up);
        let next = under.unwrap_or((item as i32 + moved).rem_euclid(menu.len() as i32) as usize);
        if next != item {
            self.audio.play("ui_move", 0.7, 0.0, 1.0);
        }
        self.screen = Screen::Title { item: next };
        if keys.escape {
            return Wish::Quit;
        }

        let confirm = keys.confirm || (keys.click && under.is_some());
        if menu[next] == "SKILL" {
            if confirm || keys.left || keys.right {
                // Enter goes round and round; the arrows stop at the ends.
                let level = match self.choice.level() {
                    5 if confirm => 1,
                    level if confirm || keys.right => (level + 1).min(5),
                    level => level.saturating_sub(1).max(1),
                };
                self.choice.choose(level);
                self.audio.play("ui_move", 0.7, 0.0, 1.0);
            }
            return Wish::Nothing;
        }
        if !confirm {
            return Wish::Nothing;
        }

        self.audio.play("ui_select", 0.7, 0.0, 1.0);
        match menu[next] {
            "HIGH SCORES" => self.screen = Screen::Scores,
            "QUIT" => return Wish::Quit,
            name if Some(name) == A::EXTRA => self.screen = Screen::Extra { then_play: false },
            _ => {
                // Each game from the title is a different one.
                self.seed = self.seed.wrapping_add(1);
                self.began = next;
                A::choose_mode(&mut self.props, next.checked_sub(1));
                if A::asks_first(&self.props) {
                    self.screen = Screen::Extra { then_play: true };
                } else {
                    self.start();
                }
            }
        }
        Wish::Nothing
    }

    fn answer_play(&mut self, keys: &Keys, steps: u32) {
        self.audio.play_music("music_play", 0.4);
        if self.autopilot {
            for _ in 0..steps {
                let keys = self.act.autopilot();
                self.act.play(&keys, 1, &mut self.audio);
            }
        } else {
            self.act.play(keys, steps, &mut self.audio);
        }

        if self.act.is_finished() {
            self.audio.stop_loops();
            self.audio.stop_music();
            if let Some(jingle) = self.act.jingle() {
                self.audio.play(jingle, 0.8, 0.0, 1.0);
            }
            self.screen = self.end_screen();
        }
    }

    fn answer_pause(&mut self, keys: &Keys, item: usize, pointed: bool) {
        let under = if pointed {
            screens::pause_at(keys.pointer)
        } else {
            None
        };
        let moved = i32::from(keys.down) - i32::from(keys.up);
        let next = under.unwrap_or((item as i32 + moved).rem_euclid(PAUSE.len() as i32) as usize);
        if next != item {
            self.audio.play("ui_move", 0.7, 0.0, 1.0);
        }
        self.screen = Screen::Pause { item: next };

        let confirm = keys.confirm || (keys.click && under.is_some());
        if !confirm && !keys.pause {
            return;
        }
        self.audio.play("ui_select", 0.6, 0.0, 1.0);
        match next {
            1 if confirm => self.start(),
            2 if confirm => self.screen = Screen::Title { item: self.began },
            _ => self.screen = Screen::Play,
        }
    }

    fn answer_end(&mut self, keys: &Keys, dt: f32) {
        let Screen::End {
            signature,
            place,
            age,
        } = &mut self.screen
        else {
            return;
        };
        *age += dt;
        // A key still held from the game must not skip its ending.
        let ready = *age > 0.5;

        let Some(signed) = signature else {
            if ready && (keys.enter || keys.back || (A::MOUSE && keys.click)) {
                self.audio.play("ui_select", 0.6, 0.0, 1.0);
                // With no score to sign for, straight back to where the next can be chosen.
                self.screen = if !self.act.is_scored() && A::asks_first(&self.props) {
                    Screen::Extra { then_play: true }
                } else {
                    Screen::Title { item: self.began }
                };
            }
            return;
        };

        if signed.edit(keys.letter, keys.up, keys.down, keys.left, keys.right) {
            self.audio.play("ui_move", 0.7, 0.0, 1.0);
        }
        // Later than a key, so that the last click of the game does not sign for the player.
        let done = A::MOUSE && keys.click && *age > 1.0 && screens::DONE.contains(keys.pointer);
        if ready && (done || keys.enter && keys.letter.is_none()) {
            self.audio.play("ui_select", 0.7, 0.0, 1.0);
            *place = self.table.insert(Entry {
                name: signed.name(),
                score: self.act.score(),
                skill: self.choice.level(),
            });
            *signature = None;
            if let Some(file) = &self.file
                && let Err(error) = self.table.save(file)
            {
                eprintln!("the high scores were not saved: {error}");
            }
        }
    }

    fn sheets(&self) -> Sheets<'_> {
        Sheets {
            letters: &self.letters,
            theme: A::THEME,
        }
    }
}

fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

impl<A: Act> run::Show for Shell<A> {
    fn update(&mut self, pointer: Vec2, steps: u32) -> Wish {
        self.answer(&keys::read(pointer), steps)
    }

    fn shake(&self) -> Vec2 {
        match self.screen {
            Screen::Play => self.act.shake(),
            _ => Vec2::ZERO,
        }
    }

    fn draw_scene(&self, ink: &mut Ink) {
        let (letters, props) = (&self.letters, &self.props);
        match self.screen {
            Screen::Title { item } => {
                A::draw_title(ink, letters, props, self.time);
                let sheets = self.sheets();
                let menu = Self::menu();
                sheets.menu(ink, &menu, &A::SKILLS, self.time, item, self.choice.level());
                sheets.keys(ink, A::KEYS);
            }
            Screen::Scores => {
                A::draw_title(ink, letters, props, self.time);
                self.sheets().table(ink, &self.table, A::NOBODY);
                self.sheets().keys(ink, A::KEYS);
            }
            Screen::Extra { .. } => A::draw_extra(ink, letters, props, self.time),
            Screen::Play | Screen::Pause { .. } => self.act.draw_scene(ink, letters, props),
            Screen::End { age, .. } => self.act.draw_end(ink, letters, props, age),
            Screen::Icon => A::draw_icon(ink, letters, props),
            Screen::Sheet => A::draw_sheet(ink, letters, props, self.time),
        }
    }

    fn draw_front(&self, ink: &mut Ink) {
        match &self.screen {
            Screen::Play | Screen::Pause { .. } => {
                self.act.draw_front(ink, &self.letters, &self.props);
                if let Some(place) = A::SPEAKER {
                    let over = place.contains(self.pointer);
                    self.sheets().speaker(ink, place, self.muted, over);
                }
                if let Screen::Pause { item } = self.screen {
                    self.sheets().pause(ink, item);
                }
            }
            Screen::End { .. } if !self.act.is_scored() => self.sheets().leave(ink),
            Screen::End {
                signature, place, ..
            } => self
                .sheets()
                .sign(ink, signature.as_ref(), *place, self.time),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::WHITE;

    /// Scores a point each step, and ends after ten. With `MORE` it can also be started as a
    /// lesson, which asks something first, or by two players. Neither is for a score.
    struct Game<const MORE: bool> {
        count: u32,
        mode: Option<usize>,
    }

    type Counter = Game<false>;

    impl<const MORE: bool> Act for Game<MORE> {
        const FOLDER: &'static str = "no-such-game";
        const SKILLS: [&'static str; 5] = ["A", "B", "C", "D", "E"];
        const KEYS: &'static [(&'static str, &'static str)] = &[];
        const THEME: Theme = Theme {
            ink: WHITE,
            paper: WHITE,
            shade: WHITE,
            accent: WHITE,
            lit: WHITE,
            bright: WHITE,
        };
        const MODES: &'static [&'static str] = if MORE { &["LEARN", "TWO"] } else { &[] };
        const TYPING: bool = MORE;
        const SPEAKER: Option<Rect> = if MORE {
            Some(Rect::new(10.0, 10.0, 20.0, 20.0))
        } else {
            None
        };
        type Props = Option<usize>;

        fn props(_: bool) -> Option<usize> {
            None
        }
        fn choose_mode(props: &mut Option<usize>, mode: Option<usize>) {
            *props = mode;
        }
        fn set_up(props: &mut Option<usize>, name: &str) -> bool {
            *props = Some(1);
            MORE && name == "two"
        }
        fn asks_first(props: &Option<usize>) -> bool {
            *props == Some(0)
        }
        fn update_extra(_: &mut Option<usize>, keys: &Keys, _: &mut Audio) -> bool {
            !keys.confirm && !keys.escape
        }
        fn is_scored(&self) -> bool {
            self.mode.is_none()
        }
        fn new(_: u8, _: u64, mode: &Option<usize>) -> Self {
            Self {
                count: 0,
                mode: *mode,
            }
        }
        fn play(&mut self, _: &Keys, steps: u32, _: &mut Audio) {
            self.count += steps;
        }
        fn autopilot(&self) -> Keys {
            Keys::default()
        }
        fn give_up(&self) -> Keys {
            Keys::default()
        }
        fn is_finished(&self) -> bool {
            self.count >= 10
        }
        fn is_won(&self) -> bool {
            true
        }
        fn score(&self) -> u32 {
            self.count
        }
        fn draw_title(_: &mut Ink, _: &Lettering, _: &Option<usize>, _: f32) {}
        fn draw_scene(&self, _: &mut Ink, _: &Lettering, _: &Option<usize>) {}
        fn draw_front(&self, _: &mut Ink, _: &Lettering, _: &Option<usize>) {}
        fn draw_end(&self, _: &mut Ink, _: &Lettering, _: &Option<usize>, _: f32) {}
        fn draw_icon(_: &mut Ink, _: &Lettering, _: &Option<usize>) {}
    }

    const NONE: Keys = Keys {
        way: None,
        fresh: false,
        across: 0.0,
        upward: 0.0,
        fire: false,
        second: false,
        up: false,
        down: false,
        left: false,
        right: false,
        space: false,
        confirm: false,
        enter: false,
        back: false,
        escape: false,
        backspace: false,
        pause: false,
        mute: false,
        full_screen: false,
        letter: None,
        digit: None,
        text: [None; 4],
        pointer: Vec2::ZERO,
        click: false,
        button: false,
    };
    const ENTER: Keys = Keys {
        confirm: true,
        enter: true,
        ..NONE
    };

    fn shell<A: Act>(screen: &str) -> Shell<A> {
        let options = Options {
            screen: Some(screen.to_owned()),
            ..Options::default()
        };
        Shell::new(&options, Audio::silent()).unwrap()
    }

    #[test]
    fn a_game_runs_from_the_title_to_a_signed_score_and_back() {
        let mut shell = shell::<Counter>("title");
        shell.answer(&ENTER, 1);
        assert_eq!(shell.showing(), "play");

        shell.answer(&NONE, 10);
        assert_eq!(shell.showing(), "won");

        // Too soon: Enter may still be held from the game.
        shell.answer(&ENTER, 1);
        assert!(shell.table.entries.is_empty());
        shell.answer(&NONE, 40);
        let typed = Keys {
            letter: Some(b'Z'),
            ..NONE
        };
        shell.answer(&typed, 1);
        shell.answer(&ENTER, 1);
        assert_eq!(shell.table.entries[0].name, "ZAA");
        shell.answer(&ENTER, 1);
        assert_eq!(shell.showing(), "title");
    }

    #[test]
    fn a_paused_game_stands_still() {
        let mut shell = shell::<Counter>("play");
        let pause = Keys {
            pause: true,
            ..NONE
        };
        shell.answer(&NONE, 3);
        shell.answer(&pause, 1);
        shell.answer(&NONE, 5);
        assert_eq!((shell.showing(), shell.act().score()), ("pause", 3));
        shell.answer(&pause, 1);
        assert_eq!(shell.showing(), "play");
    }

    #[test]
    fn the_skill_chosen_is_there_the_next_time() {
        let folder = std::env::temp_dir().join(format!("arcade-skill-{}", std::process::id()));
        let open = |skill| {
            let options = Options {
                skill,
                ..Options::default()
            };
            Shell::<Counter>::keeping_in(&options, Audio::silent(), Some(&folder)).unwrap()
        };
        let mut shell = open(None);
        assert_eq!(shell.level(), 1);
        let down = Keys { down: true, ..NONE };
        let right = Keys {
            right: true,
            ..NONE
        };
        shell.answer(&down, 1);
        shell.answer(&right, 1);
        shell.answer(&right, 1);

        let (next, asked) = (open(None).level(), open(Some(5)).level());
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((next, asked), (3, 5));
    }

    #[test]
    fn an_unknown_screen_is_refused() {
        let options = Options {
            screen: Some("extra".into()),
            ..Options::default()
        };
        assert!(Shell::<Counter>::new(&options, Audio::silent()).is_err());
    }

    const DOWN: Keys = Keys { down: true, ..NONE };
    const ESCAPE: Keys = Keys {
        escape: true,
        ..NONE
    };

    #[test]
    fn a_game_with_no_score_is_not_signed_for_and_goes_back_to_its_own_item() {
        let mut shell = shell::<Game<true>>("title");
        shell.answer(&DOWN, 1);
        shell.answer(&DOWN, 1);
        shell.answer(&ENTER, 1);
        assert_eq!((shell.showing(), shell.act().mode), ("play", Some(1)));

        shell.answer(&NONE, 50);
        assert!(matches!(
            shell.screen,
            Screen::End {
                signature: None,
                ..
            }
        ));
        shell.answer(&NONE, 50);
        shell.answer(&ENTER, 1);
        assert!(matches!(shell.screen, Screen::Title { item: 2 }));
        assert!(shell.table.entries.is_empty());
    }

    #[test]
    fn a_lesson_asks_which_before_it_and_again_after_it() {
        let mut shell = shell::<Game<true>>("title");
        shell.answer(&DOWN, 1);
        shell.answer(&ENTER, 1);
        assert_eq!(shell.showing(), "extra");
        shell.answer(&ENTER, 1);
        assert_eq!((shell.showing(), shell.act().mode), ("play", Some(0)));

        shell.answer(&NONE, 50);
        shell.answer(&NONE, 50);
        shell.answer(&ENTER, 1);
        assert_eq!(shell.showing(), "extra");
        shell.answer(&ESCAPE, 1);
        assert!(matches!(shell.screen, Screen::Title { item: 1 }));
    }

    #[test]
    fn a_game_that_is_typed_is_muted_by_its_button_and_not_by_m() {
        let mut shell = shell::<Game<true>>("play");
        let click = |x: f32| Keys {
            click: true,
            pointer: Vec2::splat(x),
            ..NONE
        };
        shell.answer(&Keys { mute: true, ..NONE }, 1);
        assert!(!shell.muted);
        shell.answer(&click(50.0), 1);
        assert!(!shell.muted);
        shell.answer(&click(20.0), 1);
        assert!(shell.muted);
        shell.answer(&click(20.0), 1);
        assert!(!shell.muted);
    }

    #[test]
    fn an_ordinary_game_after_another_kind_is_scored_again() {
        let mut shell = shell::<Game<true>>("two");
        assert_eq!((shell.showing(), shell.act().mode), ("play", Some(1)));
        shell.screen = Screen::Title { item: 0 };
        shell.answer(&ENTER, 1);
        assert!(shell.act().is_scored());
    }
}
