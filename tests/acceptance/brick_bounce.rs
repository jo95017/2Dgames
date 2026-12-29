//! What the player asked for in Brick Bounce.
//!
//! The figures here are the promises. How fast, how wide and how many are settings, in
//! `skill.rs`.

use macroquad::math::{Vec2, vec2};
use retro2d::brick_bounce::autopilot::Player;
use retro2d::brick_bounce::{
    BALL, BAT_Y, BOTTOM, Event, Gift, GiftKind, Input, Kind, LEFT, Phase, RIGHT, TOP, WALLS, World,
};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

const STILL: Input = Input {
    steer: 0.0,
    pointer: None,
    launch: false,
};
const LAUNCH: Input = Input {
    launch: true,
    ..STILL
};

fn steer(way: f32) -> Input {
    Input {
        steer: way,
        ..STILL
    }
}

fn point(x: f32) -> Input {
    Input {
        pointer: Some(x),
        ..STILL
    }
}

/// Plays a whole game, showing the world and its events to `watch` after every step.
fn watch_game(mut player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World, &[Event])) {
    let mut world = World::new(level, seed);
    while !world.is_finished() && world.time < 1_800.0 {
        let input = player.decide(&world);
        world.step(&input, DT);
        let events = world.take_events();
        watch(&world, &events);
    }
    assert!(world.is_finished(), "skill {level}: the game never ended");
}

/// A world with one ball in flight, and nothing in its way.
fn one_ball(level: u8, at: Vec2, vel: Vec2) -> World {
    let mut world = World::new(level, 1);
    world.step(&LAUNCH, DT);
    // One brick, out of the way and hard to break, so that the wall is not cleared.
    world.bricks.truncate(1);
    world.bricks[0].hits = 200;
    world.bricks[0].at = vec2(LEFT + 60.0, TOP + 40.0);
    world.net = 0;
    world.balls.truncate(1);
    world.balls[0].at = at;
    world.balls[0].vel = vel;
    world.take_events();
    world
}

/// The way a ball goes after meeting the bat `off` to the right of its middle.
fn bounce(off: f32, across: f32) -> Vec2 {
    let mut world = one_ball(1, vec2(640.0, BAT_Y - 60.0), vec2(across, 300.0));
    for _ in 0..60 {
        world.bat.x = world.balls[0].at.x - off;
        world.step(&STILL, DT);
        if world.balls[0].vel.y < 0.0 {
            return world.balls[0].vel.normalize();
        }
    }
    panic!("the ball never met the bat");
}

// --- the bat and the ball ---------------------------------------------------------

#[test]
fn where_the_ball_meets_the_bat_steers_it() {
    let ways = [-80.0, -40.0, 40.0, 80.0].map(|off| bounce(off, 0.0).x);
    assert!(ways[0] < ways[1] && ways[1] < 0.0, "{ways:?}");
    assert!(0.0 < ways[2] && ways[2] < ways[3], "{ways:?}");
}

#[test]
fn the_same_place_on_the_bat_always_sends_the_ball_the_same_way() {
    for off in [-70.0, -30.0, 30.0, 70.0] {
        let ways = [-200.0, 0.0, 200.0].map(|across| bounce(off, across));
        for way in ways {
            assert!(
                (way - ways[0]).length() < 0.06,
                "{off} from the middle: {ways:?}"
            );
        }
    }
}

#[test]
fn the_ball_never_takes_a_near_flat_path_or_leaves_the_picture_except_past_the_bat() {
    for level in SKILLS {
        watch_game(Player::steady(level, 3), level, 3, |world, _| {
            for ball in world.balls.iter().filter(|ball| ball.resting.is_none()) {
                let steep = ball.vel.y.abs() / ball.vel.length();
                assert!(steep > 0.2, "skill {level}: a path only {steep} steep");
                assert!(
                    ball.at.x >= LEFT + BALL - 0.1
                        && ball.at.x <= RIGHT - BALL + 0.1
                        && ball.at.y >= TOP + BALL - 0.1
                        && ball.at.y <= BOTTOM + BALL * 2.0,
                    "skill {level}: a ball at {}",
                    ball.at
                );
            }
        });
    }
}

