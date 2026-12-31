//! Players who look for a way to win without playing: they stand still, hide in a corner or
//! hold one button down. None of it may pay as well as playing does, and no game may go on
//! for ever because of it. Playground Tag's are in its own tests.

use std::ops::RangeInclusive;

use retro2d::{
    brick_bounce, castle_cannon, clean_plate, gem_drop, legion_bridge, moon_cheese, moon_guard,
    river_hop, robot_orders, storm_petrel, tile_palace, word_rocket,
};

const DT: f32 = 1.0 / 60.0;
const SEEDS: u64 = 8;

struct Game {
    won: bool,
    score: u32,
}

/// Plays `lazy` and `steady` at each skill. The lazy player must never win, and must score
/// less than `share` of what the steady one does.
fn does_not_pay(
    name: &str,
    skills: RangeInclusive<u8>,
    share: f32,
    lazy: impl Fn(u8, u64) -> Game,
    steady: impl Fn(u8, u64) -> Game,
) {
    for skill in skills {
        let games: Vec<Game> = (1..=SEEDS).map(|seed| lazy(skill, seed)).collect();
        let won = games.iter().filter(|game| game.won).count();
        assert_eq!(won, 0, "{name} wins {won} of {SEEDS} at skill {skill}");

        let scored: u32 = games.iter().map(|game| game.score).sum();
        let fair: u32 = (1..=SEEDS).map(|seed| steady(skill, seed).score).sum();
        let got = scored as f32 / fair as f32;
        assert!(got < share, "{name} scores {got:.2} at skill {skill}");
    }
}

/// Goes one way and then the other, `rate` times a second.
fn sweep(time: f32, rate: f32) -> f32 {
    if ((time * rate) as u32).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    }
}

mod storm {
    use super::*;
    use storm_petrel::course::FINISH;
    use storm_petrel::{Input, Phase, World};

    /// Takes off and lands as the autopilot does, with `press` changing what it does.
    /// `press` is told whether the aircraft is well away from both ships.
    fn play(skill: u8, seed: u64, press: impl Fn(&World, &mut Input, bool)) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() {
            assert!(world.time < 900.0, "skill {skill}, seed {seed}: no end");
            let mut input = world.autopilot();
            let x = world.aircraft.pos.x;
            let away = x > 1_500.0 && x < FINISH - 1_500.0;
            press(&world, &mut input, away);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Landed,
            score: world.score,
        }
    }

    fn steady(skill: u8, seed: u64) -> Game {
        play(skill, seed, |_, _, _| {})
    }

    #[test]
    fn hiding_at_the_top_of_the_sky_does_not_pay() {
        let hide = |skill, seed| {
            play(skill, seed, |_, input, away| {
                input.cannon = false;
                input.bomb = false;
                if away {
                    input.climb = 1.0;
                }
            })
        };
        does_not_pay("hiding", 1..=5, 0.1, hide, steady);
    }

    /// It may get a beginner home, but with next to nothing to show for it.
    #[test]
    fn flying_past_everything_scores_next_to_nothing() {
        for skill in 1..=5 {
            let total = |play: &dyn Fn(u64) -> Game| -> u32 {
                (1..=SEEDS).map(|seed| play(seed).score).sum()
            };
            let peaceful = total(&|seed| {
                play(skill, seed, |_, input, _| {
                    input.cannon = false;
                    input.bomb = false;
                })
            });
            let fair = total(&|seed| steady(skill, seed));
            assert!(peaceful * 5 < fair, "skill {skill}: {peaceful} of {fair}");
        }
    }

    /// From skill 3, where ammunition runs out.
    #[test]
    fn holding_course_with_the_trigger_down_does_not_pay() {
        let spray = |skill, seed| {
            play(skill, seed, |world, input, away| {
                if away {
                    input.climb = 0.0;
                    input.throttle = 0.0;
                    input.cannon = true;
                    input.bomb = ((world.time * 4.0) as u32).is_multiple_of(2);
                }
            })
        };
        does_not_pay("holding course", 3..=5, 0.4, spray, steady);
    }
}

mod plate {
    use super::*;
    use clean_plate::{Input, Phase, World};

