# jauto-platform

File, dialog and recovery services for the Rust UI, independent of Tauri and Node. See [phase 4 evidence](../../docs/migration/PHASE4.md).

`PlatformServices` exposes asynchronous file pickers, JFF saving, PNG export and dialogs, plus synchronous recovery storage. A canceled picker returns `Ok(None)` (or `Ok(false)` for PNG); failures return a typed `PlatformError`. `open_automaton` preserves import warnings; `open_document` supports every `jauto-jff` document family. Save helpers serialize before invoking the picker or writing files.

- Native: `desktop::DesktopPlatform::new()` uses `rfd` and `std::fs`. Save with a current path writes directly; `None` opens Save As. Recovery uses `ProjectDirs::data_local_dir()/recovery-draft-v1.json`, with a temporary file, flush and replacement of the previous checkpoint. `with_recovery_directory` supports explicit storage locations.
- WASM: `web::WebPlatform` uses an attached file input with change/cancel handlers, `File.text()`, Blob downloads and `localStorage`. Downloads retain exact bytes; anchors and picker listeners are cleaned up and object URLs are revoked after a delay. A successful download result means initiation, since the browser does not expose whether a user later keeps the file. Browser paths are always absent.
- `web::BeforeUnloadGuard` protects dirty documents while alive. Call `set_dirty(true)` after edits or recovery, and `set_dirty(false)` after a successful save/discard. Dropping the guard removes the listener. Native window-close protection belongs to the UI shell in phase 5.

`RecoveryDraft` retains the legacy `jauto:recovery-draft:v1` shape (`automaton`, nullable `fileName`, nullable `filePath`). Corruption and storage failures are reported without deleting the checkpoint. Callers clear it after saving/discarding, and retain it when saving fails or is canceled. Restore it before writing a new draft. Import limits count 5,000,000 UTF-16 units, as the existing JFF parser does.

Validation:

```powershell
cargo test -p jauto-platform
cargo clippy -p jauto-platform --all-targets -- -D warnings
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
pnpm install --frozen-lockfile
pnpm exec playwright install chromium
pnpm test:platform-web
```

The WASM dependency and CLI versions must match. Browser tests run the actual compiled Rust example, exercising downloads, storage and unload prompts. For interactive native checks:

```powershell
cargo run -p jauto-platform --example native_smoke -- C:/path/to/disposable-directory
```

Choose the generated `source.jff`, save a distinct `phase4-copy.jff` and `phase4-diagram.png`, cancel the next Open and Save As dialogs, choose Yes in the test confirmation, and close the error-dialog test. The example writes `progress.txt` and `result.json` in that directory and uses its own recovery directory. PNG rendering is supplied by the caller; phase 5 implements the diagram renderer.

The shared Dioxus editor uses these services in Web and Desktop. Native menus and protected closing are connected by `jauto-ui`; current packaging and validation are described in [phase 6](../../docs/PHASE6.md).
