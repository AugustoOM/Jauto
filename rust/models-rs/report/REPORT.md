## `models-rs` in Rust

![models-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `packages/core/src/types.ts` (TypeScript/JavaScript) |
| Comparison | loosened: key order ignored |
| Recorded cases matched | 155 / 155 |
| Speedup, call included | 19x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 155 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `createEmptyAutomaton` | 155 | 16 ns | 296 ns | 19x slower |

Measured with `rust-anything report` on x86_64, 16 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
