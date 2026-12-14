# Rust migration delivery

The migration plan is [rust_plan.md](rust_plan.md). The Rust/Dioxus applications, native libraries, permanent compatibility fixtures and distribution tooling are the maintained implementation.

- Application and architecture: [README](README.md).
- Compatibility boundaries: [JFLAP contract](docs/COMPATIBILITY.md).
- Validation, benchmarks and cutover evidence: [phase 6](docs/PHASE6.md).
- Packaging and release procedure: [release runbook](docs/RELEASING.md).
- Historical Vue/Tauri checklist: [archived action plan](docs/migration/VUE_ACTION_PLAN.md).

The former frontend remains recoverable from `vue-tauri-backup-0.3.0`; Cargo tests replay its recorded oracle cases without needing Node/N-API bridges.
