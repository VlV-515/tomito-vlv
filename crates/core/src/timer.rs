//! The Pomodoro cycle.
//!
//! The timer keeps the moment when the phase ends instead of counting seconds, so a late tick or a
//! sleep never delays it. Callers pass the time, in milliseconds of any clock that never goes back.

use serde::{Deserialize, Serialize};

use crate::settings::{Quantity, Settings, Toggle};

/// A part of the cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Focused work.
    Session,
    /// The usual break.
    ShortBreak,
    /// The break after several sessions.
    LongBreak,
}

impl Phase {
    /// Every phase.
    pub const ALL: [Self; 3] = [Self::Session, Self::ShortBreak, Self::LongBreak];
}

/// What must happen to the timer window after an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowEffect {
    /// Leave it as it is.
    None,
    /// Bring it to the front.
    Show,
    /// Close it.
    Hide,
}

/// The timer at one moment, as the interface receives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Current phase.
    pub phase: Phase,
    /// Whether time is running.
    pub running: bool,
    /// Whether the phase started and did not end, running or not.
    pub started: bool,
    /// Milliseconds until the phase ends.
    pub remaining_ms: u64,
    /// Length of the phase.
    pub total_ms: u64,
    /// Sessions completed since the app opened.
    pub completed: u32,
}

/// The state of the cycle.
///
/// ```
/// use tomito_core::{Phase, Settings, Timer};
/// let settings = Settings::default();
/// let mut timer = Timer::new(&settings);
/// timer.start(0);
/// assert_eq!(timer.seconds_left(1_000), 24 * 60 + 59);
/// assert_eq!(timer.tick(25 * 60_000, &settings), Some(Phase::Session));
/// assert_eq!(timer.phase(), Phase::ShortBreak);
/// ```
#[derive(Clone, Debug)]
pub struct Timer {
    phase: Phase,
    completed: u32,
    /// Length of this phase. Changing the preferences does not alter a phase that started.
    total_ms: u64,
    /// Time left when it is not running.
    left_ms: u64,
    /// When the phase ends, while running.
    ends_at: Option<u64>,
}

impl Timer {
    /// A session ready to start.
    pub fn new(settings: &Settings) -> Self {
        let total_ms = settings.duration_ms(Phase::Session);
        Self { phase: Phase::Session, completed: 0, total_ms, left_ms: total_ms, ends_at: None }
    }

    /// Current phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether time is running.
    pub fn is_running(&self) -> bool {
        self.ends_at.is_some()
    }

    /// Sessions completed since the app opened.
    pub fn completed(&self) -> u32 {
        self.completed
    }

    /// Milliseconds until the phase ends.
    pub fn remaining_ms(&self, now: u64) -> u64 {
        self.ends_at.map_or(self.left_ms, |end| end.saturating_sub(now))
    }

    /// Whole seconds to show. A phase shows its full length until its first second passes.
    pub fn seconds_left(&self, now: u64) -> u64 {
        self.remaining_ms(now).div_ceil(1000)
    }

    /// The timer as the interface receives it.
    pub fn snapshot(&self, now: u64) -> Snapshot {
        Snapshot {
            phase: self.phase,
            running: self.is_running(),
            started: self.is_running() || self.left_ms < self.total_ms,
            remaining_ms: self.remaining_ms(now),
            total_ms: self.total_ms,
            completed: self.completed,
        }
    }

    /// Starts or resumes.
    pub fn start(&mut self, now: u64) {
        if self.ends_at.is_none() {
            self.ends_at = Some(now + self.left_ms);
        }
    }

    /// Pauses, keeping the time left.
    pub fn pause(&mut self, now: u64) {
        self.left_ms = self.remaining_ms(now);
        self.ends_at = None;
    }

    /// Starts, pauses or resumes.
    pub fn toggle(&mut self, now: u64) {
        if self.is_running() {
            self.pause(now);
        } else {
            self.start(now);
        }
    }

    /// Pauses and returns to the start of the phase.
    pub fn stop(&mut self, settings: &Settings) {
        self.ends_at = None;
        self.reset(settings);
    }

    /// Returns to the start of the phase without pausing.
    pub fn restart(&mut self, now: u64, settings: &Settings) {
        self.reset(settings);
        if self.is_running() {
            self.ends_at = Some(now + self.total_ms);
        }
    }

    /// Goes to the next phase. A skipped session does not count, so it never earns a long break.
    pub fn skip(&mut self, now: u64, settings: &Settings) {
        self.advance(now, settings, Phase::ShortBreak);
    }

    /// Ends the phase if its time is over, and tells which one ended.
    pub fn tick(&mut self, now: u64, settings: &Settings) -> Option<Phase> {
        if self.ends_at.is_none_or(|end| now < end) {
            return None;
        }
        let finished = self.phase;
        let mut rest = Phase::ShortBreak;
        if finished == Phase::Session {
            self.completed += 1;
            if self.completed.is_multiple_of(settings.quantity(Quantity::LongBreakEvery)) {
                rest = Phase::LongBreak;
            }
        }
        self.advance(now, settings, rest);
        Some(finished)
    }

    /// Applies new preferences: only a phase that has not started takes a new length.
    pub fn settings_changed(&mut self, settings: &Settings) {
        if self.ends_at.is_none() && self.left_ms == self.total_ms {
            self.reset(settings);
        }
    }

    fn reset(&mut self, settings: &Settings) {
        self.total_ms = settings.duration_ms(self.phase);
        self.left_ms = self.total_ms;
    }

    fn advance(&mut self, now: u64, settings: &Settings, rest: Phase) {
        let to_break = self.phase == Phase::Session && settings.is_on(Toggle::BreaksEnabled);
        self.phase = if to_break { rest } else { Phase::Session };
        self.stop(settings);
        let auto = if to_break { Toggle::AutoStartBreak } else { Toggle::AutoStartSession };
        if settings.is_on(auto) {
            self.start(now);
        }
    }
}

impl WindowEffect {
    /// After the user starts or resumes the timer.
    pub fn on_start(settings: &Settings) -> Self {
        if settings.is_on(Toggle::HideWhenRunning) {
            Self::Hide
        } else {
            Self::None
        }
    }

    /// After a phase ends. Showing wins over hiding, even if the next phase starts by itself.
    pub fn on_finish(settings: &Settings, next_is_running: bool) -> Self {
        if settings.is_on(Toggle::ShowWhenFinished) {
            Self::Show
        } else if next_is_running {
            Self::on_start(settings)
        } else {
            Self::None
        }
    }
}

/// Seconds as minutes and seconds.
///
/// ```
/// assert_eq!(tomito_core::clock(65), "01:05");
/// assert_eq!(tomito_core::clock(180 * 60), "180:00");
/// ```
pub fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
