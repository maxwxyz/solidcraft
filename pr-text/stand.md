Title: State of the branch claude/jolly-tesla-q0y7jr

As of 2026-12-26 21:02 UTC. The commits are here and not on `claude/step-templates-review`: this session may only push to its own branch.

| Commit | Belongs to | State |
|---|---|---|
| `7e46898ffc` | 41587, finding 5062278962 (Major) | Fix and test written. Compiles, Clippy is clean for the library code. Without the fix the test fails, as it should. The run with the fix is still missing. |
| `7e7132d8c2` | 41587, finding 5062278961 | Fix compiles. Its test (in `solidcraft-engine`) has not run yet. |
| `0fbb989f6a` | 41587, finding 5062278966 | Done. The test fails without the fix and passes with it. `solidcraft-io`, all tests for STEP, import and board import: 285 passed, 0 failed, 2 ignored. |
| `4ae19e24ff` | 41587, finding 5062278967 | Fix and test compile. Without the fix the test fails, as it should. The run with the fix is still missing. |
| `e4886079fb` | 41636 (taken over from `e83fe2e11e`) | Checked, no correction needed, see `41636-geprueft.md`. Done. |

Clippy with `-D warnings`, test code included, is clean for `solidcraft-kernel-solidcore`, `solidcraft-doc` and `solidcraft-io` with the four commits. `cargo xtask lists`, `layers`, `app-geometry` and `mesh-decisions` passed.

Still missing for 41587: the runs named above with the neighbouring tests in `solidcraft-kernel-solidcore`, `solidcraft-doc` and `solidcraft-engine`, Clippy on the test code of `solidcraft-engine`, the new numbers in `fix-4.md`.