#[test]
fn the_ball_never_gets_stuck_in_an_endless_loop() {
    for level in SKILLS {
        let mut quiet = 0.0_f32;
        watch_game(Player::steady(level, 5), level, 5, |world, events| {
            let met = events.iter().any(|event| {
                matches!(
                    event,
                    Event::BatHit { .. }
                        | Event::BrickHit { .. }
                        | Event::BrickBroken { .. }
                        | Event::BallLost { .. }
                        | Event::NetCaught { .. }
                )
            });
            quiet = if met || world.phase != Phase::Play {
                0.0
            } else {
                quiet + DT
            };
            assert!(
                quiet < 12.0,
                "skill {level}, wall {}: a ball went round for {quiet} s",
                world.wall
            );
        });
    }
}

#[test]
fn the_ball_never_passes_through_a_brick() {
    for tilt in -20..=20 {
        for shift in -3..=3 {
            let target = vec2(640.0, 300.0);
            let way = Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + tilt as f32 * 0.05);
            let start = target - way * 200.0 + vec2(shift as f32 * 8.0, 0.0);
            let mut world = one_ball(5, start, way * 600.0);
            world.bricks[0].at = target;
            let hit = (0..60).any(|_| {
                world.step(&STILL, DT);
                let hit = world
                    .take_events()
                    .iter()
                    .any(|e| matches!(e, Event::BrickHit { .. } | Event::BrickBroken { .. }));
                hit
            });
            assert!(hit, "tilt {tilt}, shift {shift}");
        }
    }
}

#[test]
fn the_ball_never_passes_through_the_bat_even_when_the_bat_moves() {
    for tilt in -20..=20 {
        for way in [-1.0, 0.0, 1.0] {
            let vel = Vec2::from_angle(std::f32::consts::FRAC_PI_2 + tilt as f32 * 0.05) * 600.0;
            let mut world = one_ball(5, vec2(640.0, BAT_Y - 100.0), vel);
            for _ in 0..60 {
                // The ball is always over the bat, near one end or the other.
                world.bat.x = world.balls[0].at.x - way * world.bat.half * 0.9;
                world.step(&steer(way), DT);
                let lost = world
                    .take_events()
                    .iter()
                    .any(|event| matches!(event, Event::BallLost { .. }));
                assert!(!lost, "tilt {tilt}, moving {way}");
            }
        }
    }
}

// --- mouse and keyboard -------------------------------------------------------------

#[test]
fn the_bat_goes_to_the_mouse_when_the_mouse_moves() {
    let mut world = World::new(3, 1);
    world.step(&point(400.0), DT);
    for _ in 0..15 {
        world.step(&STILL, DT);
    }
    assert!((world.bat.x - 400.0).abs() < 1.0, "at {}", world.bat.x);
}

#[test]
fn neither_the_mouse_nor_the_keys_fight_the_other() {
    let mut world = World::new(3, 1);
    for _ in 0..15 {
        world.step(&point(400.0), DT);
    }
    // The mouse lies still while a key is held, and the bat stays where the key left it.
    for _ in 0..30 {
        world.step(&steer(1.0), DT);
    }
    let left = world.bat.x;
    assert!(left > 500.0, "the key only moved the bat to {left}");
    for _ in 0..60 {
        world.step(&STILL, DT);
    }
    assert!((world.bat.x - left).abs() < 40.0, "{left} {}", world.bat.x);

    world.step(&point(600.0), DT);
    for _ in 0..15 {
        world.step(&STILL, DT);
    }
    assert!((world.bat.x - 600.0).abs() < 1.0);
}

#[test]
fn a_small_tap_moves_the_bat_a_little_and_a_held_key_moves_it_far() {
    let moved = |steps: u32| {
        let mut world = World::new(1, 1);
        world.bat.x = 400.0;
        for _ in 0..steps {
            world.step(&steer(1.0), DT);
        }
        for _ in 0..30 {
            world.step(&STILL, DT);
        }
        world.bat.x - 400.0
    };
    let tap = moved(4);
    assert!((3.0..35.0).contains(&tap), "a tap moved it {tap}");
    let held = moved(40);
    assert!(held > 350.0, "a held key moved it {held}");
}

// --- the walls ----------------------------------------------------------------------

