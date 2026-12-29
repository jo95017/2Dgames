//! The window, the fixed-size canvas every game draws on, the game clock and
//! off-screen captures.
//!
//! A game draws in a 1280x720 space with y pointing down, letterboxed to the window. It
//! draws straight into the window, because a Raspberry Pi 5 has no time to store a
//! 1920x1080 picture and copy it. Only a capture or a chosen render scale goes through a
//! canvas texture; captures then work even when macOS is not presenting the window.

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

use super::options::Options;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;

/// Length of one simulation step, in seconds.
pub const STEP: f32 = 1.0 / 60.0;

/// Longest real time one frame may simulate, so a stall does not snowball.
const MAX_STEPS_PER_FRAME: u32 = 5;

/// Steps per frame while racing towards a capture time.
const CAPTURE_STEPS_PER_FRAME: u32 = 8;

/// Canvas pixels for each unit of a capture, unless the player chooses a render scale.
const CAPTURE_SCALE: f32 = 1.5;

/// Frames drawn before a Linux window goes full screen.
const SETTLED: u32 = 10;

/// Frames to wait for a capture that is still all black before giving up.
const CAPTURE_PATIENCE: u32 = 10;

pub fn window_conf(title: &str, options: &Options) -> Conf {
    Conf {
        window_title: title.to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: true,
        // On Wayland a window that opens full screen gets stuck at its windowed size, so
        // there it opens as a window and `Stage::present` fills the screen soon after.
        fullscreen: options.fullscreen && !cfg!(target_os = "linux"),
        platform: Platform {
            // Raspberry Pi OS runs a Wayland desktop.
            linux_backend: LinuxBackend::WaylandWithX11Fallback,
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub struct Stage {
    canvas: Option<RenderTarget>,
    options: Options,
    unsimulated: f32,
    steps_done: u64,
    next_capture: usize,
    frames_waited: u32,
    frames_shown: u32,
}

impl Stage {
    pub fn new(options: &Options) -> Self {
        let scale = options
            .render_scale
            .or(options.capture.is_some().then_some(CAPTURE_SCALE));
        let canvas = scale.map(|scale| {
            let canvas = render_target((WIDTH * scale) as u32, (HEIGHT * scale) as u32);
            canvas.texture.set_filter(FilterMode::Linear);
            canvas
        });

        Self {
            canvas,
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

    /// Camera for drawing the picture. Shift `offset` for screen shake.
    pub fn camera(&self, offset: Vec2) -> Camera2D {
        let place = letterbox(window_pixels());
        let corner = place.point().round().as_ivec2();
        let size = place.size().round().as_ivec2();

        Camera2D {
            zoom: vec2(2.0 / WIDTH, 2.0 / HEIGHT),
            target: vec2(WIDTH, HEIGHT) / 2.0 + offset,
            viewport: self
                .canvas
                .is_none()
                .then_some((corner.x, corner.y, size.x, size.y)),
            render_target: self.canvas.clone(),
            ..Default::default()
        }
    }

    /// Pixels drawn for each unit of the 1280x720 space.
    pub fn sharpness(&self) -> f32 {
        let width = match &self.canvas {
            Some(canvas) => canvas.texture.width(),
            None => letterbox(window_pixels()).w,
        };
        (width / WIDTH).max(0.1)
    }

    /// Ends the frame: shows the canvas, if there is one, and saves it when a capture is
    /// due. Returns false once the last capture has been saved.
    pub fn present(&mut self) -> Result<bool, String> {
        self.frames_shown += 1;
        if cfg!(target_os = "linux") && self.options.fullscreen && self.frames_shown == SETTLED {
            set_fullscreen(true);
        }

        set_default_camera();
        let Some(canvas) = &self.canvas else {
            return Ok(true);
        };
        clear_background(BLACK);

        let place = letterbox(vec2(screen_width(), screen_height()));
        draw_texture_ex(
            &canvas.texture,
            place.x,
            place.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(place.size()),
                ..Default::default()
            },
        );

        self.capture()
    }

    fn capture(&mut self) -> Result<bool, String> {
        let (Some(path), Some(canvas), Some(&time)) = (
            &self.options.capture,
            &self.canvas,
            self.options.capture_at.get(self.next_capture),
        ) else {
            return Ok(true);
        };

        if (self.steps_done as f32 * STEP) + STEP / 2.0 < time {
            return Ok(true);
        }

        // macroquad submits its draw calls when the frame ends, so the canvas read here
        // is the previous frame's. Repeat the frame once before reading it.
        self.frames_waited += 1;
        if self.frames_waited == 1 {
            return Ok(true);
        }

        let image = canvas.texture.get_texture_data();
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

/// Size of the window in real pixels.
fn window_pixels() -> Vec2 {
    vec2(screen_width(), screen_height()) * screen_dpi_scale()
}

/// The largest 1280x720-shaped area in the middle of a window.
fn letterbox(window: Vec2) -> Rect {
    let size = vec2(WIDTH, HEIGHT) * (window / vec2(WIDTH, HEIGHT)).min_element();
    let corner = (window - size) / 2.0;
    Rect::new(corner.x, corner.y, size.x, size.y)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_keeps_its_shape_in_any_window() {
        let place = |width, height| letterbox(vec2(width, height));
        assert_eq!(place(1920.0, 1080.0), Rect::new(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(place(1920.0, 1200.0), Rect::new(0.0, 60.0, 1920.0, 1080.0));
        assert_eq!(place(2560.0, 720.0), Rect::new(640.0, 0.0, 1280.0, 720.0));
    }
}
