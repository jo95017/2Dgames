//! Gem Drop's screens, worked with the keys and mouse a player uses. No window is needed.

use macroquad::math::{Vec2, vec2};
use retro2d::gem_drop::board::{Cell, Swap};
use retro2d::gem_drop::{Phase, World};
use retro2d::gem_drop_view::GemDrop;
use retro2d::shared::arcade::Shell;
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

/// The board as it is drawn: its corner, and the width of a square.
const CORNER: Vec2 = Vec2::new(328.0, 48.0);
const SQUARE: f32 = 78.0;

struct Player(Shell<GemDrop>);

impl Player {
    fn on(screen: &str, skill: u8) -> Self {
        let options = Options {
            screen: Some(screen.into()),
            skill: Some(skill),
            ..Options::default()
        };
        Self(Shell::new(&options, Audio::silent()).unwrap())
    }

    /// A game whose first gems have landed.
    fn ready() -> Self {
        let mut player = Self::on("play", 1);
        while player.world().phase != Phase::Ready {
            player.wait(1);
        }
        player
    }

    fn world(&self) -> &World {
        self.0.act().world()
    }

    fn give(&mut self, keys: Keys, steps: u32) {
        self.0.answer(&keys, steps);
    }

    fn wait(&mut self, steps: u32) {
        for _ in 0..steps {
            self.give(Keys::default(), 1);
        }
    }

    /// A swap that clears something.
    fn a_move(&self) -> Swap {
        self.world().board.moves(self.world().skill.need)[0]
    }
}

fn place(cell: Cell) -> Vec2 {
    CORNER + (vec2(cell.col as f32, cell.row as f32) + 0.5) * SQUARE
}

fn click(cell: Cell) -> Keys {
    Keys {
        pointer: place(cell),
        click: true,
        button: true,
        ..Keys::default()
    }
}

fn hold(cell: Cell) -> Keys {
    Keys {
        pointer: place(cell),
        button: true,
        ..Keys::default()
    }
}

fn right() -> Keys {
    Keys {
        right: true,
        across: 1.0,
        ..Keys::default()
    }
}

fn space() -> Keys {
    Keys {
        space: true,
        confirm: true,
        fire: true,
        ..Keys::default()
    }
}

#[test]
fn a_tap_between_steps_is_kept_and_acts_once() {
    let mut player = Player::ready();
    let start = player.world().hand.cursor;

    // No step was due when the key went down.
    player.give(right(), 0);
    assert_eq!(player.world().hand.cursor, start);
    player.wait(1);
    assert_eq!(player.world().hand.cursor.col, start.col + 1);

    // Two were due this time.
    player.give(right(), 2);
    assert_eq!(player.world().hand.cursor.col, start.col + 2);
    player.wait(1);

    // Space picks up, and would put down again if it acted twice.
    player.give(space(), 2);
    assert!(player.world().hand.picked.is_some());
}

#[test]
fn a_click_between_steps_is_kept_and_acts_once() {
    let mut player = Player::ready();
    let Swap { from, to } = player.a_move();
    let moves = player.world().moves;
    player.give(click(from), 0);
    player.give(Keys::default(), 2);
    assert_eq!(player.world().hand.picked, Some(from));
    player.give(click(to), 2);
    assert_eq!(player.world().moves, moves - 1);
}

#[test]
fn a_gem_is_dragged_with_the_mouse() {
    let mut player = Player::ready();
    let Swap { from, to } = player.a_move();
    let moves = player.world().moves;
    player.give(click(from), 1);
    player.give(hold(to), 1);
    assert_eq!(player.world().moves, moves - 1);
}

#[test]
fn a_mouse_that_only_moves_leaves_the_cursor_alone() {
    let mut player = Player::ready();
    player.give(right(), 1);
    let cursor = player.world().hand.cursor;
    let drift = Keys {
        pointer: place(Cell { col: 0, row: 7 }),
        ..Keys::default()
    };
    player.give(drift, 1);
    assert_eq!(player.world().hand.cursor, cursor);
    assert!(player.world().hand.by_keys);
}

#[test]
fn a_held_arrow_runs_on_but_never_swaps_by_itself() {
    let mut player = Player::ready();
    let start = player.world().hand.cursor;
    for _ in 0..36 {
        player.give(right(), 1);
        // Only the first of these is a press: afterwards the key is just held.
        player.give(
            Keys {
                right: false,
                ..right()
            },
            1,
        );
    }
    assert!(player.world().hand.cursor.col > start.col + 1);

    let mut player = Player::ready();
    player.give(space(), 1);
    let held = Keys {
        across: 1.0,
        ..Keys::default()
    };
    player.give(held, 1);
    assert_eq!(player.world().hand.picked, None, "D did not swap");
    let moves = player.world().moves;
    for _ in 0..240 {
        player.give(held, 1);
    }
    assert!(player.world().moves >= moves - 1);
}

/// A gem may be picked up and put down with an arrow held all the while.
#[test]
fn the_cursor_does_not_race_off_once_a_gem_is_put_down() {
    let mut player = Player::ready();
    let held = Keys {
        across: -1.0,
        ..Keys::default()
    };
    let held_with_space = Keys {
        across: -1.0,
        ..space()
    };
    player.give(held, 1);
    player.give(held_with_space, 1);
    assert!(player.world().hand.picked.is_some());
    for _ in 0..120 {
        player.give(held, 1);
    }
    player.give(held_with_space, 1);
    assert_eq!(player.world().hand.picked, None);

    let cursor = player.world().hand.cursor;
    assert!(cursor.col > 0, "there is nowhere for it to go");
    for _ in 0..3 {
        player.give(held, 1);
    }
    assert_eq!(player.world().hand.cursor, cursor);
}

#[test]
fn a_click_outside_the_board_does_nothing() {
    let mut player = Player::ready();
    let before = player.world().board.letters();
    for pointer in [vec2(-50.0, -50.0), vec2(10.0, 400.0), vec2(1270.0, 710.0)] {
        let keys = Keys {
            pointer,
            click: true,
            button: true,
            ..Keys::default()
        };
        player.give(keys, 1);
    }
    player.wait(30);
    assert_eq!(player.world().hand.picked, None);
    assert_eq!(player.world().board.letters(), before);
}

#[test]
fn the_title_starts_a_game_at_the_chosen_skill() {
    let mut player = Player::on("title", 1);
    let press = |up, down, right, confirm| Keys {
        up,
        down,
        right,
        confirm,
        ..Keys::default()
    };
    player.give(press(false, true, false, false), 1);
    for _ in 0..3 {
        player.give(press(false, false, true, false), 1);
    }
    player.give(press(true, false, false, false), 1);
    player.give(press(false, false, false, true), 1);
    assert_eq!(player.0.showing(), "play");
    assert_eq!(player.world().skill.need, 4);
}

#[test]
fn pausing_stops_everything() {
    let mut player = Player::ready();
    let pause = Keys {
        pause: true,
        ..Keys::default()
    };
    player.give(pause, 1);
    let time = player.world().time;
    player.wait(60);
    assert_eq!((player.0.showing(), player.world().time), ("pause", time));
}

#[test]
fn both_endings_can_be_reached() {
    assert_eq!(Player::on("won", 1).0.showing(), "won");
    assert_eq!(Player::on("lost", 5).0.showing(), "lost");
}
