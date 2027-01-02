//! Storm Petrel's screens, worked with the keys a player presses. No window is needed.

use std::path::Path;

use retro2d::petrel_view::controls::Keys;
use retro2d::petrel_view::game::{Game, Wish};
use retro2d::petrel_view::sound::Sound;
use retro2d::shared::audio::Audio;
use retro2d::shared::options::Options;
use retro2d::storm_petrel::{Input, Phase};

struct Player {
    game: Game,
    sound: Sound,
}

impl Player {
    fn on(screen: &str) -> Self {
        let options = Options {
            screen: Some(screen.into()),
            ..Options::default()
        };
        Self {
            game: Game::new(&options).unwrap(),
            sound: Sound::new(Audio::load(Path::new("no such folder"), true)),
        }
    }

    fn press(&mut self, keys: Keys) -> Wish {
        self.game.update(&keys, 1, &mut self.sound)
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.press(Keys::default());
        }
    }
}

const ENTER: Keys = Keys {
    confirm: true,
    enter: true,
    ..NONE
};
const DOWN: Keys = Keys { down: true, ..NONE };
const UP: Keys = Keys { up: true, ..NONE };
const PAUSE: Keys = Keys {
    pause: true,
    ..NONE
};
const NONE: Keys = Keys {
    flying: Input {
        throttle: 0.0,
        climb: 0.0,
        cannon: false,
        bomb: false,
        eject: false,
    },
    up: false,
    down: false,
    left: false,
    right: false,
    confirm: false,
    enter: false,
    back: false,
    pause: false,
    mute: false,
    full_screen: false,
    letter: None,
};

#[test]
fn the_title_starts_a_mission_at_the_chosen_skill() {
    let mut player = Player::on("title");
    player.press(DOWN);
    player.press(Keys {
        right: true,
        ..NONE
    });
    player.press(UP);
    player.press(ENTER);

    assert_eq!(player.game.showing(), "mission");
    assert_eq!(player.game.world().skill.level, 2);
    assert_eq!(player.game.world().phase, Phase::Ready);
}

#[test]
fn the_skill_chosen_is_there_the_next_time() {
    let folder = std::env::temp_dir().join(format!("petrel-skill-{}", std::process::id()));
    let open = || Player {
        game: Game::keeping_in(&Options::default(), Some(&folder)).unwrap(),
        sound: Sound::new(Audio::load(Path::new("no such folder"), true)),
    };
    let mut player = open();
    player.press(DOWN);
    for _ in 0..3 {
        player.press(Keys {
            right: true,
            ..NONE
        });
    }
    let next = open();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(next.game.world().skill.level, 4);
}

#[test]
fn the_title_opens_the_scores_and_quits() {
    let mut player = Player::on("title");
    player.press(DOWN);
    player.press(DOWN);
    player.press(ENTER);
    assert_eq!(player.game.showing(), "scores");
    player.press(ENTER);
    assert_eq!(player.game.showing(), "title");

    player.press(DOWN);
    assert_eq!(player.press(ENTER), Wish::Quit);
}

#[test]
fn a_pause_holds_everything_still() {
    let mut player = Player::on("mission");
    player.wait(30);
    player.press(PAUSE);
    assert_eq!(player.game.showing(), "pause");

    let time = player.game.world().time;
    player.wait(60);
    assert_eq!(player.game.world().time, time);

    player.press(PAUSE);
    player.wait(10);
    assert!(player.game.world().time > time);
}

#[test]
fn a_bomb_key_tapped_between_steps_is_not_lost() {
    let mut player = Player::on("mission");
    let climb = Input {
        climb: 1.0,
        ..NONE.flying
    };
    for _ in 0..60 {
        player.press(Keys {
            flying: climb,
            ..NONE
        });
    }
    assert!(player.game.world().bombs.is_empty());

    let tap = Keys {
        flying: Input {
            bomb: true,
            ..NONE.flying
        },
        ..NONE
    };
    player.game.update(&tap, 0, &mut player.sound);
    player.wait(2);
    assert_eq!(player.game.world().bombs.len(), 1);
}

/// However many steps a frame runs, a bomb key held down is pressed only once.
#[test]
fn a_bomb_key_held_down_drops_one_bomb() {
    for steps in 1..=3 {
        let options = Options {
            screen: Some("mission".into()),
            skill: Some(3),
            ..Options::default()
        };
        let mut player = Player {
            game: Game::new(&options).unwrap(),
            sound: Sound::new(Audio::silent()),
        };
        let flying = |bomb: bool| Keys {
            flying: Input {
                climb: 1.0,
                bomb,
                ..NONE.flying
            },
            ..NONE
        };
        for _ in 0..60 {
            player.press(flying(false));
        }
        assert_eq!(player.game.world().phase, Phase::Flying);
        let full = player.game.world().aircraft.bombs.unwrap();

        for _ in 0..15 {
            player.game.update(&flying(true), steps, &mut player.sound);
        }
        let left = player.game.world().aircraft.bombs;
        assert_eq!(left, Some(full - 1), "{steps} steps a frame");
    }
}

#[test]
fn a_high_score_is_signed_and_then_the_title_returns() {
    let mut player = Player::on("debrief");
    assert_eq!(player.game.showing(), "debrief");
    let score = player.game.world().score;
    player.wait(60);

    for letter in *b"PET" {
        player.press(Keys {
            letter: Some(letter),
            ..NONE
        });
    }
    player.press(ENTER);

    let table = player.game.scores();
    assert!(
        table
            .entries
            .iter()
            .any(|e| e.name == "PET" && e.score == score)
    );
    player.press(ENTER);
    assert_eq!(player.game.showing(), "title");
}

#[test]
fn an_unknown_screen_is_refused() {
    let options = Options {
        screen: Some("nowhere".into()),
        ..Options::default()
    };
    assert!(Game::new(&options).is_err());
}
