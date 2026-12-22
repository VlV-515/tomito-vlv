# Packaging reference

`./scripts/package-app.sh` builds the web page, both binaries, and the bundle, then signs `dist/Tomito vlv.app` ad hoc. It stops if the versions differ or a binary contains paths from the home folder.

`src-tauri/Info.plist` sets the main executable, `Tomito-vlv`, and hides the app from the Dock. See `docs/build-and-package.md` to verify the result.
