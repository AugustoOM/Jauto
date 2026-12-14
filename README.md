<p align="center"><img src="images/Logo.png" alt="Jauto" width="400" /></p>

Jauto is a Rust/Dioxus studio for building and exploring finite automata, pushdown automata and Turing machines, with JFLAP 7.1 file compatibility.

## Features

- Spanish and English interface, saved theme and language preferences, and a collapsible simulation panel.
- Mouse, trackpad, keyboard and touch editing with pointer-centered zoom and two-tap connections.
- Interactive SVG editor, accessible graph controls, inspector, Undo/Redo and recovery drafts.
- DFA/NFA execution, epsilon transitions, replay, timed playback and batch testing.
- PDA stack visualization and deterministic Turing machines with 1–8 tapes.
- Regular expression conversion, determinization and DFA minimization.
- Native file dialogs, menus and protected closing on Windows/macOS.
- Whole-diagram PNG export with the same Rust renderer on Web and Desktop.

See the [compatibility contract](docs/COMPATIBILITY.md) for supported semantics and limits. The Rust libraries also implement extended document families; the shared editor provides FA/PDA/TM screens.

## Editing a diagram

Right-click empty space to create a state. Shift-drag between states to connect them, or choose **Add transition** and select the source and destination in sequence. To create a loop, select the same state twice. Press Escape to cancel. Use the wheel or Space-drag to pan, and Ctrl-wheel or pinch to zoom. The **Accessible graph editor** provides keyboard controls for states and transitions.

See [screenshots and validation](docs/frontend/README.md) for the web, Windows and tablet layouts.

## Development

Use Rust 1.100.1 (workspace MSRV: 1.97). Install the pinned CLI and Web target:

```sh
cargo install dioxus-cli --version 0.7.11 --locked --features disable-telemetry
rustup target add wasm32-unknown-unknown

# Web
dx serve --web --package jauto-web

# Native desktop, without requiring the CLI
cargo run -p jauto-desktop
```

Node >=22 and pnpm 11.5.2 are used only for browser tests and build tooling:

```sh
pnpm install --frozen-lockfile
pnpm exec playwright install chromium
pnpm test
pnpm lint
pnpm test:rust-ui
pnpm test:platform-web
```

Native builds require the operating system's WebView dependencies. Windows and macOS installers are validated in CI. Linux is used for the static Web build; a Linux desktop installer is not advertised.

## Distribution

```sh
# Static SPA: target/dx/jauto-web/release/web/public
pnpm build:web

# Windows MSI/EXE, or macOS universal app/DMG on the corresponding host
pnpm bundle:desktop

# Nginx container
docker build -t jauto-web .
docker compose up --build
```

Installer outputs, SHA-256 checksums and build manifests are written under `target/distribution`. Rust installer artifacts are available from successful [distribution validation runs](https://github.com/AugustoOM/Jauto/actions/workflows/rust-distribution.yml). Published `v0.3.0` assets predate the Rust cutover. Current validation artifacts are unsigned on Windows and ad-hoc signed on macOS; see the [release runbook](docs/RELEASING.md).

## Structure

| Path | Responsibility |
| --- | --- |
| `crates/jauto-core` | Models, graph editing, commands, validation, language algorithms |
| `crates/jauto-jff` | JFLAP XML codecs and permanent vendor fixtures |
| `crates/jauto-simulator` | Incremental runners, traces and batch execution |
| `crates/jauto-platform` | Native/Web file operations, dialogs and recovery |
| `crates/jauto-ui` | Shared Dioxus editor, SVG geometry and PNG rendering |
| `apps/jauto-web` | WASM entry point |
| `apps/jauto-desktop` | Native desktop entry point and installer assets |

The Vue/Tauri implementation is preserved in the `vue-tauri-backup-0.3.0` tag. Migration evidence is in `docs/migration`, permanent oracle recordings are kept with the Rust tests, and [phase 6](docs/PHASE6.md) records the cutover validation and performance limits.

Licensed under [MIT](LICENSE).
