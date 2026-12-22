# Build and package

You need macOS 13, Rust 1.88, Node.js 22, or newer, and the Xcode Command Line Tools.

## Check

```bash
npm ci
npm run check && npm test
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/parity.sh
```

## Look at the interface

```bash
npm run dev
```

The page works in a browser with made-up data. Try `/?theme=light&language=spanish&accent=forest#preferences`.

## Make the app

```bash
./scripts/package-app.sh
```

It leaves `dist/Tomito vlv.app`, signed ad hoc. It stops if the versions of `package.json` and `Cargo.toml` differ, or if the binaries contain paths from your home folder.

```bash
plutil -p "dist/Tomito vlv.app/Contents/Info.plist"
codesign --verify --deep --strict "dist/Tomito vlv.app"
```

## Change the icon

Edit `Support/AppIcon.svg` or `Support/TrayIcon.svg`, then run `./scripts/generate-app-icon.py`.
