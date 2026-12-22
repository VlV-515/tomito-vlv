//! The state behind the interface.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use tomito_core::{Settings, Snapshot, Timer};
use tomito_macos::store::Store;

/// Preferences and the last known state of the timer.
pub struct Model(Mutex<Inner>);

struct Inner {
    settings: Settings,
    timer: Snapshot,
    received: Instant,
}

impl Model {
    /// Reads the stored preferences.
    pub fn load() -> Self {
        let settings = Store::standard().load();
        let timer = Timer::new(&settings).snapshot(0);
        Self(Mutex::new(Inner { settings, timer, received: Instant::now() }))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A copy of the preferences.
    pub fn settings(&self) -> Settings {
        self.inner().settings.clone()
    }

    /// Changes the preferences and saves what changed.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut inner = self.inner();
        let before = inner.settings.clone();
        change(&mut inner.settings);
        Store::standard().save_changes(&before, &inner.settings);
    }

    /// The timer at this moment.
    pub fn timer(&self) -> Snapshot {
        let inner = self.inner();
        let mut timer = inner.timer;
        if timer.running {
            let elapsed = u64::try_from(inner.received.elapsed().as_millis()).unwrap_or(u64::MAX);
            timer.remaining_ms = timer.remaining_ms.saturating_sub(elapsed);
        }
        timer
    }

    /// Keeps what the background process sent.
    pub fn set_timer(&self, timer: Snapshot) {
        let mut inner = self.inner();
        inner.timer = timer;
        inner.received = Instant::now();
    }
}
