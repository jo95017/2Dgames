//! How much work a frame is, for `--stats`.

use std::fmt;
use std::time::Duration;

#[derive(Debug, Default)]
pub struct Stats {
    frames: u32,
    steps: u32,
    updating: Duration,
    drawing: Duration,
    slowest_draw: Duration,
    most_batches: usize,
    most_corners: usize,
}

impl Stats {
    /// Adds a frame: time spent on the rules and on building the picture, simulation
    /// steps run, and the batches and corners sent to the GPU.
    pub fn record(
        &mut self,
        updating: Duration,
        drawing: Duration,
        steps: u32,
        batches: usize,
        corners: usize,
    ) {
        self.frames += 1;
        self.steps += steps;
        self.updating += updating;
        self.drawing += drawing;
        self.slowest_draw = self.slowest_draw.max(drawing);
        self.most_batches = self.most_batches.max(batches);
        self.most_corners = self.most_corners.max(corners);
    }
}

impl fmt::Display for Stats {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let average =
            |total: Duration, count: u32| total.as_secs_f64() * 1000.0 / f64::from(count.max(1));
        write!(
            out,
            "{} frames, {} steps: {:.3} ms CPU a step, {:.3} ms to draw a frame ({:.3} at worst), \
             at most {} shape batches and {} corners a frame",
            self.frames,
            self.steps,
            average(self.updating, self.steps),
            average(self.drawing, self.frames),
            self.slowest_draw.as_secs_f64() * 1000.0,
            self.most_batches,
            self.most_corners,
        )
    }
}
