# jauto-simulator

Pure Rust simulation certified against the TypeScript runners. No Node/N-API runtime dependency. See [phase 3 evidence](../../docs/migration/PHASE3.md) for the supported domain, corpus and historical benchmarks. Current validation and commands are in [phase 6](../../docs/PHASE6.md).

Typed entrypoints accept `jauto-core` finite/pushdown/Turing/block models. `create_dfa_runner`, `create_nfa_runner`, `create_pda_runner` and `create_tm_runner` return an owned incremental `Runner`. Use `step`, `run`, `current_step`, `current_config`, `status`, `cancel` and `reset`. Snapshots use the established JSON field names and preserve branch ordering and transition witnesses. UTF-16 cells that are not Unicode scalar strings use `{"$utf16": [code_unit]}`.

`run` accepts finite integer budgets >= 0 and preserves steps and witnesses. `run_turing_block_machine` requires a positive integer budget. Errors expose `SimulationError.kind` and `.message`; resource exhaustion remains an incomplete result, with `step-limit` or `configuration-limit`.

For many words, use `run_batch(&BatchRequest)`. The machine is prepared once, all words execute inside Rust, and only final results are returned in input order. Each word gets its own budget and runtime. This path omits intermediate traces and accepting witnesses. `Runner::run_summary` is likewise intended only for final results; reset before starting an unrelated trace.

The main application continues to call the TypeScript package until the later frontend integration phase.
