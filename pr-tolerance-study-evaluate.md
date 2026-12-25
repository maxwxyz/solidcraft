Title: Tolerance studies: check a gap against its smallest and its largest allowed value

## Change

A gap between two parts can be too large as well as too small. `inspect.tolerance_stack` checks only the lower side, and it ignores a `max_clearance` in the request, so a caller may believe the upper side was checked.

The new read-only command `tolerance.study.evaluate` takes the sizes that vary, says how they make up a gap, and checks the worst case against a lower limit, an upper limit or both. It names the parts behind each violated limit and the size each of them has there.

- A housing of 30 ±0.3 mm less an insert of 29.6 ±0.4 mm gives 0.4 mm at nominal size and -0.3 to 1.1 mm at worst. Against 0 to 1 mm the margins are -0.3 and -0.1 mm, so both limits are violated.
- Parts that can just touch are at the limit, which passes. The comparison allows for the rounding of the computer's numbers and nothing more.
- A part that appears twice is one size, so x - x is exactly 0.
- A missing tolerance and an unknown field are refused. A size without variation is entered as `exact`.
- Refusals name the place: ``measure `Assembly gap`, row 2: variable `insrt` is not defined in this study``.

Nothing is saved, no window is added, and `inspect.tolerance_stack` keeps its replies. The request is described in `docs/tolerance-studies.md`.

Decisions, each easy to change:

- The request follows the concept in #36586, which the maintainers have not reviewed yet.
- `limits` also takes two absolute `sizes`, and `constant` is the fixed length of the equation. The concept names both without giving their spelling.
- Names must be unique within a study, as well as ids, so that a message points to one row.
- The reported numbers are not rounded outward. The bound on the rounding error decides only whether a value is at the limit, which keeps x - x at exactly 0.
- The command reads on a copy of the design, so a large study does not hold the window.

Left for later: the 3σ range and the expected share outside come with the process kinds of #36588. Drawing dimensions and saved studies come with #36587.

Part of #36586. Builds on the pull request that moves the calculation into `crates/feature-tolerance`.

Changes a default: no

## Validation

| What ran | Commit | Result |
|---|---|---|
| Engine tests, filters `tolerance_` and `schema` | 89cf03b4c2 | 882 passed, 10 of them for this command |
| `cad-geom` unit tests | cbb357cc2f | 660 passed, 1 ignored (a timing) |
| `solidcraft-feature-tolerance` unit tests | 37cce88708 | 6 passed |
| `cargo xtask layers`, `app-geometry`, `maths-copies`, `mesh-decisions`, `lists`, `package-includes`, `skills` | a2fc8dda92 | passed |

Expected values are worked out by hand in the tests. For the sum there is also a check of 5,000 random chains against the same sums in whole numbers: every end lies within the stated rounding bound.

Not run here: Clippy for the engine, the wasm build, the engine's own unit tests (`control_pending`, `hostile_params_never_panic`) and the UI crate's `copy_read_audit` test. The last three need more memory to build than the machine had.

## Screenshots of the behavior (when observable)

The command has no window. Request and reply are in `docs/tolerance-studies.md` and in the example of this pull request.

## Integration status

Contains upstream `main` at 5b14efd7fd and the branch `claude/tolerance-move-calculation` at 5c4aaba5cb.
