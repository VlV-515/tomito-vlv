//! User preferences, with the keys, names and defaults of version 1.

use serde::{Deserialize, Serialize};

use crate::localization::Language;
use crate::timer::Phase;

/// Storage keys of the values that are not a [`Toggle`] or a [`Quantity`].
pub mod keys {
    /// Interface language.
    pub const LANGUAGE: &str = "language";
    /// Interface theme.
    pub const THEME: &str = "theme";
    /// Color of the session.
    pub const ACCENT: &str = "accent";
}

/// Interface theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    /// Follows macOS, the default.
    System,
    /// Ayu light.
    Light,
    /// Ayu dark.
    Dark,
}

impl Theme {
    /// Every theme.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// Stored name.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.raw_value() == raw)
    }
}

/// Color of the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Accent {
    /// Red, the default.
    Tomato,
    /// Green.
    Forest,
}

impl Accent {
    /// Every accent.
    pub const ALL: [Self; 2] = [Self::Tomato, Self::Forest];

    /// Stored name.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Tomato => "tomato",
            Self::Forest => "forest",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.raw_value() == raw)
    }
}

/// An on/off preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// Start sessions without asking.
    AutoStartSession,
    /// Start breaks without asking.
    AutoStartBreak,
    /// Have breaks between sessions.
    BreaksEnabled,
    /// Keep the display on while the timer runs.
    KeepMacAwake,
    /// Pause when the Mac sleeps.
    PauseOnSleep,
    /// Resume what sleep paused.
    ResumeOnWake,
    /// Close the timer window when the timer starts.
    HideWhenRunning,
    /// Show the timer window when a phase ends.
    ShowWhenFinished,
    /// Keep the windows above those of other apps.
    KeepWindowFront,
}

impl Toggle {
    /// Every toggle.
    pub const ALL: [Self; 9] = [
        Self::AutoStartSession,
        Self::AutoStartBreak,
        Self::BreaksEnabled,
        Self::KeepMacAwake,
        Self::PauseOnSleep,
        Self::ResumeOnWake,
        Self::HideWhenRunning,
        Self::ShowWhenFinished,
        Self::KeepWindowFront,
    ];

    /// Storage key.
    pub fn key(self) -> &'static str {
        match self {
            Self::AutoStartSession => "autoStartSession",
            Self::AutoStartBreak => "autoStartBreak",
            Self::BreaksEnabled => "breaksEnabled",
            Self::KeepMacAwake => "keepMacAwake",
            Self::PauseOnSleep => "pauseOnSleep",
            Self::ResumeOnWake => "resumeOnWake",
            Self::HideWhenRunning => "hideWhenRunning",
            Self::ShowWhenFinished => "showWhenFinished",
            Self::KeepWindowFront => "keepWindowFront",
        }
    }

    /// Parses a storage key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }
}

/// A numeric preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    /// Minutes of a session.
    SessionMinutes,
    /// Minutes of a short break.
    ShortBreakMinutes,
    /// Minutes of a long break.
    LongBreakMinutes,
    /// Completed sessions between long breaks.
    LongBreakEvery,
}

impl Quantity {
    /// Every quantity.
    pub const ALL: [Self; 4] = [
        Self::SessionMinutes,
        Self::ShortBreakMinutes,
        Self::LongBreakMinutes,
        Self::LongBreakEvery,
    ];

    /// Storage key.
    pub fn key(self) -> &'static str {
        match self {
            Self::SessionMinutes => "sessionMinutes",
            Self::ShortBreakMinutes => "shortBreakMinutes",
            Self::LongBreakMinutes => "longBreakMinutes",
            Self::LongBreakEvery => "longBreakEvery",
        }
    }

    /// Parses a storage key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|q| q.key() == key)
    }

    /// Lowest and highest accepted values.
    pub fn range(self) -> (u32, u32) {
        match self {
            Self::SessionMinutes => (1, 180),
            Self::ShortBreakMinutes => (1, 60),
            Self::LongBreakMinutes => (1, 120),
            Self::LongBreakEvery => (2, 12),
        }
    }

    /// Limits a value to its range.
    ///
    /// ```
    /// use tomito_core::Quantity;
    /// assert_eq!(Quantity::SessionMinutes.clamp(500), 180);
    /// assert_eq!(Quantity::LongBreakEvery.clamp(-3), 2);
    /// ```
    pub fn clamp(self, value: i64) -> u32 {
        let (low, high) = self.range();
        u32::try_from(value.clamp(low.into(), high.into())).unwrap_or(low)
    }
}

/// All preferences, with the defaults of the app as [`Default`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Interface language.
    pub language: Language,
    /// Interface theme.
    pub theme: Theme,
    /// Color of the session.
    pub accent: Accent,
    toggles: [bool; Toggle::ALL.len()],
    quantities: [u32; Quantity::ALL.len()],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            accent: Accent::Tomato,
            toggles: [false, false, true, true, true, false, false, true, false],
            quantities: [25, 5, 15, 4],
        }
    }
}

impl Settings {
    /// Reads a toggle.
    pub fn is_on(&self, toggle: Toggle) -> bool {
        self.toggles[toggle as usize]
    }

    /// Changes a toggle.
    pub fn set_toggle(&mut self, toggle: Toggle, on: bool) {
        self.toggles[toggle as usize] = on;
    }

    /// Reads a quantity.
    pub fn quantity(&self, quantity: Quantity) -> u32 {
        self.quantities[quantity as usize]
    }

    /// Changes a quantity, limited to its range.
    pub fn set_quantity(&mut self, quantity: Quantity, value: i64) {
        self.quantities[quantity as usize] = quantity.clamp(value);
    }

    /// Length of a phase in milliseconds.
    pub fn duration_ms(&self, phase: Phase) -> u64 {
        let minutes = match phase {
            Phase::Session => Quantity::SessionMinutes,
            Phase::ShortBreak => Quantity::ShortBreakMinutes,
            Phase::LongBreak => Quantity::LongBreakMinutes,
        };
        u64::from(self.quantity(minutes)) * 60_000
    }
}
