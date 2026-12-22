# Release guide

GitHub Releases come first; [SourceForge](sourceforge.md) mirrors the same files. The scripts only write local files.

1. Set the version in `package.json`, `Cargo.toml`, and the README. Write `.github/release-notes/vX.Y.Z.md`.
2. Run the checks in [Build and package](build-and-package.md).
3. Build the files:

   ```bash
   ./scripts/package-release.sh
   (cd dist && shasum -a 256 -c Tomito-vlv-2.0.0-macos-arm64-unsigned.zip.sha256)
   ```

4. Commit, merge to `main`, and push.
5. Publish:

   ```bash
   gh release create v2.0.0 \
     dist/Tomito-vlv-2.0.0-macos-arm64-unsigned.zip \
     dist/Tomito-vlv-2.0.0-macos-arm64-unsigned.zip.sha256 \
     --title "Tomito vlv 2.0.0" \
     --notes-file .github/release-notes/v2.0.0.md
   ```

6. Mirror it on SourceForge.
7. Download the ZIP from both sites and check it against the checksum.

The app is ad-hoc signed, not Developer ID signed, and not notarized.
