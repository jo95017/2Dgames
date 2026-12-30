//! The window's loop, the same for every game.

use std::ffi::OsString;
use std::path::Path;
use std::time::Instant;

use macroquad::prelude::*;

use super::blackbox::{self, Doing};
use super::ink::Ink;
use super::options::Options;
use super::scores;
use super::stage::{self, Stage};
use super::stats::Stats;

/// What the window should do after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wish {
    Nothing,
    FullScreen(bool),
    Quit,
}

/// A game, as the window sees it.
pub trait Show {
    /// Answers the player and runs the steps due this frame. `pointer` is the mouse's place
    /// in the picture.
    fn update(&mut self, pointer: Vec2, steps: u32) -> Wish;

    /// How far to move the scene for a shake.
    fn shake(&self) -> Vec2 {
        Vec2::ZERO
    }

    /// Draws the scene, which shakes.
    fn draw_scene(&self, ink: &mut Ink);

    /// Draws the words and instruments, which hold still.
    fn draw_front(&self, ink: &mut Ink);
}

/// Opens a window and runs a game in it until the player leaves. `folder` names where the
/// game keeps its scores, and notes of its crashes. `icon` is a PNG. `finish` makes the
/// material that copies the picture to the window, for a game that has one.
pub fn run<S: Show + 'static>(
    title: &str,
    folder: &str,
    icon: &[u8],
    options: Options,
    finish: fn() -> Option<Material>,
    open: fn(&Options) -> Result<S, String>,
) {
    // The window library panics when there is nowhere to open a window.
    if cfg!(target_os = "linux") && !has_desktop(|name| std::env::var_os(name)) {
        eprintln!("{title}: there is no desktop to open a window on. Start it from the desktop.");
        std::process::exit(1);
    }

    if !options.is_test()
        && let Some(folder) = scores::data_folder(folder)
    {
        blackbox::start(title, &folder);
    }

    let name = title.to_owned();
    macroquad::Window::from_config(stage::window_conf(title, icon, &options), async move {
        if let Err(error) = play(options, finish, open).await {
            eprintln!("{name}: {error}");
            std::process::exit(1);
        }
    });
}

/// Whether a Linux desktop can be found, given a way to read the environment. Wayland's own
/// default is tried too, because a terminal from elsewhere can reach a desktop through it.
fn has_desktop(variable: impl Fn(&str) -> Option<OsString>) -> bool {
    let set = |name| variable(name).filter(|value| !value.is_empty());
    ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"]
        .into_iter()
        .any(|name| set(name).is_some())
        || set("XDG_RUNTIME_DIR")
            .is_some_and(|folder| Path::new(&folder).join("wayland-0").exists())
}

async fn play<S: Show>(
    options: Options,
    finish: fn() -> Option<Material>,
    open: fn(&Options) -> Result<S, String>,
) -> Result<(), String> {
    let mut stage = Stage::new(&options, finish());
    let mut ink = Ink::new(options.render_scale);
    let mut show = open(&options)?;
    let mut stats = Stats::default();

    loop {
        let steps = stage.steps();
        let started = Instant::now();
        blackbox::note(Doing::Playing);
        let wish = show.update(stage::pointer(), steps);
        let updated = Instant::now();

        blackbox::note(Doing::Drawing);
        set_camera(&stage.camera(show.shake()));
        Ink::fresh_buffers();
        clear_background(BLACK);
        show.draw_scene(&mut ink);
        ink.flush();

        set_camera(&stage.camera(Vec2::ZERO));
        Ink::fresh_buffers();
        show.draw_front(&mut ink);
        ink.flush();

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
        blackbox::note(Doing::Window);
        next_frame().await;
    }

    if options.stats {
        println!("{stats}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_is_found_by_its_variables_or_its_usual_socket() {
        let with = |name: &'static str, value: &str| {
            let value = OsString::from(value);
            has_desktop(move |asked| (asked == name).then(|| value.clone()))
        };
        assert!(!has_desktop(|_| None));
        assert!(!with("DISPLAY", ""));
        assert!(with("DISPLAY", ":0"));
        assert!(with("WAYLAND_DISPLAY", "wayland-1"));

        let folder = std::env::temp_dir().join(format!("no-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.to_str().unwrap();
        let before = with("XDG_RUNTIME_DIR", path);
        std::fs::write(folder.join("wayland-0"), "").unwrap();
        let after = with("XDG_RUNTIME_DIR", path);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((before, after), (false, true));
    }
}
