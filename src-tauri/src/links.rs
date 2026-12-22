//! The only web pages the app can open.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use serde::Deserialize;

/// A link of the About section.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    GitHub,
    SourceForge,
}

impl Link {
    fn url(self) -> &'static str {
        match self {
            Self::GitHub => "https://github.com/VlV-515/tomito-vlv",
            Self::SourceForge => "https://sourceforge.net/projects/tomito-vlv/",
        }
    }

    /// Opens the page in the default browser.
    pub fn open(self) {
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(self.url())) {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }
}