    const LONGEST: f32 = 3_600.0;

    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_over() && world.time < LONGEST {
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    fn steady(skill: u8, seed: u64) -> Game {
        play(skill, seed, World::autopilot)
    }

    fn firing(world: &World, across: f32, upward: f32) -> Input {
        Input {
            across,
            upward,
            fire: true,
            tap: ((world.time * 60.0) as u32).is_multiple_of(8),
        }
    }

    #[test]
    fn doing_nothing_does_not_pay() {
        let idle = |skill, seed| play(skill, seed, |_| Input::default());
        does_not_pay("doing nothing", 1..=5, 0.5, idle, steady);
    }

    #[test]
    fn firing_from_a_corner_or_on_the_move_does_not_pay() {
        let corner = |skill, seed| play(skill, seed, |world| firing(world, -1.0, -1.0));
        does_not_pay("the corner", 1..=5, 0.25, corner, steady);

        let sweeping = |skill, seed| {
            play(skill, seed, |world| {
                firing(world, sweep(world.time, 0.5), 0.0)
            })
        };
        does_not_pay("sweeping", 1..=5, 0.25, sweeping, steady);
    }

    #[test]
    fn standing_still_and_firing_does_not_pay_once_past_the_easy_skills() {
        let stand = |skill, seed| play(skill, seed, |world| firing(world, 0.0, 0.0));
        does_not_pay("standing", 3..=5, 0.25, stand, steady);
    }

    /// Its vegetables run out and its treats lose their worth, whether they are shot or not.
    #[test]
    fn leaving_the_cake_standing_stops_paying() {
        let mut left_standing = 0;
        for seed in 1..=SEEDS {
            let mut world = World::new(1, seed);
            let mut settled = None;
            while !world.is_over() && world.time < LONGEST {
                let mut input = world.autopilot();
                if world.phase == Phase::Cake {
                    input = if seed % 2 == 0 {
                        Input::default()
                    } else {
                        firing(&world, -1.0, -1.0)
                    };
                    // Two minutes of vegetables, and one to clear the table.
                    if world.course_time > 180.0 && settled.is_none() {
                        settled = Some(world.score);
                    }
                }
                world.step(&input, DT);
                world.take_events();
            }
            if let Some(settled) = settled {
                left_standing += 1;
                assert_eq!(settled, world.score, "seed {seed}");
            }
        }
        assert!(left_standing >= SEEDS / 2, "only {left_standing} waited");
    }
}

mod brick {
    use super::*;
    use brick_bounce::autopilot::Player;
    use brick_bounce::{Input, Phase, World};

