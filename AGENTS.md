# Tomito vlv agent guide

Use `caveman` in `ultra` mode for every response in this repository.

## Scope

Tomito vlv is a macOS Pomodoro timer in Rust: a native background process, and windows in Tauri 2 and Svelte 5. Keep product copy, source names, documentation, and commits in English. The app itself starts in English and offers English and Spanish in Preferences.

Read `docs/architecture.md` before changing code, and `design-system/tomito-vlv/MASTER.md` before changing how it looks.

## Commands

```bash
npm run check && npm test
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/parity.sh
./scripts/package-app.sh
```

Do not launch the GUI unless the user asks.

## Boundaries

- Keep the app local-first. Do not add analytics, accounts, tracking, or network dependencies.
- Do not add history/statistics, timer widget, sounds, global shortcuts, or AppleScript unless explicitly requested.
- Keep the sleep assertion active only while a running timer has `keepMacAwake` enabled.
- Preserve visible `Tomito vlv`, technical executable `Tomito-vlv`, bundle ID `dev.vlv.tomitovlv`, and the names and values of the saved preferences.
- Keep the web view out of the background process. Only the windows process writes preferences.
- Timer rules go in `crates/core`, without clocks or macOS calls, and with a test.
- Texts go in `crates/core/src/localization.rs`, in both languages; then generate `src/lib/texts.json`.
- `legacy/swift` is a reference. Do not change it.
- `dist/`, `build/`, and `target/` are generated. Do not commit them.

## Validation and commits

- Run the commands above after source changes. The version must be the same in `package.json` and `Cargo.toml`.
- Run `./scripts/package-app.sh`, inspect `Info.plist`, and run `codesign --verify --deep --strict` before claiming bundle validation.
- Treat a successful build as code validation, not GUI validation. State manual visual limitations plainly.
- Before testing the app, save the `dev.vlv.tomitovlv` preferences, and leave them as they were.
- Make focused local commits after completed stages. Do not push, publish a release, or change the SourceForge project without explicit authorization.