#[test]
fn there_are_eight_different_walls_and_then_a_final_set_piece() {
    assert_eq!(WALLS, 9);
    let mut seen: Vec<Vec<(i32, i32)>> = Vec::new();
    for wall in 1..=WALLS {
        let world = World::at_wall(1, 1, wall);
        let layout: Vec<_> = world
            .bricks
            .iter()
            .map(|brick| (brick.at.x as i32, brick.at.y as i32))
            .collect();
        for other in &seen {
            let shared = layout.iter().filter(|at| other.contains(at)).count();
            assert!(
                shared * 2 < layout.len(),
                "wall {wall} is much like another"
            );
        }
        seen.push(layout);
    }
    let vault = World::at_wall(1, 1, WALLS);
    assert!(vault.bricks.iter().any(|brick| brick.kind == Kind::Core));
}

#[test]
fn the_walls_have_moving_tough_bursting_and_unbreakable_bricks() {
    let walls: Vec<World> = (1..=WALLS).map(|w| World::at_wall(1, 1, w)).collect();
    let with = |wanted: fn(&retro2d::brick_bounce::Brick) -> bool| {
        walls.iter().filter(|w| w.bricks.iter().any(wanted)).count()
    };
    assert!(with(|brick| brick.moves()) >= 3);
    assert!(with(|brick| brick.kind == Kind::Tough) >= 3);
    assert!(with(|brick| brick.kind == Kind::Burst) >= 3);
    assert!(with(|brick| brick.kind == Kind::Solid) >= 2);
    // The first wall has none of these.
    let first = &walls[0];
    assert!(
        first
            .bricks
            .iter()
            .all(|brick| brick.kind == Kind::Glass && !brick.moves())
    );
}

#[test]
fn a_tough_brick_cracks_before_it_breaks_and_a_bursting_brick_takes_its_neighbours() {
    for (kind, after_one) in [(Kind::Tough, 0), (Kind::Burst, 3), (Kind::Solid, 0)] {
        let mut world = one_ball(1, vec2(640.0, 400.0), vec2(0.0, -300.0));
        let mut brick = world.bricks[0].clone();
        world.bricks.clear();
        for (k, kind) in [Kind::Glass, kind, Kind::Glass].into_iter().enumerate() {
            brick.at = vec2(640.0 + (k as f32 - 1.0) * brick.half.x * 2.1, 300.0);
            brick.kind = kind;
            brick.hits = if kind == Kind::Tough { 2 } else { 1 };
            world.bricks.push(brick.clone());
        }
        // Something else, far away, keeps the wall from being cleared.
        brick.at = vec2(LEFT + 60.0, TOP + 40.0);
        brick.kind = Kind::Glass;
        world.bricks.push(brick);

        let mut broken = 0;
        for _ in 0..50 {
            world.step(&STILL, DT);
            broken += world
                .take_events()
                .iter()
                .filter(|event| matches!(event, Event::BrickBroken { .. }))
                .count();
        }
        assert_eq!(broken, after_one, "{kind:?}");
    }
}

// --- help and hazards ----------------------------------------------------------------

#[test]
fn every_helpful_gift_falls_and_nothing_harmful_does_at_skills_1_and_2() {
    for level in SKILLS {
        let mut seen: Vec<GiftKind> = Vec::new();
        for seed in 1..=2 {
            watch_game(Player::steady(level, seed), level, seed, |world, _| {
                for gift in &world.gifts {
                    if !seen.contains(&gift.kind) {
                        seen.push(gift.kind);
                    }
                }
            });
        }
        for kind in GiftKind::HELPFUL {
            assert!(seen.contains(&kind), "skill {level}: no {kind:?} fell");
        }
        assert!(
            level > 2 || !seen.contains(&GiftKind::Rush),
            "skill {level}: a mixed blessing fell"
        );
    }
}

#[test]
fn each_gift_does_what_its_picture_says() {
    let take = |kind| {
        let mut world = one_ball(3, vec2(640.0, 300.0), vec2(0.0, -300.0));
        world.gifts.push(Gift {
            kind,
            at: vec2(world.bat.x, BAT_Y),
            age: 0.0,
        });
        let before = world.clone();
        for _ in 0..30 {
            world.step(&STILL, DT);
        }
        assert!(world.gifts.is_empty(), "{kind:?} was not caught");
        (before, world)
    };

    let (before, after) = take(GiftKind::Wide);
    assert!(after.bat.half > before.bat.half * 1.2);
    let (before, after) = take(GiftKind::Three);
    assert_eq!(after.balls.len(), before.balls.len() + 2);
    let (before, after) = take(GiftKind::Slow);
    assert!(after.balls[0].vel.length() < before.ball_speed() * 0.85);
    let (before, after) = take(GiftKind::Net);
    assert!(after.net > before.net);

    let (_, mut world) = take(GiftKind::Magnet);
    for _ in 0..240 {
        world.bat.x = world.balls[0].at.x - 20.0;
        world.step(&STILL, DT);
    }
    assert!(
        world.balls[0].resting.is_some(),
        "the ball did not stick to the bat"
    );
    world.step(&LAUNCH, DT);
    assert!(world.balls[0].resting.is_none(), "nor did it let go");
}

