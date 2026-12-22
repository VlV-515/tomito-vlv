//! Sleep of the Mac and of this process.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2_foundation::{ns_string, NSActivityOptions, NSProcessInfo};

type Activity = Retained<ProtocolObject<dyn NSObjectProtocol>>;

thread_local! {
    static CURRENT: RefCell<Option<(bool, Activity)>> = const { RefCell::new(None) };
}

/// While the timer runs, macOS must not slow this process down and, if the user wants, must keep
/// the display on. Nothing is held while the timer is paused.
pub fn update(running: bool, keep_awake: bool) {
    CURRENT.with_borrow_mut(|current| {
        if running && current.as_ref().is_some_and(|(awake, _)| *awake == keep_awake) {
            return;
        }
        let process = NSProcessInfo::processInfo();
        if let Some((_, activity)) = current.take() {
            // SAFETY: the activity came from `beginActivity` and ends only once.
            unsafe { process.endActivity(&activity) };
        }
        if running {
            let mut options = NSActivityOptions::UserInitiatedAllowingIdleSystemSleep;
            if keep_awake {
                options |= NSActivityOptions::IdleDisplaySleepDisabled;
            }
            let reason = ns_string!("Tomito vlv timer is active");
            *current = Some((keep_awake, process.beginActivityWithOptions_reason(options, reason)));
        }
    });
}
