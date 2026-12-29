//! How much work a frame is, for `--stats`.

use std::fmt;
use std::time::{Duration, Instant};

/// Frames left out of the timing while the window and the graphics card start up.
const WARM_UP: u32 = 30;

/// A gap longer than this between frames is one a player can see, at 60 a second.
const LATE: Duration = Duration::from_millis(25);

#[derive(Debug, Default)]
pub struct Stats {
    frames: u32,
    steps: u32,
    updating: Duration,
    drawing: Duration,
    slowest_draw: Duration,
    most_batches: usize,
    most_corners: usize,
    last_frame: Option<Instant>,
    /// Gaps between frames: how many, their total, the longest, and how many were late.
    gaps: u32,
    waiting: Duration,
    longest_gap: Duration,
    late: u32,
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
        let now = Instant::now();
        if let Some(last) = self.last_frame.replace(now)
            && self.frames > WARM_UP
        {
            self.record_gap(now - last);
        }
        self.steps += steps;
        self.updating += updating;
        self.drawing += drawing;
        self.slowest_draw = self.slowest_draw.max(drawing);
        self.most_batches = self.most_batches.max(batches);
        self.most_corners = self.most_corners.max(corners);
    }

    fn record_gap(&mut self, gap: Duration) {
        self.gaps += 1;
        self.waiting += gap;
        self.longest_gap = self.longest_gap.max(gap);
        self.late += u32::from(gap > LATE);
    }

    fn frames_a_second(&self) -> f64 {
        f64::from(self.gaps) / self.waiting.as_secs_f64().max(f64::EPSILON)
    }
}

impl fmt::Display for Stats {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let average =
            |total: Duration, count: u32| total.as_secs_f64() * 1000.0 / f64::from(count.max(1));
        writeln!(
            out,
            "{:.1} frames a second, {} of {} late, longest gap {:.0} ms",
            self.frames_a_second(),
            self.late,
            self.gaps,
            self.longest_gap.as_secs_f64() * 1000.0,
        )?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_frame_shows_in_the_rate_and_the_late_count() {
        let mut stats = Stats::default();
        for _ in 0..8 {
            stats.record_gap(Duration::from_millis(10));
        }
        stats.record_gap(Duration::from_millis(120));

        assert!((stats.frames_a_second() - 45.0).abs() < 0.01);
        assert_eq!((stats.late, stats.gaps), (1, 9));
        assert!(stats.to_string().contains("longest gap 120 ms"));
    }

    #[test]
    fn nothing_recorded_is_no_frames_a_second() {
        assert_eq!(Stats::default().frames_a_second(), 0.0);
    }
}
