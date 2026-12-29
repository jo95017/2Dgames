use std::time::Instant;

use macroquad::prelude::*;
use retro2d::petrel_view::controls;
use retro2d::petrel_view::finish::Finish;
use retro2d::petrel_view::game::{Game, Wish};
use retro2d::petrel_view::sound::Sound;
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Ink;
use retro2d::shared::options::Options;
use retro2d::shared::stage::{self, Stage};
use retro2d::shared::stats::Stats;

fn main() {
    let options = Options::from_env();
    macroquad::Window::from_config(stage::window_conf("Storm Petrel", &options), async move {
        if let Err(error) = run(options).await {
            eprintln!("storm-petrel: {error}");
            std::process::exit(1);
        }
    });
}

async fn run(options: Options) -> Result<(), String> {
    let mut stage = Stage::new(&options);
    let mut ink = Ink::new();
    let finish = Finish::new();
    let mut game = Game::new(&options)?;
    let mut sound = Sound::new(Audio::load(
        &retro2d::shared::assets_dir("storm-petrel").join("audio"),
        options.mute,
    ));
    let mut stats = Stats::default();

    loop {
        let steps = stage.steps();
        let started = Instant::now();
        let wish = game.update(&controls::read(), steps, &mut sound);
        let updated = Instant::now();

        ink.sharpen(stage.sharpness());
        set_camera(&stage.camera(game.shake()));
        clear_background(BLACK);
        game.draw_scene(&mut ink);
        ink.flush();

        set_camera(&stage.camera(Vec2::ZERO));
        game.draw_front(&mut ink);
        ink.flush();
        finish.draw();

        let (batches, corners) = ink.take_counts();
        stats.record(
            updated - started,
            updated.elapsed(),
            steps,
            batches,
            corners,
        );

        let more = stage.present()?;
        if !more || wish == Wish::Quit {
            break;
        }
        if let Wish::FullScreen(full) = wish {
            set_fullscreen(full);
        }
        next_frame().await;
    }

    if options.stats {
        println!("{stats}");
    }
    Ok(())
}
