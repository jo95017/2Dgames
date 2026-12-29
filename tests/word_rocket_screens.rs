//! Word Rocket's screens, worked with the keys and mouse a player uses. No window needed.

use macroquad::math::{Vec2, vec2};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;
use retro2d::word_rocket::{Mark, Phase, World};
use retro2d::word_rocket_view::WordRocket;

struct Player(Shell<WordRocket>);

impl Player {
    /// A game at skill 5, where no letter is given, waiting for its first letter.
    fn on(screen: &str) -> Self {
        let options = Options {
            screen: Some(screen.into()),
            skill: Some(5),
            ..Options::default()
        };
        let mut player = Self(Shell::new(&options, Audio::silent()).unwrap());
        player.wait(30);
        player
    }

    fn press(&mut self, keys: Keys) {
        self.0.answer(&keys, 1);
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.press(Keys::default());
        }
    }

    fn world(&self) -> &World {
        self.0.act().world()
    }

    fn used(&self) -> Vec<char> {
        (b'A'..=b'Z')
            .filter(|&l| self.world().mark(l) != Mark::Fresh)
            .map(char::from)
            .collect()
    }

    fn right_letter(&self) -> u8 {
        let word = self.world().word();
        let letter = word.bytes().find(|&l| self.world().mark(l) == Mark::Fresh);
        letter.expect("a letter is still hidden")
    }
}

fn typed(letter: u8) -> Keys {
    Keys {
        letter: Some(letter),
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

fn right() -> Keys {
    Keys {
        right: true,
        across: 1.0,
        ..Keys::default()
    }
}

#[test]
fn a_typed_letter_is_guessed() {
    let mut player = Player::on("play");
    player.press(typed(b'E'));
    assert_eq!(player.used(), ['E']);
}

#[test]
fn m_and_p_are_letters_and_only_escape_pauses() {
    let mut player = Player::on("play");
    player.press(Keys {
        mute: true,
        ..typed(b'M')
    });
    player.press(Keys {
        pause: true,
        ..typed(b'P')
    });
    assert_eq!(player.0.showing(), "play");
    assert_eq!(player.used(), ['M', 'P']);

    player.press(Keys {
        escape: true,
        pause: true,
        back: true,
        ..Keys::default()
    });
    assert_eq!(player.0.showing(), "pause");
}

#[test]
fn a_tap_between_steps_is_kept_and_a_slow_frame_does_not_double_it() {
    let mut player = Player::on("play");
    player.0.answer(&typed(b'E'), 0);
    assert!(player.used().is_empty());
    // Two quick letters with no step between them both count.
    player.0.answer(&typed(b'T'), 0);
    player.wait(2);
    assert_eq!(player.used(), ['E', 'T']);

    let left = player.world().left;
    let wrong = (b'A'..=b'Z')
        .find(|&l| {
            let world = player.world();
            world.mark(l) == Mark::Fresh && !world.word().contains(char::from(l))
        })
        .unwrap();
    player.0.answer(&typed(wrong), 2);
    player.wait(2);
    assert_eq!(player.world().left, left - 1);
}

#[test]
fn a_letter_is_chosen_with_the_arrows_and_space_or_enter() {
    let mut player = Player::on("play");
    player.press(right());
    player.press(right());
    player.press(space());
    assert_eq!(player.used(), ['C']);

    // Down goes to the row below, and round again to the first.
    player.press(Keys {
        down: true,
        ..Keys::default()
    });
    player.press(Keys {
        confirm: true,
        enter: true,
        ..Keys::default()
    });
    assert_eq!(player.used(), ['C', 'P']);
    player.press(Keys {
        down: true,
        ..Keys::default()
    });
    assert_eq!(player.0.act().chosen(), b'C');
}

#[test]
fn the_arrows_go_round_the_ends_of_the_alphabet() {
    let mut player = Player::on("play");
    player.press(Keys {
        left: true,
        ..Keys::default()
    });
    assert_eq!(player.0.act().chosen(), b'Z');
    player.press(right());
    assert_eq!(player.0.act().chosen(), b'A');
}

#[test]
fn every_letter_can_be_clicked() {
    let mut found = Vec::new();
    for y in [586.0, 664.0] {
        for i in 0..13 {
            let mut player = Player::on("play");
            player.press(Keys {
                pointer: vec2(84.0 + 92.0 * i as f32, y),
                click: true,
                button: true,
                ..Keys::default()
            });
            found.extend(player.used());
        }
    }
    assert_eq!(found, ('A'..='Z').collect::<Vec<_>>());
}

#[test]
fn a_click_on_nothing_costs_nothing() {
    let mut player = Player::on("play");
    for at in [vec2(640.0, 200.0), vec2(-50.0, 900.0), Vec2::ZERO] {
        player.press(Keys {
            pointer: at,
            click: true,
            ..Keys::default()
        });
    }
    assert!(player.used().is_empty());
}

#[test]
fn a_resting_mouse_does_not_fight_the_arrows() {
    let mut player = Player::on("play");
    let resting = vec2(84.0 + 92.0 * 4.0, 586.0);
    let at_rest = |keys: Keys| Keys {
        pointer: resting,
        ..keys
    };
    player.press(at_rest(Keys::default()));
    assert_eq!(player.0.act().chosen(), b'E');
    player.press(at_rest(right()));
    player.press(at_rest(Keys::default()));
    assert_eq!(player.0.act().chosen(), b'F');
}

#[test]
fn space_hurries_a_launch_without_guessing_in_the_next_word() {
    let mut player = Player::on("play");
    while player.world().phase == Phase::Guessing {
        let letter = player.right_letter();
        player.press(typed(letter));
    }
    player.wait(120);
    for _ in 0..3 {
        player.press(space());
    }
    assert_eq!(player.world().phase, Phase::Guessing);
    assert!(player.used().is_empty());
}

#[test]
fn both_endings_can_be_reached_and_signed() {
    for screen in ["won", "lost"] {
        let mut player = Player::on(screen);
        assert_eq!(player.0.showing(), screen);
        assert_eq!(player.0.act().is_won(), screen == "won");
        assert!(player.0.act().score() > 0);
        player.wait(60);
        for _ in 0..2 {
            player.press(Keys {
                confirm: true,
                enter: true,
                ..Keys::default()
            });
        }
        assert_eq!(player.0.showing(), "title");
    }
}

#[test]
fn games_while_testing_are_always_the_same() {
    let word = || Player::on("play").world().word();
    assert_eq!(word(), word());
}
