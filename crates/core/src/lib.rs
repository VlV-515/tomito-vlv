//! Platform-independent logic of Tomito vlv.
//!
//! Everything here is pure and free of `unsafe`; the macOS integration lives in the other crates.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod link;
mod localization;
mod settings;
mod timer;

pub use link::{decode, encode, Action, Page, ToAgent, ToWindows};
pub use localization::{phase_complete, phase_next, phase_title, text, texts_json, Language, Text};
pub use settings::{keys, Accent, Quantity, Settings, Theme, Toggle};
pub use timer::{clock, Phase, Snapshot, Timer, WindowEffect};
