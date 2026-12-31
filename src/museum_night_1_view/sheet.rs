//! Sheets of all the pictures, for whoever draws them: `--screen sheet --at N.5` shows page N.

use macroquad::math::{Vec2, vec2};

use super::guard::{Doing, Guard};
use super::kit::{Brush, DARK};
use super::skeletons::{LAYERS, SKELETONS};
use super::sleepers::{Sleeper, goose};
use super::{MuseumNight, Props};
use crate::museum_night::{Goose, HALLS, Input, Keeper, Phase, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::stage::STEP;

/// Page 0 has every skeleton and page 1 every hall. Pages 2 and 3 have everybody, large and as
/// they are in play. After them come the skeletons one by one, the finished pages, and
/// moments of play.
pub fn draw(ink: &mut Ink, letters: &Lettering, props: &Props, page: usize) {
    ink.rect(-24.0, -24.0, 1_328.0, 768.0, hex(0x1c2470));
    match page {
        0 => {
            for k in 0..HALLS {
                let at = vec2(
                    330.0 + 630.0 * (k % 2) as f32,
                    168.0 + 178.0 * (k / 2) as f32,
                );
                ink.rect(at.x - 300.0, at.y, 600.0, 2.0, DARK);
                skeleton(ink, k, at, 0.42);
            }
        }
        1 => {
            for k in 0..HALLS {
                let at = vec2(4.0 + 426.0 * (k % 3) as f32, 2.0 + 240.0 * (k / 3) as f32);
                props.hall(ink, k + 1, k % 2 == 1, at, 0.33);
            }
        }
        2 | 3 => figures(ink, page == 2),
        4..12 => {
            let it = &SKELETONS[page - 4];
            let size = (1_200.0 / (it.reach.1 - it.reach.0)).min(640.0 / it.reach.2);
            let x = 640.0 - (it.reach.0 + it.reach.1) / 2.0 * size;
            ink.rect(0.0, 690.0, 1_280.0, 3.0, DARK);
            skeleton(ink, page - 4, vec2(x, 690.0), size);
        }
        _ => {
            let game = moment(page - 12);
            game.draw_scene(ink, letters, props);
            game.draw_front(ink, letters, props);
        }
    }
}

fn skeleton(ink: &mut Ink, k: usize, at: Vec2, size: f32) {
    let mut brush = Brush::new(ink, at, Vec2::splat(size));
    for (part, far) in LAYERS {
        (SKELETONS[k].draw)(&mut brush, part, far);
    }
}

fn figures(ink: &mut Ink, large: bool) {
    let (size, edge) = if large { (1.9, 2.5) } else { (0.48, 1.5) };
    let gap = if large { 200.0 } else { 80.0 };
    let all = [
        (Doing::Stand, 0.0),
        (Doing::Walk, 0.1),
        (Doing::Walk, 0.4),
        (Doing::Jump, 0.0),
        (Doing::Fall, 0.0),
        (Doing::Climb, 0.2),
        (Doing::Bonked(1.0), 0.0),
        (Doing::Spun(1.2), 0.0),
        (Doing::Flat(1.0), 0.0),
        (Doing::Asleep, 0.0),
        (Doing::Salute, 0.0),
        (Doing::Cheer, 0.0),
    ];
    for (k, (doing, stride)) in all.into_iter().enumerate() {
        let at = vec2(110.0 + gap * (k % 6) as f32, 230.0 + 230.0 * (k / 6) as f32);
        let mut guard = Guard::new(doing, 0.3);
        guard.stride = stride;
        guard.draw(ink, at, Vec2::splat(size), edge);
    }
    for (which, stride) in [None, Some(0.1), Some(0.4)].into_iter().enumerate() {
        let armour = Sleeper {
            time: 1.0 + which as f32,
            stride,
            which,
        };
        let at = vec2(110.0 + gap * which as f32, 700.0);
        armour.draw(ink, at, Vec2::splat(size * 0.95), edge);
    }
    for (k, honks) in [0.0, 1.0].into_iter().enumerate() {
        let at = vec2(110.0 + gap * (3.2 + k as f32), 700.0);
        goose(ink, at, Vec2::splat(size), 0.3, honks, edge);
    }
}

/// Something worth seeing: the eight finished dinosaurs, and then things that go wrong.
fn moment(which: usize) -> MuseumNight {
    let hall = if which < HALLS {
        which + 1
    } else {
        1 + which % HALLS
    };
    let mut world = World::at_hall(if which < HALLS { 1 } else { 5 }, 1, hall);
    while world.phase == Phase::Arriving {
        world.step(&Input::default(), STEP);
    }
    world.keeper.safe = 0.0;
    let mut steps = 40;
    let mut keys = Keys::default();
    if which < HALLS {
        for bone in &mut world.bones {
            bone.found = true;
        }
        steps = 200;
    } else {
        let door = world.layout().door;
        let middle = vec2(640.0, 560.0);
        match which - HALLS {
            0 => world.keeper.at = world.armours[0].at - vec2(4.0, 0.0),
            1 => {
                world.keeper.at = door + vec2(500.0, 0.0);
                world.goose = Some(Goose::charging(
                    world.keeper.at + vec2(60.0, 0.0),
                    -1.0,
                    200.0,
                ));
                steps = 75;
            }
            2 => {
                // Off the end of the highest floor.
                world.keeper = Keeper::new(vec2(580.0, 220.0));
                steps = 125;
            }
            3 => world.clock = Some(0.1),
            4 => {
                world.keeper.at = door + vec2(700.0, 0.0);
                world.goose = Some(Goose {
                    honking: 1.2,
                    ..Goose::charging(vec2(-40.0, 680.0), 1.0, 200.0)
                });
            }
            5 => {
                world.keeper.at = world.lifts.first().map_or(middle, |lift| lift.at);
                steps = 110;
            }
            6 => {
                world.keeper.at = world.bones[4].at + vec2(-20.0, 20.0);
                keys.across = 1.0;
                steps = 9;
            }
            _ => {
                // From the highest floor, up in front of the gauges.
                world.keeper = Keeper::new(world.bones[0].at + vec2(0.0, 20.0));
                keys.fire = true;
                keys.across = 1.0;
                steps = 20;
            }
        }
    }
    let mut game = MuseumNight::going_on(world, 1);
    game.play(&keys, steps, &mut Audio::silent());
    game
}
