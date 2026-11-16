use std::{
    num::Wrapping,
    time::{Duration, Instant},
};

/// The metronome. Does delta time and frame count.
pub struct FrameData {
    delta: Duration,
    frame: Wrapping<u64>,
    fulltime: Duration,
    last_frame: Instant,
}

impl FrameData {
    /// Creates a new FrameInfo with the last_frame set to now.
    pub fn new() -> Self {
        Self {
            delta: Duration::default(),
            frame: Wrapping(0),
            fulltime: Duration::default(),
            last_frame: Instant::now(),
        }
    }
    /// Returns the current delta time.
    #[inline]
    pub fn delta(&self) -> Duration {
        self.delta
    }

    /// Returns the number of frames rendered.
    #[inline]
    pub fn frame_count(&self) -> u64 {
        self.frame.0
    }

    /// Returns the total time passed since frames started being rendered.
    #[inline]
    pub fn full_time(&self) -> Duration {
        self.fulltime
    }

    /// Begins the frame, updating the frame stats.
    pub fn begin_frame(&mut self) {
        self.delta = self.last_frame.elapsed();
        self.last_frame = Instant::now();
        self.frame += 1;
        self.fulltime += self.delta;
    }
}
