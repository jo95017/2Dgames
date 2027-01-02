//! Brick Bounce's rules: whole games by players made of code, and the odd corners.

use macroquad::math::vec2;
use retro2d::brick_bounce::autopilot::Player;
use retro2d::brick_bounce::{
    BALL, BAT_Y, BOTTOM, Event, Gift, GiftKind, Input, Kind, LEFT, Phase, RIGHT, TOP, WALLS, World,
};

const DT: f32 = 1.0 / 60.0;
const LAUNCH: Input = Input {
    steer: 0.0,
    pointer: None,
    launch: true,
};

/// Plays one game to its end. Returns it, and the longest any ball went without meeting
/// the bat or a brick that breaks.
fn play(level: u8, seed: u64, mut player: Player) -> (World, f32) {
    let mut world = World::new(level, seed);
    let mut longest = 0.0_f32;
    while !world.is_finished() && world.time < 1_800.0 {
        let input = player.decide(&world);
        world.step(&input, DT);
        world.take_events();
        for ball in &world.balls {
            longest = longest.max(ball.quiet);
        }
    }
    assert!(world.is_finished(), "skill {level}, seed {seed}: no end");
    (world, longest)
}

fn wins(level: u8, seeds: u64, player: impl Fn(u64) -> Player) -> usize {
    (0..seeds)
        .filter(|&seed| play(level, seed, player(seed)).0.phase == Phase::Won)
        .count()
}

#[test]
fn a_steady_player_wins_at_skills_1_to_4_and_mostly_at_5() {
    for level in 1..=4 {
        assert_eq!(wins(level, 8, |s| Player::steady(level, s)), 8, "{level}");
    }
    let won = wins(5, 12, |seed| Player::steady(5, seed));
    assert!(won >= 10, "won {won} of 12 at skill 5");
}

#[test]
fn the_arrow_keys_are_enough_to_win_with() {
    for level in 1..=3 {
        let won = wins(level, 6, |s| Player::steady(level, s).with_keys());
        assert_eq!(won, 6, "skill {level}");
    }
}

#[test]
fn a_clumsy_child_still_wins_at_skill_1_but_not_at_skill_3() {
    assert_eq!(wins(1, 12, Player::clumsy), 12);
    assert!(wins(3, 6, Player::clumsy) <= 1);
}

#[test]
fn no_ball_wanders_long_in_any_game() {
    for level in 1..=5 {
        for seed in 20..26 {
            let (_, longest) = play(level, seed, Player::steady(level, seed));
            assert!(longest < 12.0, "skill {level}, seed {seed}: {longest} s");
        }
    }
}

#[test]
fn a_ball_walled_in_by_unbreakable_bricks_gets_out() {
    let mut world = World::at_wall(3, 1, 5);
    let mut plate = world.bricks[0].clone();
    plate.kind = Kind::Solid;
    let middle = vec2(640.0, 300.0);
    for (across, down, half) in [
        (0.0, -80.0, vec2(110.0, 10.0)),
        (0.0, 80.0, vec2(110.0, 10.0)),
        (-100.0, 0.0, vec2(10.0, 90.0)),
        (100.0, 0.0, vec2(10.0, 90.0)),
    ] {
        plate.at = middle + vec2(across, down);
        plate.half = half;
        world.bricks.push(plate.clone());
    }
    // Only the box and one far brick, to keep the wall standing.
    world.bricks.drain(1..world.bricks.len() - 4);
    world.step(&LAUNCH, DT);
    world.balls[0].at = middle;
    world.balls[0].vel = vec2(200.0, -300.0);

    let out = (0..60 * 12).any(|_| {
        world.step(&Input::default(), DT);
        world.returns > 0 || world.balls[0].at.y > BAT_Y - 60.0
    });
    assert!(out, "still at {}", world.balls[0].at);
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let [a, b] = [(); 2].map(|()| play(3, 9, Player::steady(3, 9)).0);
    assert_eq!((a.score, a.time), (b.score, b.time));
}

#[test]
fn every_brick_stays_in_the_court_and_clear_of_the_bat() {
    for level in [1, 5] {
        for wall in 1..=WALLS {
            let mut world = World::at_wall(level, 1, wall);
            for _ in 0..60 * 30 {
                world.step(&Input::default(), DT);
                for brick in &world.bricks {
                    let (low, high) = (brick.at - brick.half, brick.at + brick.half);
                    assert!(
                        low.x > LEFT && high.x < RIGHT && low.y > TOP && high.y < BAT_Y - 150.0,
                        "wall {wall}: a brick at {}",
                        brick.at
                    );
                }
            }
        }
    }
}

