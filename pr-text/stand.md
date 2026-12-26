Title: State of the branch claude/jolly-tesla-q0y7jr

As of 2026-12-26 21:25 UTC. The commits are here and not on `claude/step-templates-review`: this session may only push to its own branch.

| Commit | Belongs to | State |
|---|---|---|
| `7e46898ffc` | 41587, finding 5062278962 (Major) | Done. The test fails without the fix and passes with it. |
| `7e7132d8c2` | 41587, finding 5062278961 | The test passes with the fix. The run without the fix is still missing. |
| `0fbb989f6a` | 41587, finding 5062278966 | Done. The test fails without the fix and passes with it. |
| `4ae19e24ff` | 41587, finding 5062278967 | Done. The test fails without the fix and passes with it. |
| `e4886079fb` | 41636 (taken over from `e83fe2e11e`) | Done, no correction needed, see `41636-geprueft.md`. |

The four commits build on each other in this order and can be taken over together. The numbers of all runs are in `fix-4.md`: no test failed, Clippy with test code is clean for the four changed crates, format and the xtask checks passed. No existing test line was changed.
