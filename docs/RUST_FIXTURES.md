# Permanent Rust compatibility fixtures

The `crates/jauto-{core,jff,simulator}/tests/fixtures/recordings/*.jsonl` files are exact copies of the TypeScript oracle recordings from phases 1–3. Each record keeps its arguments and expected success/error result. Native Cargo integration tests read these copies directly; neither Node/N-API nor the temporary `rust/` bridge projects are required to replay them.

`crates/jauto-jff/tests/fixtures/official/` preserves the JFLAP examples and their original provenance README. The JFF tests, simulator tests, desktop platform smoke example and Dioxus browser tests share this directory. Its files were copied byte for byte from `packages/jff/__tests__/fixtures/official/` before cutover.

The original Vue/Tauri sources and fixture recordings remain available in Git. Removing the old frontend must not remove these permanent regression corpora, the embedded font license, or the JFLAP attribution README.