#[test]
fn bricks_never_start_on_top_of_one_another() {
    for wall in 1..=WALLS {
        let world = World::at_wall(1, 1, wall);
        for (i, a) in world.bricks.iter().enumerate() {
            for b in &world.bricks[i + 1..] {
                let gap = (a.at - b.at).abs() - a.half - b.half;
                assert!(
                    gap.x > -0.1 || gap.y > -0.1 || a.at.distance(b.at) > a.half.x + b.half.x,
                    "wall {wall}: {} and {}",
                    a.at,
                    b.at
                );
            }
        }
    }
}

#[test]
fn bricks_never_slide_through_one_another() {
    for wall in 1..=WALLS {
        let mut world = World::at_wall(1, 1, wall);
        for _ in 0..60 * 30 {
            world.step(&Input::default(), DT);
            for (i, a) in world.bricks.iter().enumerate() {
                for b in &world.bricks[i + 1..] {
                    let gap = (a.at - b.at).abs() - a.half - b.half;
                    assert!(
                        gap.x > -0.1 || gap.y > -0.1 || a.at.distance(b.at) > a.half.x + b.half.x,
                        "wall {wall}: {} and {}",
                        a.at,
                        b.at
                    );
                }
            }
        }
    }
}

#[test]
fn nothing_the_player_sends_can_break_the_game() {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e30];
    let mut world = World::new(9, 0);
    for step in 0..2_000 {
        let value = odd[step % odd.len()];
        world.step(
            &Input {
                steer: if step % 3 == 0 { value } else { 0.0 },
                pointer: Some(value),
                launch: true,
            },
            DT,
        );
        assert!(world.bat.x >= LEFT + world.bat.half - 0.1);
        assert!(world.bat.x <= RIGHT - world.bat.half + 0.1);
    }
}

#[test]
fn the_vault_opens_ring_by_ring() {
    let mut world = World::at_wall(1, 1, WALLS);
    let mut player = Player::steady(1, 1);
    let mut rings = Vec::new();
    while world.phase != Phase::Won && world.time < 600.0 {
        let input = player.decide(&world);
        world.step(&input, DT);
        for event in world.take_events() {
            if let Event::Unlocked { .. } = event {
                rings.push(world.remaining());
            }
            if let Event::BrickBroken { kind, .. } = event
                && kind == Kind::Core
            {
                assert_eq!(rings.len(), 2, "the heart broke while it was locked");
            }
        }
    }
    // Seven studs and the heart, and then the heart alone.
    assert_eq!(rings, [8, 1]);
    assert_eq!(world.phase, Phase::Won);
}

#[test]
fn a_locked_ring_turns_the_ball_away_unhurt() {
    let mut world = World::at_wall(3, 1, WALLS);
    let hits = |world: &World| -> u32 { world.bricks.iter().map(|b| u32::from(b.hits)).sum() };
    world.bricks.retain(|brick| brick.kind == Kind::Core);
    world.bricks[0].lock = 2;
    // Something open must be left, or the lock comes off.
    let mut other = World::new(1, 1).bricks.remove(0);
    other.at = vec2(LEFT + 60.0, TOP + 40.0);
    world.bricks.push(other);
    let before = hits(&world);

    world.step(&LAUNCH, DT);
    world.balls[0].at = vec2(640.0, 480.0);
    world.balls[0].vel = vec2(0.0, -300.0);
    world.take_events();
    let mut clangs = 0;
    for _ in 0..60 {
        world.step(&Input::default(), DT);
        for event in world.take_events() {
            clangs += u32::from(matches!(event, Event::Clang { .. }));
        }
    }
    assert_eq!((clangs, hits(&world)), (1, before));
}

#[test]
fn a_life_goes_only_when_the_last_ball_falls() {
    let mut world = World::new(5, 1);
    world.step(&LAUNCH, DT);
    world.gifts.push(Gift {
        kind: GiftKind::Three,
        at: vec2(world.bat.x, BAT_Y),
        age: 0.0,
    });
    world.step(&Input::default(), DT);
    assert_eq!(world.balls.len(), 3);

    let lives = world.lives;
    for left in [2, 1, 0] {
        assert_eq!(world.lives, lives);
        let ball = world.balls.last_mut().unwrap();
        ball.at = vec2(LEFT + BALL + 5.0, BOTTOM + BALL * 2.0);
        world.step(&Input::default(), DT);
        assert_eq!(world.balls.len(), if left == 0 { 1 } else { left });
    }
    assert_eq!((world.lives, world.phase), (lives - 1, Phase::Serve));
}
