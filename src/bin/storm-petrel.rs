use macroquad::prelude::*;
use retro2d::shared::audio::Audio;
use retro2d::shared::options::Options;
use retro2d::shared::stage::{self, Stage};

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
    let mut audio = Audio::load(
        &retro2d::shared::assets_dir("storm-petrel").join("audio"),
        options.mute,
    );
    audio.play_music("music_title", 0.6);
    let mut time = 0.0;
    loop {
        time += stage.steps() as f32 * stage::STEP;
        set_camera(&stage.camera(Vec2::ZERO));
        clear_background(SKYBLUE);
        draw_circle(time * 100.0, 100.0, 40.0, YELLOW);
        draw_rectangle(0.0, 600.0, stage::WIDTH, 120.0, BLUE);
        draw_text("TOP LEFT", 20.0, 40.0, 40.0, BLACK);
        if !stage.present()? {
            return Ok(());
        }
        next_frame().await;
    }
}
