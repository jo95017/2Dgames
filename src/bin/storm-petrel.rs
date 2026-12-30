use retro2d::petrel_view::game::{Game, Show};
use retro2d::petrel_view::sound::Sound;
use retro2d::shared::audio::Audio;
use retro2d::shared::options::Options;
use retro2d::shared::{finish, run};

fn main() {
    run::run(
        "Storm Petrel",
        "storm-petrel",
        include_bytes!("../../packaging/storm-petrel/storm-petrel.png"),
        Options::from_env(),
        finish::load,
        |options| {
            Ok(Show {
                game: Game::new(options)?,
                sound: Sound::new(Audio::load(
                    &retro2d::shared::assets_dir("storm-petrel").join("audio"),
                    options.mute,
                )),
            })
        },
    );
}
