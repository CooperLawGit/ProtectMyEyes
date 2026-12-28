use crate::settings::Settings;
use std::time::{Duration, Instant};

enum Phase {
    Work(Instant),
    Break { start: Instant, automatic: bool },
    Locked,
}

pub struct Clock {
    phase: Phase,
    pub skips: u32,
}

impl Clock {
    pub fn new(start: Instant) -> Self {
        Self {
            phase: Phase::Work(start),
            skips: 0,
        }
    }

    pub fn lock(&mut self) {
        self.phase = Phase::Locked;
    }

    pub fn locked(&self) -> bool {
        matches!(self.phase, Phase::Locked)
    }

    pub fn reset(&mut self, now: Instant) {
        self.phase = Phase::Work(now);
    }

    pub fn on_break(&self) -> bool {
        matches!(self.phase, Phase::Break { .. })
    }

    pub fn remaining(&self, now: Instant, settings: &Settings) -> Duration {
        let (start, seconds) = match self.phase {
            Phase::Locked => return Duration::MAX,
            Phase::Work(start) => (start, settings.work_minutes * 60.),
            Phase::Break { start, .. } => (start, settings.break_seconds),
        };
        Duration::from_secs_f64(seconds).saturating_sub(now.duration_since(start))
    }

    pub fn begin(&mut self, start: Instant, automatic: bool) -> bool {
        if !matches!(self.phase, Phase::Work(_)) {
            return false;
        }
        self.phase = Phase::Break { start, automatic };
        true
    }

    pub fn finish(&mut self, now: Instant, settings: &Settings) {
        if let Phase::Break { automatic, .. } = self.phase {
            if automatic {
                self.skips = if self.remaining(now, settings).is_zero() {
                    0
                } else {
                    self.skips.saturating_add(1)
                };
            }
            self.reset(now);
        }
    }
}
