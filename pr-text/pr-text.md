Title: Tolerance studies: find the shim, spring travel or tolerance that makes a chain of sizes fit

## Change

When several parts are stacked, their tolerances add up in the gap that is left. `tolerance.study.evaluate` says whether that gap fits. It does not say what would fit: which shim to take, how far a stop screw has to adjust, or how much tolerance is left for a part. People work that out by hand or by trying values.

The new read-only command `tolerance.study.solve` answers this for one size of a study, in the worst case:

| `find` | Question |
|---|---|
| `setting` | Which one size fits every assembly? |
| `travel` | How far must it adjust, if each assembly is set by itself? |
| `tolerance` | How much tolerance can it have if all others stay? |

A size can say what is available with `adjust`: single choices, or a travel with or without steps. The reply then says which of them work and what is missing at each end. An evaluation takes no notice of `adjust`, so its results do not change. The answer is never written into a study or a design, and a value is never moved to the nearest available one.

For example, a gap of 0.40 to 0.60 mm must keep 0.15 to 0.35 mm after a shim. Of 0.20, 0.25 and 0.30 mm only an exact 0.25 mm works. If the shims vary by ±0.01 mm none does, and the reply says it is short by 0.02 mm.

The command counts as reading on the control channel, so the app answers it on a copy of the design and the window stays free.

Whether a choice works is decided by the same check as in `tolerance.study.evaluate`, so the two cannot disagree. The maths on plain numbers is in `cad-geom` (`linear_solve`), the question and its answer in `feature-tolerance`.

Part of #36610. This covers pull requests 1 to 3 of its design concept. Saved studies and cases are not included. It builds on `tolerance.study.evaluate` from #40281, which builds on #40280. Both need to land first.

Design choices to confirm:
- This is a command of its own instead of more fields on the evaluation, as the concept recommends. That question to the maintainers is still open.
- `short_by` is the whole width that is missing. A gap of 0.50 ±0.40 mm that must stay in 0.20 to 0.80 mm is short by 0.20 mm. At the best nominal size, `closest`, it still passes each limit by 0.10 mm.
- `travel` treats the size's own limits as the error left after setting it.

Not included: the gap that remains when an adjuster stands at its stop, statistics, and 2D or 3D chains.

Changes a default: no

## Validation

At `c7d8ff0d58`:

- `cad-geom`, tests matching `linear_`: 15 passed.
- `solidcraft-feature-tolerance`: 13 passed. One puts the answers for 3,000 random chains back into the evaluation: each passes, and 1e-9 mm beyond it fails.
- `solidcraft-engine`, integration tests: 58 matching `tolerance_` and 846 matching `schema` passed.

At `61b3b8f0c6`, before the current base was merged in:

- 4,376 damaged requests to the new command through the CLI: 3,992 refused with a message, 384 answered, no internal error.
- Clippy with `-D warnings` on `solidcraft-engine` (library and integration tests), `solidcraft-feature-tolerance` (all targets) and `cad-geom` (library): clean.

| Case | Expected | Reply |
|---|---|---|
| Gap 0.40 to 0.60 mm, keep 0.15 to 0.35 mm, exact shims | only 0.25 mm | only 0.25 mm |
| Same, shims ±0.01 mm | none, short by 0.02 mm | none, 0.02 mm |
| Same, picked after measuring | 0.24 to 0.26 mm | 0.24 to 0.26 mm |
| Space 9 to 11 mm, keep 1 mm, spring 8.5 to 10 mm | 8 to 10 mm needed, 0.5 mm missing | 8 to 10 mm, 0.5 mm missing at the low end |
| Same space, keep 0.9 to 1.1 mm | 8.1 to 9.9 mm | 8.1 to 9.9 mm |
| 0 to 1 mm allowed, insert 29.6 ±0.4 mm | housing 30.1 ±0.1 mm | 30.1 ±0.1 mm |

## Screenshots of the behavior (when observable)

None: this is a command without a window. The table above shows its replies.

## Integration status

Stacked on #40281 (`89cf03b4c2`), merged in at `1af9b0dc6d`. After the test runs at `c7d8ff0d58` that merge only added the entries that let `tolerance.study.evaluate` count as reading, and their tests.
