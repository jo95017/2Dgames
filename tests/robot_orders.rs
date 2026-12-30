//! Robot Orders' working parts: the lists, the rooms, and the smaller rules of writing.

use retro2d::robot_orders::autopilot::Player;
use retro2d::robot_orders::{
    Door, Edit, Event, Input, LONGEST, Lists, Order, Phase, ROOMS, Room, Skill, Stumble, Way,
    World, spell_out,
};

const DT: f32 = 1.0 / 60.0;

fn ready(level: u8, seed: u64, room: usize) -> World {
    let mut world = World::at_room(level, seed, room);
    while world.phase != Phase::Writing {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

fn edit(world: &mut World, edits: &[Edit]) -> Vec<Event> {
    for &edit in edits {
        world.step(&Input { edit: Some(edit) }, DT);
    }
    world.take_events()
}

fn plain(lists: &Lists) -> Vec<Order> {
    spell_out(lists)
        .into_iter()
        .map(|(_, order)| order)
        .collect()
}

use Order::{Call, End, Forward, Repeat, TurnLeft, TurnRight};

#[test]
fn repeats_and_calls_are_spelt_out_in_order() {
    let lists = [
        vec![
            TurnLeft,
            Repeat(2),
            Forward,
            Repeat(3),
            TurnRight,
            End,
            End,
            Call,
        ],
        vec![Forward, TurnLeft],
    ];
    let turns = [TurnRight; 3];
    let mut wanted = vec![TurnLeft];
    for _ in 0..2 {
        wanted.push(Forward);
        wanted.extend(turns);
    }
    wanted.extend([Forward, TurnLeft]);
    assert_eq!(plain(&lists), wanted);
    let places = spell_out(&lists);
    assert_eq!(places[2].0, (0, 4));
    assert_eq!(places.last().unwrap().0, (1, 1));
}

#[test]
fn a_repeat_without_an_end_goes_on_to_the_end_and_a_stray_end_means_nothing() {
    let open = [vec![Repeat(2), Forward, TurnLeft], vec![]];
    assert_eq!(plain(&open), [Forward, TurnLeft, Forward, TurnLeft]);
    let stray = [vec![Forward, End, TurnLeft], vec![]];
    assert_eq!(plain(&stray), [Forward, TurnLeft]);
}

#[test]
fn no_list_is_too_much_for_the_game() {
    // Nine to the power of twelve, with something inside and with nothing.
    for inside in [vec![Forward], vec![]] {
        let mut list = vec![Repeat(9); 12];
        list.extend(inside.clone());
        let long = plain(&[list, vec![]]).len();
        assert_eq!(long, if inside.is_empty() { 0 } else { LONGEST + 1 });
    }
    // The second list cannot run for ever by calling itself.
    let mut world = ready(5, 1, 1);
    let events = edit(&mut world, &[Edit::Pick(1, 0), Edit::Add(Call)]);
    assert_eq!(events, [Event::Refused]);
}

#[test]
fn a_robot_that_turns_all_day_gets_tired() {
    let mut world = ready(4, 1, 10);
    edit(
        &mut world,
        &[
            Edit::Loop(9),
            Edit::Loop(9),
            Edit::Loop(9),
            Edit::Add(TurnLeft),
            Edit::Go,
        ],
    );
    let mut steps = 0;
    while world.phase == Phase::Running {
        // Hurried along.
        world.step(
            &Input {
                edit: Some(Edit::Go),
            },
            DT,
        );
        steps += 1;
        assert!(steps < 60 * 90, "it never stopped");
    }
    assert_eq!(world.stumble, Stumble::TiredOut);
}

#[test]
fn orders_go_in_and_come_out_at_the_cursor() {
    let mut world = ready(3, 1, 10);
    edit(
        &mut world,
        &[
            Edit::Add(Forward),
            Edit::Add(Forward),
            Edit::Move(-1),
            Edit::Add(TurnLeft),
        ],
    );
    assert_eq!(world.lists[0], [Forward, TurnLeft, Forward]);
    assert_eq!(world.cursor, (0, 2));
    edit(&mut world, &[Edit::Rub, Edit::Move(-9), Edit::Rub]);
    assert_eq!((world.lists[0].len(), world.cursor), (2, (0, 0)));
    edit(&mut world, &[Edit::Move(9), Edit::Rub, Edit::Pick(0, 99)]);
    assert_eq!((world.lists[0].len(), world.cursor), (1, (0, 1)));
}

#[test]
fn a_list_takes_no_more_than_its_spaces() {
    let mut world = ready(4, 1, 1);
    let spaces = world.spaces()[0];
    let events = edit(&mut world, &vec![Edit::Add(Forward); spaces + 1]);
    assert_eq!(world.lists[0].len(), spaces);
    assert_eq!(events.last(), Some(&Event::Refused));
    // A Repeat needs two, for its End.
    edit(&mut world, &[Edit::Rub]);
    assert_eq!(edit(&mut world, &[Edit::Loop(3)]), [Event::Refused]);
}

#[test]
fn a_repeat_comes_with_its_end_and_can_be_changed() {
    let mut world = ready(4, 1, 5);
    edit(
        &mut world,
        &[Edit::Loop(2), Edit::Add(Forward), Edit::Times(5)],
    );
    assert_eq!(world.lists[0], [Repeat(5), Forward, End]);
    assert_eq!(edit(&mut world, &[Edit::Times(1)]), [Event::Refused]);
    edit(&mut world, &[Edit::Move(-9)]);
    assert_eq!(edit(&mut world, &[Edit::Times(4)]), [Event::Refused]);
}

#[test]
fn orders_that_are_not_given_are_refused() {
    let mut world = ready(1, 1, 1);
    for order in [Forward, Repeat(2), End, Call] {
        assert_eq!(edit(&mut world, &[Edit::Add(order)]), [Event::Refused]);
    }
    let cursor = world.cursor;
    edit(
        &mut world,
        &[Edit::Swap, Edit::Pick(1, 0), Edit::Pick(7, 0)],
    );
    assert_eq!(world.cursor, cursor, "there is no second list");
}

#[test]
fn nothing_can_be_written_while_the_robot_runs() {
    let mut world = ready(3, 1, 1);
    edit(&mut world, &[Edit::Add(TurnLeft), Edit::Go]);
    edit(&mut world, &[Edit::Add(Forward), Edit::Rub, Edit::Clear]);
    assert_eq!(world.lists[0], [TurnLeft]);
}

#[test]
fn an_empty_list_costs_no_try() {
    let mut world = ready(3, 1, 1);
    assert_eq!(edit(&mut world, &[Edit::Go]), [Event::Refused]);
    assert_eq!((world.phase, world.failures), (Phase::Writing, 0));
}

#[test]
fn rooms_differ_from_seed_to_seed_and_fit_their_skill() {
    for level in 1..=5 {
        for number in 1..=ROOMS {
            let rooms: Vec<_> = (0..12)
                .map(|seed| World::at_room(level, seed, number).room)
                .collect();
            let kinds = (0..rooms.len())
                .filter(|&i| !rooms[..i].contains(&rooms[i]))
                .count();
            assert!(kinds >= 9, "skill {level}, room {number}: {kinds} of 12");
            let size = Skill::new(level).size;
            assert!(rooms.iter().all(|room| (room.wide, room.tall) == size));
        }
    }
}

#[test]
fn somebody_who_never_gets_it_right_loses_from_skill_2() {
    for level in 2..=5 {
        let player = Player::hopeless(3);
        let mut world = World::new(level, 3);
        while !world.is_finished() {
            assert!(world.time < 3_600.0, "skill {level}: no end");
            let input = player.decide(&world);
            world.step(&input, DT);
        }
        assert_eq!(
            (world.phase, world.batteries),
            (Phase::Lost, 0),
            "skill {level}"
        );
    }
}

#[test]
fn a_door_is_shut_until_its_switch_is_pressed_and_shut_again_for_the_next_try() {
    // Switch, start, door and charger in a row.
    let room = Room {
        wide: 4,
        tall: 1,
        floor: vec![true; 4],
        start: (1, 0),
        facing: Way::Right,
        charger: (3, 0),
        bolts: vec![],
        doors: vec![Door {
            at: (2, 0),
            switch: (0, 0),
        }],
    };
    let mut state = room.state();
    assert_eq!(state.obey(&room, Forward), Err(Stumble::ShutDoor));
    assert_eq!(state.robot.at, (1, 0));
    for order in [
        TurnLeft, TurnLeft, Forward, TurnLeft, TurnLeft, Forward, Forward, Forward,
    ] {
        assert_eq!(state.obey(&room, order), Ok(()));
    }
    assert!(state.is_done(&room));
    assert_eq!(state.obey(&room, Forward), Err(Stumble::Wall));
    assert_eq!(room.state().open, [false]);
}

/// One that writes the same list for ever would hang a capture, or a test.
#[test]
fn every_player_comes_to_an_end() {
    for level in 1..=5 {
        for seed in 1..=60 {
            for player in [Player::steady(level, seed), Player::hopeless(seed)] {
                let mut world = World::new(level, seed);
                let mut tries = 0;
                let mut since = 0.0;
                while !world.is_finished() && tries < 60 {
                    let input = player.decide(&world);
                    world.step(&input, DT);
                    since += DT;
                    if world.take_events().contains(&Event::SetOff) {
                        (tries, since) = (tries + 1, 0.0);
                    }
                    assert!(since < 120.0, "skill {level}, seed {seed}: stuck");
                }
            }
        }
    }
}

#[test]
fn levels_and_rooms_outside_the_game_are_moved_to_the_nearest() {
    assert_eq!(World::at_room(0, 1, 0).skill.level, 1);
    assert_eq!(World::at_room(9, 1, 99).skill.level, 5);
    assert_eq!(World::at_room(1, 1, 0).number, 1);
    assert_eq!(World::at_room(1, 1, 99).number, ROOMS);
}
