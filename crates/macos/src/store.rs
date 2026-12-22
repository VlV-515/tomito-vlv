//! Preferences in `NSUserDefaults`, with the keys and formats of version 1.
//!
//! Only known keys are read or written; anything else in the domain is left alone.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_foundation::{NSNumber, NSString, NSUserDefaults};
use tomito_core::{keys, Accent, Language, Quantity, Settings, Theme, Toggle};

/// A preferences domain.
pub struct Store(Retained<NSUserDefaults>);

impl Store {
    /// The domain of the app.
    pub fn standard() -> Self {
        Self(NSUserDefaults::standardUserDefaults())
    }

    /// Another domain, for tests.
    pub fn named(domain: &str) -> Option<Self> {
        let name = NSString::from_str(domain);
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&name)).map(Self)
    }

    /// Reads every preference. Missing or unknown values take their default, and numbers out of
    /// range take the nearest valid one.
    pub fn load(&self) -> Settings {
        let mut settings = Settings::default();
        if let Some(language) = self.string(keys::LANGUAGE, Language::from_raw) {
            settings.language = language;
        }
        if let Some(theme) = self.string(keys::THEME, Theme::from_raw) {
            settings.theme = theme;
        }
        if let Some(accent) = self.string(keys::ACCENT, Accent::from_raw) {
            settings.accent = accent;
        }
        for toggle in Toggle::ALL {
            if let Some(value) = self.number(toggle.key()) {
                settings.set_toggle(toggle, value.boolValue());
            }
        }
        for quantity in Quantity::ALL {
            if let Some(value) = self.number(quantity.key()) {
                settings.set_quantity(quantity, value.longLongValue());
            }
        }
        settings
    }

    /// Writes the values that differ.
    pub fn save_changes(&self, before: &Settings, after: &Settings) {
        if before.language != after.language {
            self.set(keys::LANGUAGE, &NSString::from_str(after.language.raw_value()));
        }
        if before.theme != after.theme {
            self.set(keys::THEME, &NSString::from_str(after.theme.raw_value()));
        }
        if before.accent != after.accent {
            self.set(keys::ACCENT, &NSString::from_str(after.accent.raw_value()));
        }
        for toggle in Toggle::ALL {
            if before.is_on(toggle) != after.is_on(toggle) {
                self.set(toggle.key(), &NSNumber::new_bool(after.is_on(toggle)));
            }
        }
        for quantity in Quantity::ALL {
            if before.quantity(quantity) != after.quantity(quantity) {
                let value = NSNumber::new_i64(after.quantity(quantity).into());
                self.set(quantity.key(), &value);
            }
        }
        // Waits until the other process can read the values.
        self.0.synchronize();
    }

    fn string<T>(&self, key: &str, parse: fn(&str) -> Option<T>) -> Option<T> {
        parse(&self.0.stringForKey(&NSString::from_str(key))?.to_string())
    }

    fn number(&self, key: &str) -> Option<Retained<NSNumber>> {
        self.0.objectForKey(&NSString::from_str(key))?.downcast().ok()
    }

    fn set(&self, key: &str, value: &AnyObject) {
        // SAFETY: callers only pass NSString and NSNumber, which are property list types.
        unsafe { self.0.setObject_forKey(Some(value), &NSString::from_str(key)) };
    }
}

/// Whether macOS uses its dark appearance.
pub fn system_is_dark() -> bool {
    // The key only exists in the dark appearance, also while it changes with the time of day.
    Store::standard().string("AppleInterfaceStyle", |s| Some(s == "Dark")).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A throwaway domain, removed on drop.
    struct Domain(Store, Retained<NSString>);

    impl Domain {
        fn new(name: &str) -> Self {
            let name = format!("tomito-test-{name}-{}", std::process::id());
            let store = Store::named(&name).unwrap();
            let name = NSString::from_str(&name);
            store.0.removePersistentDomainForName(&name);
            Self(store, name)
        }
    }

    impl Drop for Domain {
        fn drop(&mut self) {
            self.0 .0.removePersistentDomainForName(&self.1);
        }
    }

    #[test]
    fn an_empty_domain_gives_the_defaults() {
        assert_eq!(Domain::new("empty").0.load(), Settings::default());
    }

    #[test]
    fn every_change_survives_a_reload() {
        let domain = Domain::new("reload");
        let before = Settings::default();
        let mut after = before.clone();
        after.language = Language::Spanish;
        after.theme = Theme::Light;
        after.accent = Accent::Forest;
        Toggle::ALL.iter().for_each(|t| after.set_toggle(*t, !before.is_on(*t)));
        Quantity::ALL.iter().for_each(|q| after.set_quantity(*q, 11));
        domain.0.save_changes(&before, &after);
        assert_eq!(domain.0.load(), after);
    }

    #[test]
    fn invalid_values_are_limited_or_ignored() {
        let domain = Domain::new("invalid");
        domain.0.set("other", &NSString::from_str("kept"));
        domain.0.set(keys::LANGUAGE, &NSString::from_str("fr"));
        domain.0.set(Quantity::SessionMinutes.key(), &NSNumber::new_i64(9_000_000_000));
        domain.0.set(Quantity::ShortBreakMinutes.key(), &NSNumber::new_i64(-4));
        domain.0.set(Toggle::KeepMacAwake.key(), &NSString::from_str("text"));
        let loaded = domain.0.load();
        assert_eq!(loaded.language, Language::English);
        assert_eq!(loaded.quantity(Quantity::SessionMinutes), 180);
        assert_eq!(loaded.quantity(Quantity::ShortBreakMinutes), 1);
        assert!(loaded.is_on(Toggle::KeepMacAwake));
        assert_eq!(domain.0.string("other", |s| Some(s.to_owned())).as_deref(), Some("kept"));
    }
}
