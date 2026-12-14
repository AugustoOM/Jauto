# Rust distribution process

The `Rust distribution validation` workflow builds and tests Windows x64 MSI/EXE, a universal Intel/Apple Silicon macOS app/DMG, and the static Web container. Successful runs upload installers, `SHA256SUMS.txt` and `manifest.json`; they do not publish or replace GitHub Releases.

## Build and validate

```sh
pnpm check:release-version
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
pnpm test:rust-ui
pnpm test:platform-web
pnpm bundle:desktop
```

Desktop packaging runs on the target host. macOS packaging builds both `aarch64-apple-darwin` and `x86_64-apple-darwin`, merges Mach-O files with `lipo`, verifies both architectures, applies an ad-hoc signature and generates a DMG. Windows packaging uses Dioxus' WiX and NSIS tooling. Official CLI archives are checksum-pinned; Linux builders use a compatible glibc.

CI extracts and launches the MSI application on Windows. On macOS it mounts the generated DMG read-only, copies the app out, verifies its signature and both architectures, then checks that it starts. Native file-service tests, renderer reference hashes and the shared browser interaction suite cover the application boundaries. Manual Windows JFF/save/close/PNG evidence and benchmark limits are documented in [phase 6](PHASE6.md).

## Signing and publication

Validation artifacts are unsigned on Windows and ad-hoc signed on macOS. They are not notarized. Developer ID signing/notarization and Windows Authenticode signing require the appropriate platform credentials and must be completed before advertising a signed public release. Recompute checksums after signing changes any artifact.

Before publishing:

1. Set the intended new version in `[workspace.package]` in `Cargo.toml` and in the private tooling `package.json`; regenerate `Cargo.lock` and check `pnpm check:release-version vX.Y.Z`.
2. Run the distribution matrix for the exact release source commit, check installed-application smoke results, and review `manifest.json` (commit, dirty flag, architectures and signing mode).
3. Update the changelog and release notes, apply the configured signatures/notarization, and verify the final checksums.
4. Create a new GitHub Release/tag after approval. Do not overwrite the published `v0.3.0` or the `vue-tauri-backup-0.3.0` recovery tag.

The historical Vue/Tauri publication procedure is retained in [migration/VUE_TAURI_RELEASES.md](migration/VUE_TAURI_RELEASES.md) and in the backup tag. Its automatic `master` publication workflow was retired at cutover.
