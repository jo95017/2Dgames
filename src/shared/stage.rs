//! The window, the fixed-size canvas every game draws on, the game clock and
//! off-screen captures.
//!
//! A game draws in a 1280x720 space with y pointing down. The canvas is a texture,
//! letterboxed to the window, so the same picture can be saved to a file when macOS
//! is not presenting the window.

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

use super::ink::Ink;
use super::options::Options;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;

/// Length of one simulation step, in seconds.
pub const STEP: f32 = 1.0 / 60.0;

/// Longest real time one frame may simulate, so a stall does not snowball.
const MAX_STEPS_PER_FRAME: u32 = 5;

/// Steps per frame while racing towards a capture time.
const CAPTURE_STEPS_PER_FRAME: u32 = 8;

/// Frames drawn before a Linux window goes full screen.
const SETTLED: u32 = 10;

/// Frames to wait for a capture that is still all black before giving up.
const CAPTURE_PATIENCE: u32 = 10;

/// `icon` is the game's icon, as a PNG.
pub fn window_conf(title: &str, icon: &[u8], options: &Options) -> Conf {
    Conf {
        window_title: title.to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: true,
        icon: super::icon::from_png(icon),
        // On Wayland a window that opens full screen gets stuck at its windowed size, so
        // there it opens as a window and `Stage::present` fills the screen soon after.
        fullscreen: options.fullscreen && !cfg!(target_os = "linux"),
        platform: Platform {
            // Raspberry Pi OS runs a Wayland desktop.
            linux_backend: LinuxBackend::WaylandWithX11Fallback,
            swap_interval: Some(1),
            // Captures are made while someone is typing in another window.
            macos_background: options.capture.is_some(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub struct Stage {
    canvas: RenderTarget,
    /// Copies the canvas to the window, for a game that finishes its picture there.
    finish: Option<Material>,
    /// The finished picture, only for captures.
    print: Option<RenderTarget>,
    options: Options,
    unsimulated: f32,
    steps_done: u64,
    next_capture: usize,
    frames_waited: u32,
    frames_shown: u32,
}

impl Stage {
    pub fn new(options: &Options, finish: Option<Material>) -> Self {
        let picture = || {
            let target = render_target(
                (WIDTH * options.render_scale) as u32,
                (HEIGHT * options.render_scale) as u32,
            );
            target.texture.set_filter(FilterMode::Linear);
            target
        };

        Self {
            canvas: picture(),
            finish,
            print: options.capture.is_some().then(picture),
            options: options.clone(),
            unsimulated: 0.0,
            steps_done: 0,
            next_capture: 0,
            frames_waited: 0,
            frames_shown: 0,
        }
    }

    /// Simulation steps of [`STEP`] seconds to run before drawing this frame.
    pub fn steps(&mut self) -> u32 {
        let steps = if self.options.capture.is_some() {
            let due = self.options.capture_at.get(self.next_capture).copied();
            let target = (due.unwrap_or(0.0) / STEP).round() as u64;
            target
                .saturating_sub(self.steps_done)
                .min(u64::from(CAPTURE_STEPS_PER_FRAME)) as u32
        } else {
            self.unsimulated += get_frame_time();
            let whole = (self.unsimulated / STEP) as u32;
            self.unsimulated -= whole as f32 * STEP;
            whole.min(MAX_STEPS_PER_FRAME)
        };

        self.steps_done += u64::from(steps);
        steps
    }

    /// Camera for drawing on the canvas. Shift `offset` for screen shake.
    pub fn camera(&self, offset: Vec2) -> Camera2D {
        Self::camera_on(&self.canvas, offset)
    }

    fn camera_on(target: &RenderTarget, offset: Vec2) -> Camera2D {
        Camera2D {
            zoom: vec2(2.0 / WIDTH, 2.0 / HEIGHT),
            target: vec2(WIDTH, HEIGHT) / 2.0 + offset,
            render_target: Some(target.clone()),
            ..Default::default()
        }
    }

    /// Shows the canvas in the window and saves it when a capture is due. Returns
    /// false once the last capture has been saved.
    pub fn present(&mut self) -> Result<bool, String> {
        self.frames_shown += 1;
        if cfg!(target_os = "linux") && self.options.fullscreen && self.frames_shown == SETTLED {
            set_fullscreen(true);
        }

        if let Some(print) = &self.print {
            set_camera(&Self::camera_on(print, Vec2::ZERO));
            self.copy(Vec2::ZERO, vec2(WIDTH, HEIGHT));
        }

        set_default_camera();
        Ink::fresh_buffers();
        clear_background(BLACK);

        let (corner, size) = letterbox();

        self.copy(corner, size);

        self.capture()
    }

    /// Draws the canvas with its finish.
    fn copy(&self, corner: Vec2, size: Vec2) {
        if let Some(finish) = &self.finish {
            gl_use_material(finish);
        }
        draw_texture_ex(
            &self.canvas.texture,
            corner.x,
            corner.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    fn capture(&mut self) -> Result<bool, String> {
        let (Some(path), Some(print), Some(&time)) = (
            &self.options.capture,
            &self.print,
            self.options.capture_at.get(self.next_capture),
        ) else {
            return Ok(true);
        };

        if (self.steps_done as f32 * STEP) + STEP / 2.0 < time {
            return Ok(true);
        }

        // macroquad submits its draw calls when the frame ends, so the print read here
        // is the previous frame's. Repeat the frame once before reading it.
        self.frames_waited += 1;
        if self.frames_waited == 1 {
            return Ok(true);
        }

        let image = print.texture.get_texture_data();
        if image.get_image_data().iter().all(|p| p[..3] == [0, 0, 0]) {
            return if self.frames_waited > CAPTURE_PATIENCE {
                Err(format!("the frame at {time} s stayed black"))
            } else {
                Ok(true)
            };
        }

        let file = if self.options.capture_at.len() == 1 {
            path.clone()
        } else {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            path.with_file_name(format!("{stem}-{time}.png"))
        };

        save_png(&image, &file)?;
        println!("saved {}", file.display());

        self.frames_waited = 0;
        self.next_capture += 1;
        Ok(self.next_capture < self.options.capture_at.len())
    }
}

/// Where the picture sits in the window: its corner and size.
fn letterbox() -> (Vec2, Vec2) {
    let scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
    let size = vec2(WIDTH, HEIGHT) * scale;
    ((vec2(screen_width(), screen_height()) - size) / 2.0, size)
}

/// The mouse's place in the picture.
pub fn pointer() -> Vec2 {
    let (corner, size) = letterbox();
    (Vec2::from(mouse_position()) - corner) / size * vec2(WIDTH, HEIGHT)
}

/// Writes a canvas image, whose first row is the top of the picture.
fn save_png(image: &Image, file: &std::path::Path) -> Result<(), String> {
    let name = file.to_str().ok_or("the capture path is not valid text")?;

    // `Image::export_png` panics when the file cannot be written, so check first.
    std::fs::File::create(file).map_err(|error| format!("{}: {error}", file.display()))?;

    // It also expects the bottom row first.
    let row = usize::from(image.width) * 4;
    let upside_down = Image {
        bytes: image.bytes.chunks(row).rev().flatten().copied().collect(),
        width: image.width,
        height: image.height,
    };
    upside_down.export_png(name);
    Ok(())
}
