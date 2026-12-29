//! Moon Guard's screens, worked with the keys a player uses. No window needed.

use retro2d::moon_guard::{Event, Phase, World};
use retro2d::moon_guard_view::MoonGuard;
use retro2d::shared::arcade::Shell;
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

struct Player(Shell<MoonGuard>);

impl Player {
    fn on(screen: &str, skill: u8) -> Self {
        let options = Options {
            screen: Some(screen.into()),
            skill: Some(skill),
            ..Options::default()
        };
        Self(Shell::new(&options, Audio::silent()).unwrap())
    }

    /// A game whose first wave is in place.
    fn fighting(skill: u8) -> Self {
        let mut player = Self::on("play", skill);
        while player.world().phase == Phase::Arriving {
            player.0.answer(&Keys::default(), 1);
        }
        player
    }

    fn world(&self) -> &World {
        self.0.act().world()
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.0.answer(&Keys::default(), 1);
        }
    }
}

fn space() -> Keys {
    Keys {
        fire: true,
        space: true,
        confirm: true,
        ..Keys::default()
    }
}

fn right() -> Keys {
    Keys {
        across: 1.0,
        right: true,
        ..Keys::default()
    }
}

#[test]
fn a_tap_on_a_frame_with_no_steps_is_kept() {
    let mut player = Player::fighting(3);
    player.0.answer(&space(), 0);
    assert!(player.world().shots.is_empty());
    player.0.answer(&Keys::default(), 1);
    assert_eq!(player.world().shots.len(), 1);

    let x = player.world().cannon.x;
    player.0.answer(&right(), 0);
    player.0.answer(&Keys::default(), 1);
    assert!(player.world().cannon.x > x);
}

#[test]
fn a_tap_on_a_frame_with_two_steps_fires_once() {
    let mut player = Player::fighting(3);
    player.0.answer(&space(), 2);
    player.wait(20);
    assert_eq!(player.world().shots.len(), 1);
}

#[test]
fn letting_go_of_an_arrow_stops_the_cannon() {
    let mut player = Player::fighting(1);
    for _ in 0..10 {
        player.0.answer(&right(), 1);
    }
    player.0.answer(&Keys::default(), 1);
    let x = player.world().cannon.x;
    player.wait(10);
    assert_eq!(player.world().cannon.x, x);
}

#[test]
fn holding_space_keeps_firing() {
    let mut player = Player::fighting(1);
    let mut most = 0;
    for _ in 0..60 {
        player.0.answer(&space(), 1);
        most = most.max(player.world().shots.len());
    }
    assert!(most >= 2, "{most}");
}

#[test]
fn a_paused_game_stands_still() {
    let mut player = Player::fighting(4);
    let pause = Keys {
        pause: true,
        ..Keys::default()
    };
    player.0.answer(&pause, 1);
    assert_eq!(player.0.showing(), "pause");
    let (since, x) = (player.world().since, player.world().squads[0].at.x);
    player.wait(120);
    assert_eq!(
        (since, x),
        (player.world().since, player.world().squads[0].at.x)
    );
    player.0.answer(&pause, 1);
    assert_eq!(player.0.showing(), "play");
}

#[test]
fn every_screen_opens_and_the_endings_are_real() {
    for screen in ["title", "scores", "play", "pause", "won", "lost", "icon"] {
        for skill in [1, 5] {
            // The steady player may lose at skill 5, and then there is no win to show.
            let player = Player::on(screen, if screen == "won" { 1 } else { skill });
            assert_eq!(player.0.showing(), screen, "skill {skill}");
        }
    }
    let won = Player::on("won", 2);
    assert_eq!(won.world().phase, Phase::Won);
    assert!(won.world().score > 5_000);
    let lost = Player::on("lost", 2);
    assert_eq!(lost.world().phase, Phase::Over);
    assert!(lost.world().wave > 1);
}

#[test]
fn play_starts_from_the_title_at_the_chosen_skill() {
    let mut player = Player::on("title", 1);
    let key = |down, right, confirm| Keys {
        down,
        right,
        confirm,
        enter: confirm,
        ..Keys::default()
    };
    player.0.answer(&key(true, false, false), 1);
    player.0.answer(&key(false, true, false), 1);
    player.0.answer(&key(false, true, false), 1);
    assert_eq!(player.0.level(), 3);
    let up = Keys {
        up: true,
        ..Keys::default()
    };
    player.0.answer(&up, 1);
    player.0.answer(&key(false, false, true), 1);
    assert_eq!(player.0.showing(), "play");
    assert_eq!(player.world().skill.level, 3);
    assert_eq!(player.world().cannons, 4);
}

#[test]
fn the_view_answers_every_event_of_a_whole_game() {
    // The view takes the events, so none may be left behind for the next step.
    let mut player = Player::on("play", 4);
    let mut frames = 0;
    while player.0.showing() == "play" && frames < 60_000 {
        let input = player.world().autopilot();
        let keys = Keys {
            across: input.across,
            fire: input.fire,
            ..Keys::default()
        };
        player.0.answer(&keys, 1);
        let left: Vec<Event> = player.world().clone().take_events();
        assert!(left.is_empty(), "{left:?}");
        frames += 1;
    }
    assert!(matches!(player.0.showing(), "won" | "lost"));
}