    fn play(skill: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() {
            assert!(world.time < 1_800.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    /// At skill 1 the bat is wide enough for luck to win now and then.
    #[test]
    fn a_bat_that_does_not_follow_the_ball_does_not_pay_after_skill_1() {
        let steady = |skill, seed| {
            let mut player = Player::steady(skill, seed);
            play(skill, seed, |world| player.decide(world))
        };
        let steer = |steer| Input {
            steer,
            pointer: None,
            launch: true,
        };
        let still = |skill, seed| play(skill, seed, |_| steer(0.0));
        does_not_pay("standing still", 2..=5, 0.25, still, steady);

        let wall = |skill, seed| play(skill, seed, |_| steer(-1.0));
        does_not_pay("the left wall", 2..=5, 0.25, wall, steady);

        let sweeping = |skill, seed| play(skill, seed, |world| steer(sweep(world.time, 0.7)));
        does_not_pay("sweeping", 2..=5, 0.35, sweeping, steady);
    }
}

mod rocket {
    use super::*;
    use word_rocket::{Input, Mark, Phase, World};

    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        for _ in 0..60 * 60 * 50 {
            if world.is_finished() {
                return Game {
                    won: world.phase == Phase::Won,
                    score: world.score,
                };
            }
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        panic!("skill {skill}, seed {seed}: no end");
    }

    /// Below skill 3 there are guesses enough for a child who does not know the word.
    #[test]
    fn guessing_without_reading_does_not_pay_from_skill_3() {
        for letters in ["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "ETAOINSRHLDCUMFPGWYBVKXJQZ"] {
            let recite = |skill, seed| {
                play(skill, seed, |world| {
                    let next = letters.bytes().find(|&l| world.mark(l) == Mark::Fresh);
                    Input {
                        guess: next.filter(|_| world.phase == Phase::Guessing),
                        ..Input::default()
                    }
                })
            };
            let steady = |skill, seed| play(skill, seed, World::autopilot);
            does_not_pay(letters, 3..=5, 0.3, recite, steady);
        }
    }
}

mod moon {
    use super::*;
    use moon_guard::{Input, Phase, World};

    fn play(skill: u8, seed: u64, press: impl Fn(&World, f32) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        let mut time = 0.0;
        while !world.is_finished() {
            assert!(time < 7_200.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world, time);
            world.step(&input, DT);
            world.take_events();
            time += DT;
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    fn steady(skill: u8, seed: u64) -> Game {
        play(skill, seed, |world, _| world.autopilot())
    }

    fn firing(across: f32) -> Input {
        Input { across, fire: true }
    }

    /// Bonus ships used to bring a parked cannon spare ones, and points, for ever.
    #[test]
    fn a_parked_cannon_does_not_pay() {
        let stand = |skill, seed| play(skill, seed, |_, _| firing(0.0));
        does_not_pay("standing", 1..=5, 0.5, stand, steady);

        let corner = |skill, seed| play(skill, seed, |_, _| firing(-1.0));
        does_not_pay("the corner", 1..=5, 0.8, corner, steady);
    }

    #[test]
    fn sweeping_from_side_to_side_does_not_pay_after_skill_1() {
        let sweeping = |skill, seed| play(skill, seed, |_, time| firing(sweep(time, 0.35)));
        does_not_pay("sweeping", 2..=5, 0.8, sweeping, steady);
    }
}

mod gems {
    use super::*;
    use gem_drop::{Input, World};

    fn play(skill: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() {
            assert!(world.time < 3_600.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.is_won(),
            score: world.score,
        }
    }

    /// Skills 1 and 2 let a small child through who takes whatever swap they see.
    #[test]
    fn taking_any_swap_at_all_does_not_pay_from_skill_3() {
        let any = |skill, seed| {
            let mut steps = 0;
            play(skill, seed, |world| {
                steps += 1;
                if steps % 40 == 0 {
                    world.rambler()
                } else {
                    Input::default()
                }
            })
        };
        let steady = |skill, seed| play(skill, seed, |world| world.autopilot(0.5));
        does_not_pay("any swap", 3..=5, 0.75, any, steady);
    }
}

mod cannon {
    use super::*;
    use castle_cannon::autopilot::Player;
    use castle_cannon::{Input, Phase, World};

    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() {
            assert!(world.time < 3_600.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    /// Below skill 3 the flags are big enough for luck to find a few of them.
    #[test]
    fn swinging_the_barrel_about_and_firing_does_not_pay_from_skill_3() {
        let swing = |skill, seed| {
            play(skill, seed, |world| Input {
                raise: sweep(world.time, 0.41),
                push: sweep(world.time, 0.17),
                aim: None,
                fire: world.phase_time > 1.0,
            })
        };
        let steady = |skill, seed| {
            let player = Player::steady(skill, seed);
            play(skill, seed, |world| player.decide(world))
        };
        does_not_pay("swinging", 3..=5, 0.4, swing, steady);
    }
}

mod legion {
    use super::*;
    use legion_bridge::autopilot::Player;
    use legion_bridge::{Input, Phase, World};

    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        let mut time = 0.0;
        while !world.is_finished() {
            assert!(time < 3_600.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
            time += DT;
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    #[test]
    fn giving_every_sum_the_same_answer_does_not_pay() {
        for digit in [2, 5, 9] {
            let same = |skill, seed| {
                play(skill, seed, |world| Input {
                    digit: world.typed().is_empty().then_some(digit),
                    enter: !world.typed().is_empty(),
                    ..Input::default()
                })
            };
            let steady = |skill, seed| {
                let player = Player::steady(skill, seed);
                play(skill, seed, |world| player.decide(world))
            };
            does_not_pay("one answer", 1..=5, 0.3, same, steady);
        }
    }
}

mod river {
    use super::*;
    use river_hop::autopilot::Player;
    use river_hop::{Hop, Input, Phase, World};

    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() {
            assert!(world.time < 3_600.0, "skill {skill}, seed {seed}: no end");
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    /// Up as fast as it will go, with a step to one side now and then.
    #[test]
    fn hopping_without_looking_does_not_pay() {
        let blind = |skill, seed| {
            play(skill, seed, |world| {
                let hop = match world.hops % 7 {
                    5 if sweep(world.time, 0.3) > 0.0 => Hop::Left,
                    5 => Hop::Right,
                    _ => Hop::Up,
                };
                Input { hop: Some(hop) }
            })
        };
        let steady = |skill, seed| {
            let player = Player::steady(skill, seed);
            play(skill, seed, |world| player.decide(world))
        };
        does_not_pay("hopping blind", 1..=5, 0.4, blind, steady);
    }
}

mod robot {
    use super::*;
    use robot_orders::autopilot::Player;
    use robot_orders::{Edit, Input, Phase, World};

    /// Gives up after ten minutes, as skill 1 lets anyone go on for ever.
    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() && world.time < 600.0 {
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    /// Orders written without a look at the room, and GO after every few.
    #[test]
    fn writing_any_old_orders_does_not_pay_from_skill_2() {
        let guess = |skill, seed| {
            play(skill, seed, |world| {
                let beat = (world.time * 10.0) as usize;
                let orders = world.orders();
                let edit = match beat % 6 {
                    0 => Edit::Go,
                    n => Edit::Add(orders[(beat / 6 * 7 + n * n) % orders.len()]),
                };
                Input { edit: Some(edit) }
            })
        };
        let steady = |skill, seed| {
            let player = Player::steady(skill, seed);
            play(skill, seed, |world| player.decide(world))
        };
        does_not_pay("guessing", 2..=5, 0.3, guess, steady);
    }
}

mod tiles {
    use super::*;
    use tile_palace::autopilot::Player;
    use tile_palace::{Input, Phase, Way, World};

    /// Gives up after ten minutes, as skills 1 and 2 let anyone go on for ever.
    fn play(skill: u8, seed: u64, press: impl Fn(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() && world.time < 600.0 {
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    fn steady(skill: u8, seed: u64) -> Game {
        let player = Player::steady(skill, seed);
        play(skill, seed, |world| player.decide(world))
    }

    #[test]
    fn sliding_the_tiles_round_and_round_does_not_pay() {
        let ways = [Way::Up, Way::Left, Way::Down, Way::Right];
        let stir = |skill, seed| {
            play(skill, seed, |world| Input {
                slide: Some(ways[(world.time * 8.0) as usize % 4]),
                ..Input::default()
            })
        };
        does_not_pay("stirring", 1..=5, 0.2, stir, steady);
    }

    /// Anyone may finish by hints alone, which is what they are for. It must not score well.
    #[test]
    fn doing_only_what_the_hints_say_scores_little_from_skill_3() {
        for skill in 3..=5 {
            let total = |play: &dyn Fn(u64) -> Game| -> u32 {
                (1..=SEEDS).map(|seed| play(seed).score).sum()
            };
            let led = total(&|seed| {
                play(skill, seed, |world| Input {
                    click: world.hint,
                    hint: world.hint.is_none(),
                    ..Input::default()
                })
            });
            let fair = total(&|seed| steady(skill, seed));
            assert!(led * 2 < fair, "skill {skill}: {led} of {fair}");
        }
    }
}

mod cheese {
    use super::*;
    use moon_cheese::autopilot::Player;
    use moon_cheese::{Input, Phase, World};

    fn play(skill: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> Game {
        let mut world = World::new(skill, seed);
        while !world.is_finished() && world.time < 1_800.0 {
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        Game {
            won: world.phase == Phase::Won,
            score: world.score,
        }
    }

    fn steady(skill: u8, seed: u64) -> Game {
        let mut player = Player::steady(skill, seed);
        play(skill, seed, |world| player.decide(world))
    }

    /// Spinning on the spot at skill 1 is in Moon Cheese's own tests.
    #[test]
    fn flying_straight_on_with_the_trigger_down_does_not_pay() {
        let charge = |skill, seed| {
            play(skill, seed, |_| Input {
                turn: 0.0,
                thrust: true,
                fire: true,
            })
        };
        // A small child who does only this gets something for it, but never wins.
        does_not_pay("charging", 1..=1, 0.5, charge, steady);
        does_not_pay("charging", 2..=5, 0.3, charge, steady);
    }

    #[test]
    fn swinging_to_and_fro_with_the_trigger_down_does_not_pay() {
        let swing = |skill, seed| {
            play(skill, seed, |world| Input {
                turn: sweep(world.time, 1.0),
                thrust: false,
                fire: true,
            })
        };
        does_not_pay("swinging", 2..=5, 0.3, swing, steady);
    }
}
