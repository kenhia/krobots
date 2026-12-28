//! Playback: pause, single step and speed (WI 5575). Plain arithmetic over
//! frame times, so it is tested without a window.

/// Ticks a second at normal speed (reference configuration: "The viewer
/// plays 20 ticks a second at normal speed").
pub const TICKS_PER_SECOND: f64 = 20.0;

/// The speeds on offer, as multiples of normal.
pub const SPEEDS: [f64; 6] = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

/// At most this many ticks are played in one frame, however many are owed:
/// a slow frame then slows the segment instead of snowballing.
pub const MAX_TICKS_A_FRAME: u32 = 64;

/// A speed for the screen: "½×", "1×", "16×".
pub fn speed_label(speed: f64) -> String {
    if speed == 0.5 {
        "½×".to_string()
    } else {
        format!("{speed}×")
    }
}

/// The playback clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    /// Index into [`SPEEDS`].
    pub speed: usize,
    pub paused: bool,
    /// Fractional ticks owed.
    owed: f64,
    /// Single steps asked for while paused.
    steps: u32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            speed: 1,
            paused: false,
            owed: 0.0,
            steps: 0,
        }
    }
}

impl Clock {
    /// The current multiple of normal speed.
    pub fn speed(&self) -> f64 {
        SPEEDS[self.speed]
    }

    /// Picks a speed by its multiple; false if it is not on offer.
    pub fn set_speed(&mut self, speed: f64) -> bool {
        match SPEEDS.iter().position(|s| *s == speed) {
            Some(i) => {
                self.speed = i;
                true
            }
            None => false,
        }
    }

    pub fn faster(&mut self) {
        self.speed = (self.speed + 1).min(SPEEDS.len() - 1);
    }

    pub fn slower(&mut self) {
        self.speed = self.speed.saturating_sub(1);
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.owed = 0.0;
    }

    pub fn pause(&mut self) {
        self.paused = true;
        self.owed = 0.0;
    }

    /// One tick, and pause.
    pub fn single_step(&mut self) {
        self.pause();
        self.steps += 1;
    }

    /// The whole ticks to play for a frame of `dt` seconds.
    pub fn ticks_for(&mut self, dt: f64) -> u32 {
        if self.paused {
            return std::mem::take(&mut self.steps);
        }
        let dt = if dt > 0.0 { dt } else { 0.0 };
        self.owed += dt * TICKS_PER_SECOND * self.speed();
        let whole = self.owed.floor();
        self.owed -= whole;
        (whole as u32).min(MAX_TICKS_A_FRAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_speed_is_twenty_ticks_a_second() {
        let mut c = Clock::default();
        let total: u32 = (0..60).map(|_| c.ticks_for(1.0 / 60.0)).sum();
        assert!((19..=20).contains(&total), "{total}");
    }

    #[test]
    fn speeds_scale_the_rate() {
        let mut c = Clock::default();
        assert!(c.set_speed(0.5));
        assert_eq!(c.ticks_for(1.0), 10);
        assert!(c.set_speed(4.0));
        assert_eq!(c.ticks_for(0.5), 40);
        assert!(!c.set_speed(3.0));
        c.faster();
        c.faster();
        c.faster();
        assert_eq!(c.speed(), 16.0);
        for _ in 0..10 {
            c.slower();
        }
        assert_eq!(c.speed(), 0.5);
        assert_eq!(speed_label(0.5), "½×");
        assert_eq!(speed_label(16.0), "16×");
    }

    #[test]
    fn a_slow_frame_is_capped() {
        let mut c = Clock::default();
        c.set_speed(16.0);
        assert_eq!(c.ticks_for(10.0), MAX_TICKS_A_FRAME);
    }

    #[test]
    fn paused_plays_only_single_steps() {
        let mut c = Clock::default();
        c.toggle_pause();
        assert_eq!(c.ticks_for(1.0), 0);
        c.single_step();
        c.single_step();
        assert!(c.paused);
        assert_eq!(c.ticks_for(1.0), 2);
        assert_eq!(c.ticks_for(1.0), 0);
        c.toggle_pause();
        assert_eq!(c.ticks_for(0.1), 2);
    }
}