#[test]
fn skill_1_is_wide_slow_and_forgiving_and_skill_5_is_none_of_them() {
    let [easy, hard] = [1, 5].map(|level| World::new(level, 1));
    assert!(easy.bat.half > hard.bat.half * 1.7);
    assert!(easy.ball_speed() < hard.ball_speed() * 0.65);
    assert!(easy.lives >= 6 && hard.lives <= 3);
    assert!(easy.net >= 2 && hard.net == 0);
}

#[test]
fn the_ball_speeds_up_at_skill_5_but_never_at_skill_1() {
    for (level, faster) in [(1, false), (5, true)] {
        let mut world = one_ball(level, vec2(640.0, 500.0), vec2(0.0, 300.0));
        let before = world.ball_speed();
        for _ in 0..1_200 {
            world.bat.x = world.balls[0].at.x - 5.0;
            world.step(&STILL, DT);
        }
        assert_eq!(world.ball_speed() > before * 1.05, faster, "skill {level}");
    }
}

#[test]
fn the_net_catches_a_few_balls_in_each_wall_at_skill_1_before_a_life_is_lost() {
    for wall in 1..=WALLS {
        let mut world = World::at_wall(1, 1, wall);
        let lives = world.lives;
        let mut caught = 0;
        for _ in 0..60 * 120 {
            // Launches, then keeps out of the ball's way.
            let away = if world.balls[0].at.x > 640.0 {
                LEFT
            } else {
                RIGHT
            };
            world.step(
                &Input {
                    pointer: Some(away),
                    ..LAUNCH
                },
                DT,
            );
            caught += world
                .take_events()
                .iter()
                .filter(|event| matches!(event, Event::NetCaught { .. }))
                .count();
            if world.lives < lives || world.phase == Phase::Cleared {
                break;
            }
        }
        assert!(caught >= 2, "wall {wall}: the net caught {caught}");
    }
}

#[test]
fn the_last_few_bricks_never_drag_at_any_skill() {
    for level in SKILLS {
        for seed in 1..=2 {
            // This player always gets the ball back, but never aims it.
            let mut waited = 0.0_f32;
            let mut longest = 0.0_f32;
            watch_game(Player::aimless(seed), level, seed, |world, events| {
                let progress = events.iter().any(|event| {
                    matches!(event, Event::BrickBroken { .. } | Event::BrickHit { .. })
                });
                waited = if progress || world.phase != Phase::Play || world.remaining() > 5 {
                    0.0
                } else {
                    waited + DT
                };
                longest = longest.max(waited);
            });
            assert!(longest < 20.0, "skill {level}: {longest} s without a hit");
        }
    }
}

// --- the score and the length ----------------------------------------------------------

#[test]
fn bricks_hit_without_touching_the_bat_are_worth_more_and_more() {
    let mut last = (0, 0);
    let mut climbed = 0;
    watch_game(Player::steady(1, 1), 1, 1, |_, events| {
        for event in events {
            if let Event::BrickBroken {
                run, points, kind, ..
            } = *event
                && kind == Kind::Glass
            {
                if run > last.0 && run <= 8 && last.0 > 0 {
                    assert!(points > last.1, "run {run}: {points} after {}", last.1);
                    climbed += 1;
                }
                last = (run, points);
            }
        }
    });
    assert!(climbed > 20, "only {climbed} bricks were hit in runs");
}

#[test]
fn a_game_lasts_about_six_to_ten_minutes() {
    for level in SKILLS {
        let mut minutes: Vec<f32> = (1..=5)
            .map(|seed| {
                let mut time = 0.0;
                watch_game(Player::steady(level, seed), level, seed, |world, _| {
                    time = world.time;
                });
                time / 60.0
            })
            .collect();
        minutes.sort_by(f32::total_cmp);
        assert!(
            (5.5..=10.5).contains(&minutes[2]),
            "skill {level}: {minutes:?} minutes"
        );
    }
}
