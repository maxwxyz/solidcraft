Continuity Analysis: measure the seam between two surface bodies before they are stitched

## Change

Continuity Analysis tells you how well two faces join along an edge: the gap, the angle, the curvature jump and the order (G0 to G4). Until now it only read edges inside one body. Two surfaces that lie side by side as separate bodies could not be measured: you had to stitch them first, and by then the design had changed.

The same tool now also measures between two surface bodies.

- **In the window:** while the tool runs it shows two pick fields, **First body** and **Second body**, and a **Search distance**. Click a surface body, or one of its free edges to measure that edge alone. Two surface bodies, or a free edge of each, that are selected when the tool starts are measured at once. The seam uses the same colours and the same list as a seam inside a body.
- **In a script or from an agent:** `{"command":"inspect.continuity","params":{"between":["Side","Top"],"search_mm":0.5}}`. An entry can also be `{"body":"Side","edges":[...]}`. Without `between` the command answers as before.
- **Open pieces:** a seam ends where the shorter edge ends. What is left of the longer edge has no partner. It is listed as open with its length, and the result never counts as passed while there is one.
- **Refused, with the reason:** a mesh body, a body without a free edge, an edge that is not free, the same body twice, and a search distance that is not above 0.

The gap, angle and curvature jump have the same definition as inside a body. The model is not changed and there is no undo step.

Limits:
- Two edges that meet at both ends but part by more than the search distance between them are not measured. Both are listed as open and counted in `summary.unmeasured`. A larger search distance measures them.
- A seam shorter than the search distance is not found with that distance.

Changes a default: no

Test change: only the import line of `continuity_report.rs` grew, for the new tests. No existing test or expected value changed.

Fixes #40197
Part of #40208

## Validation

Model: sheet **Side** is the line (0, 0) to (20, 0) extruded 8 mm. Sheet **Top** starts at (20, 0), so the seam is the 8 mm edge at x = 20. Default tolerances, search distance 0.5 mm. Measured with the command line program built from `f408345899`.

| Top | | Gap (mm) | Angle (°) | Curvature jump (1/mm) | Order | Seam | Open |
|---|---|---|---|---|---|---|---|
| line to (32, 0) | expected | 0 | 0 | 0 | G4 | 8 mm | 0 |
| | measured | 0 | 0 | 0 | G4 | 8 mm | 0 |
| same, moved 0.02 mm across the sheet | expected | 0.02 | 0 | 0 | none, gap | 8 mm | 0 |
| | measured | 0.02 | 0 | 0 | none, gap | 8 mm | 0 |
| same, turned 1.5° about the seam | expected | 0 | 1.5 | 0 | G0 | 8 mm | 0 |
| | measured | 0 | 1.4999999999998 | 0 | G0 | 8 mm | 0 |
| tangent arc ⌀20 | expected | 0 | 0 | 0.1 | G1 | 8 mm | 0 |
| | measured | 0 | 0 | 0.10000000000000007 | G1 | 8 mm | 0 |
| line to (32, 0), 5 mm high | expected | 0 | 0 | 0 | G4 | 5 mm | 3 mm |
| | measured | 0 | 0 | 0 | G4 | 5 mm | 3 mm |

- The reply is identical when the two bodies are named the other way round, in all five rows.
- After **Stitch**, the analysis inside the new body gives the same gap, angle, curvature jump, order and length for rows 1, 3 and 4 (within 1e-9).
- Two sheets whose edges only cross at a point: no seam is reported.
- A mesh body is refused with "is a mesh body: continuity between two bodies needs the exact faces of surface bodies".
- Bodies of moved components are measured where they stand.

Tests, each with the commit it ran on (later commits do not touch the code under test):

| Tests | Commit | Result |
|---|---|---|
| solidcore-kernel, library tests matching `proximity`, `continuity` | `d603017cf5` | 53 passed |
| solidcore-ops, `ops` tests matching `continuity` | `d603017cf5` | 13 passed |
| solidcore, `blend` tests matching `continuity_measure` | `d603017cf5` | 4 passed |
| engine, tests matching `continuity`, `status_items`, `status_details`, `surface_analysis`, and the length field list | `2926a9f44c` | 78 passed, 1 ignored |
| engine, tests matching `schema`, `hostile`, `coverage`, `view_navigation`, `surface_boundary`, `stitch` | `f2e8a755a5` | 668 passed, 1 failed: the new point field was missing in `tests/units/length_fields.txt`. Added in `2926a9f44c`, where that test passes |
| window, tests matching `continuity`, `viewport_details`, `viewport_overlays`, `viewport_status` | `f408345899` | 31 passed |
| window, tests matching `viewport`, `sketch_tools`, `analysis`, `status_items`, `locale`, `hover`, `toolbar`, `ribbon` | `f408345899` | 1327 passed, 12 ignored |
| window, tests matching `copy_read_audit`, `command_help`, `i18n`, `control::tests`, `ui_text` | `f408345899` | 301 passed |

The five table rows and every checkbox of the issue are tests in the existing files of the area: `crates/engine/src/cmd/surface_analysis.rs` (command), `solidcore/crates/solidcore-ops/tests/continuity_report.rs` (geometry) and `crates/ui-egui/src/sketch_continuity_tests.rs` (window).

Checks:
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `kernel-cases --coverage`: pass on `f408345899`.
- Clippy with `-D warnings`, all targets: solidcore-kernel and solidcore-ops on `ef563d5d50`; kernel-api, kernel-solidcore, kernel, engine and ui-egui on `f408345899`. No warnings.
- The kernel crate without its default features (`cargo check -p solidcraft-kernel --no-default-features --all-targets`) builds on `f408345899`.

Not run here, left to CI: the full `cargo xtask ci`, the wasm build and web tests, the separate builds of the shared crates, the full test suites and the solidcore goldens.

## Screenshots of the behavior (when observable)

Same model and view in both pictures: **Side** as above and a tangent arc ⌀20, 5 mm high, as **Top**. Taken from the running app at 1280×720.

Before (`main` at `757210624b`): Inspect, Continuity Analysis, then a click on the edge where the two bodies meet. The tool finds no edge to measure.

![Before: clicking the seam between the two bodies ends in an error](before.png)

After (`f408345899`): the same tool, then a click in **First body**, on Side and on Top. The lower 5 mm are tangent with a curvature jump of 0.1 1/mm, the upper 3 mm are open.

![After: the seam is coloured and carries its numbers, the rest of the edge is marked open](after.png)

The list of the tool, scrolled to its end:

![The list names the open piece and the seam](after-list.png)

Small window, 900×600:

![The same result in a small window](after-small-window.png)

## Integration status

Starts from upstream `main` at `757210624b` (25 December 2026), no conflicts. Newer commits on `main` have not been merged or checked. CI has not run yet.
