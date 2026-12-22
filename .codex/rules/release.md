# Release rules

- The version is in `package.json` and `Cargo.toml`, and both must match.
- Follow `docs/release.md`. A local `dist/` bundle is not a GitHub or SourceForge release.
- GitHub push, GitHub Release, signing with a Developer ID, notarization, and SourceForge publication require separate user authorization.
