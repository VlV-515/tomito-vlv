//! Tomito vlv: keeps the time, the menu bar icon, the notifications and the sleep of the Mac.
//!
//! This is the process that stays open, so it has no web view. The windows run in their own
//! process, see [`windows`]. The rules live in `tomito-core`; calls to macOS need `unsafe`, and
//! every block states why it is sound.
//!
//! All state changes happen on the main thread.
#![warn(clippy::undocumented_unsafe_blocks)]

mod delegate;
mod engine;
mod notifications;
mod power;
mod status_item;
mod windows;

use objc2::runtime::ProtocolObject;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use tomito_core::Page;

fn main() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    // The window takes the longest to start, so it goes before the rest, and the timer reaches it
    // later. It must stay after the lines above: they register this process as the app. If the
    // other one registers first, opening the app again fails with error -600.
    windows::show(Page::Timer);
    // The application only keeps a weak reference; this one lives until the app quits.
    let delegate = delegate::Delegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
