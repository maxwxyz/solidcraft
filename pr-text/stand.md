Title: State of the branch claude/jolly-tesla-q0y7jr

As of 2026-12-26 20:25 UTC. The commits are here and not on `claude/step-templates-review`: this session may only push to its own branch.

| Commit | Belongs to | State |
|---|---|---|
| `7e46898ffc` | 41587, finding 5062278962 (Major) | Fix and test written. **`solidcraft-engine` not compiled yet with it, test not run yet.** Without the fix the test fails, as it should. |
| `7e7132d8c2` | 41587, finding 5062278961 | Fix compiles. Its test (in `solidcraft-engine`) is not compiled or run yet. |
| `0fbb989f6a` | 41587, finding 5062278966 | Fix and test compile. Without the fix the test fails, as it should. Not run with the fix yet. |
| `4ae19e24ff` | 41587, finding 5062278967 | Fix and test compile, not run yet. |
| `e4886079fb` | 41636 (taken over from `e83fe2e11e`) | Checked, no correction needed, see `41636-geprueft.md`. Clippy is still running. |

Clippy with `-D warnings`, test code included, is clean for `solidcraft-kernel-solidcore`, `solidcraft-doc` and `solidcraft-io` with the four commits. `cargo xtask lists`, `layers`, `app-geometry` and `mesh-decisions` passed.

Still missing for 41587: compile the engine, run the four new tests and their neighbours, Clippy for `solidcraft-engine`, the new numbers in `fix-4.md`.
