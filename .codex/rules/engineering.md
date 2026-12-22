# Engineering rules

- Target macOS 13 or newer.
- `crates/core` has the rules and no `unsafe`. The background process owns the timer; windows only show it.
- Change AppKit and app state on the main thread. Every `unsafe` block says why it is sound.
- Give icon-only controls accessibility labels. Preserve tabular timer digits.
- Add user-facing strings in `crates/core/src/localization.rs`, in both languages.
- Keep notifications and sleep assertions optional, explainable preferences.
