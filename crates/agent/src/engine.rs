//! Drives the timer: applies what the user asks, wakes up every second and tells everyone else.

use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
use tomito_core::{Action, Page, Settings, Snapshot, Timer, ToWindows, Toggle, WindowEffect};
use tomito_macos::store::Store;

use crate::{notifications, power, status_item, windows};

struct Engine {
    timer: Timer,
    settings: Settings,
    /// Fires when the shown second changes.
    ticker: Option<Retained<NSTimer>>,
    paused_by_sleep: bool,
}

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

/// Runs once, when macOS finishes launching the app.
pub fn start(mtm: MainThreadMarker) {
    let settings = Store::standard().load();
    let timer = Timer::new(&settings);
    ENGINE.set(Some(Engine { timer, settings, ticker: None, paused_by_sleep: false }));
    update(mtm, |_, _| {});
}

/// Milliseconds since the Mac started. Unlike `Instant`, it also advances during sleep.
fn now() -> u64 {
    let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `time` is a valid place to write, and this clock always exists on macOS.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) };
    time.tv_sec as u64 * 1000 + time.tv_nsec as u64 / 1_000_000
}

/// The timer at this moment.
pub fn snapshot() -> Option<Snapshot> {
    ENGINE.with_borrow(|engine| engine.as_ref().map(|e| e.timer.snapshot(now())))
}

/// Changes the engine, then updates the menu bar, the windows and the sleep of the Mac.
fn update<T>(mtm: MainThreadMarker, change: impl FnOnce(&mut Engine, u64) -> T) -> Option<T> {
    let (result, settings, snapshot) = ENGINE.with_borrow_mut(|engine| {
        let engine = engine.as_mut()?;
        let now = now();
        let result = change(engine, now);
        engine.schedule(now);
        Some((result, engine.settings.clone(), engine.timer.snapshot(now)))
    })?;
    power::update(snapshot.running, settings.is_on(Toggle::KeepMacAwake));
    status_item::update(&settings, &snapshot, mtm);
    windows::send(ToWindows::Timer(snapshot));
    Some(result)
}

impl Engine {
    /// Wakes up right after the next change of second. Every tick measures again, so small delays
    /// never add up.
    fn schedule(&mut self, now: u64) {
        if let Some(ticker) = self.ticker.take() {
            ticker.invalidate();
        }
        if !self.timer.is_running() {
            return;
        }
        let partial = self.timer.remaining_ms(now) % 1000;
        let wait = if partial == 0 { 1000 } else { partial } + 2;
        let block = RcBlock::new(|_: NonNull<NSTimer>| {
            if let Some(mtm) = MainThreadMarker::new() {
                tick(mtm);
            }
        });
        // SAFETY: the timer is added to the run loop of the main thread, where the block runs.
        let ticker = unsafe {
            NSTimer::timerWithTimeInterval_repeats_block(wait as f64 / 1000.0, false, &block)
        };
        ticker.setTolerance(0.03);
        // SAFETY: the common modes also cover an open menu.
        unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&ticker, NSRunLoopCommonModes) };
        self.ticker = Some(ticker);
    }
}

fn tick(mtm: MainThreadMarker) {
    // Most ticks only change the clock in the menu bar. The windows count on their own.
    let ended = ENGINE.with_borrow_mut(|engine| {
        let engine = engine.as_mut()?;
        let now = now();
        if engine.timer.remaining_ms(now) == 0 {
            return Some(true);
        }
        engine.schedule(now);
        status_item::tick(&engine.settings, &engine.timer.snapshot(now), mtm);
        Some(false)
    });
    if ended != Some(true) {
        return;
    }
    let finished = update(mtm, |engine, now| {
        let finished = engine.timer.tick(now, &engine.settings)?;
        Some((finished, engine.timer.snapshot(now), engine.settings.clone()))
    });
    if let Some(Some((finished, next, settings))) = finished {
        notifications::phase_ended(settings.language, finished, next.phase);
        apply(WindowEffect::on_finish(&settings, next.running));
    }
}

fn apply(effect: WindowEffect) {
    match effect {
        WindowEffect::None => {}
        WindowEffect::Show => windows::show(Page::Timer),
        WindowEffect::Hide => {
            windows::send(ToWindows::HideTimer);
        }
    }
}

/// Does what the user asked, from the menu bar or from a window.
pub fn act(action: Action, mtm: MainThreadMarker) {
    let effect = update(mtm, |engine, now| {
        let (timer, settings) = (&mut engine.timer, &engine.settings);
        let was_running = timer.is_running();
        match action {
            Action::Toggle => timer.toggle(now),
            Action::Stop => timer.stop(settings),
            Action::Restart => timer.restart(now, settings),
            Action::Skip => timer.skip(now, settings),
        }
        if timer.is_running() && !was_running {
            WindowEffect::on_start(settings)
        } else {
            WindowEffect::None
        }
    });
    apply(effect.unwrap_or(WindowEffect::None));
}

/// Reads the preferences that the windows process just saved.
pub fn reload_settings(mtm: MainThreadMarker) {
    update(mtm, |engine, _| {
        engine.settings = Store::standard().load();
        engine.timer.settings_changed(&engine.settings);
    });
}

/// The Mac is about to sleep.
pub fn will_sleep(mtm: MainThreadMarker) {
    update(mtm, |engine, now| {
        if engine.timer.is_running() && engine.settings.is_on(Toggle::PauseOnSleep) {
            engine.timer.pause(now);
            engine.paused_by_sleep = true;
        }
    });
}

/// The Mac woke up. If the timer kept running, this also corrects the clock at once.
pub fn did_wake(mtm: MainThreadMarker) {
    update(mtm, |engine, now| {
        let paused = std::mem::take(&mut engine.paused_by_sleep);
        if paused && engine.settings.is_on(Toggle::ResumeOnWake) {
            engine.timer.start(now);
        }
    });
    tick(mtm);
}
