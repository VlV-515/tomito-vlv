//! What the background process and the windows process tell each other: one JSON value per line.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::timer::Snapshot;

/// Something to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Page {
    /// The timer window.
    Timer,
    /// Preferences, in the section that is open or the first one.
    Preferences,
    /// Preferences, in the About section.
    About,
}

/// What the user can do to the timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Start, pause or resume.
    Toggle,
    /// Pause and go back to the start of the phase.
    Stop,
    /// Go back to the start of the phase.
    Restart,
    /// Go to the next phase.
    Skip,
}

/// From the background process to the windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToWindows {
    /// Open a page, or bring it to the front.
    Show(Page),
    /// Close the timer window.
    HideTimer,
    /// The timer changed.
    Timer(Snapshot),
}

/// From the windows to the background process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToAgent {
    /// Do something to the timer.
    Act(Action),
    /// The stored preferences changed.
    SettingsChanged,
    /// Quit the whole app.
    Quit,
}

/// Writes a message as one line, without the line break.
pub fn encode(message: &impl Serialize) -> String {
    serde_json::to_string(message).unwrap_or_default()
}

/// Reads a line. Unknown messages are `None`.
///
/// ```
/// use tomito_core::{decode, encode, Action, ToAgent};
/// let line = encode(&ToAgent::Act(Action::Skip));
/// assert_eq!(decode(&line), Some(ToAgent::Act(Action::Skip)));
/// assert_eq!(decode::<ToAgent>("other"), None);
/// ```
pub fn decode<T: DeserializeOwned>(line: &str) -> Option<T> {
    serde_json::from_str(line).ok()
}
