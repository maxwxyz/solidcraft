# Properties: buttons that make a point at the center of mass and axes along the principal axes

Branch: `claude/mass-datum-buttons`, on top of `claude/mass-principal-axes`

---

## Change

The Properties window shows where the center of mass is and how the principal axes run. To use them in the design you had to close the window, find the two Construct commands and pick the same bodies again.

Now the window has two buttons, Create Point and Create Axes. They make the construction point and the three construction axes for the bodies the window shows. Each click is one undo step. What they make are steps of the timeline, so they follow later changes of the design and are not a copy of the figures. The window stays open. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). It is the last of three steps and builds on Point at Center of Mass and Axis Along Principal Axis.

How it decides:

- The buttons are there only when something the window shows has a mass. A surface body alone has none.
- For one of several placements of a part, the point goes to the placement the window shows.
- If the commands refuse the bodies, for example because they belong to a component other than the active one, the status line gives the reason and nothing is made.

A button for a coordinate system waits for [#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372).

Changes a default: no

## Validation

Expected and measured values, compared to within 1e-9:

| Case | Expected | Measured |
|---|---|---|
| Block 40 × 20 × 10 mm, Create Point, then Create Axes | a point at (20, 10, 5) and axes along X, Y and Z through it, two undo steps in all, the window stays open | the same |
| The block then made 60 mm long by its parameter | point and axes at (30, 10, 5) | the same |
| A 20 mm cube placed twice, 100 mm apart, the second placement selected | one point at (110, 10, 10) | the same |
| Both placements selected while their component is active | nothing is made, and the status line says to activate the root | the same |
| The body left out of the mass, or opened by Unstitch | no buttons | no buttons |

Tests run at `e318763047`, all passed. `main` was merged after it (`727f77a457`); the tests were not run again after that merge:

- `solidcraft-ui-egui`: 667 library tests chosen by name (Properties window, dialogs, timeline, icons, command help). The 16 integration tests (every dialog's place and width, ribbon, other windows) and the 5 of `icon_audit` ran at `c9f6efc7f9`.
- `solidcraft-engine`: 492 integration tests chosen by name (construction geometry, mass and measuring, components, placements, links, patterns, Combine, deleting), 846 for schemas and command contracts, and 765 library tests (construction, mass, inertia, command contracts). They ran at `c9f6efc7f9`; after it only one line of a `solidcraft-ui-egui` test changed.
- `solidcraft-doc`: 429 library tests chosen by name, most of them on evaluation cost and reuse, the others on construction geometry, assemblies, renames, joined bodies and pending formats, at `c9f6efc7f9`.
- `cargo xtask` `lists`, `assets`, `icons`, `licences --check`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes` and `i18n --check --no-registry`, `rustfmt --check` on the changed files and `scripts/test-format-pending.sh`.

Clippy with `-D warnings` ran on this branch: `solidcraft-doc` with all its tests, and the libraries and integration tests of `solidcraft-engine` and `solidcraft-ui-egui`. The library tests of these two are too large for the memory here, so clippy saw a part of them, which includes every test added or changed here. It was clean before `main` was merged.

Not run: the full test suites and the wasm check. They are left to CI.

## Screenshots of the behavior (when observable)

To be added: the window at 1280×720 with both buttons, the result in the view and the timeline, and a small window.

## Integration status

Built on `claude/mass-principal-axes` at `d5e727189c`, and with it on upstream `main` at `e0f9009c2c` (26 December 2026). Merge the two earlier changes first. The tests above ran before that merge and were not run again here.

The work on [#10998](https://github.com/tangency-labs/solidcraft/issues/10998), measuring the inertia about an axis you pick, adds a row to the same window. Here the window gets only the calls. The code is in `crates/ui-egui/src/properties_datums.rs`, so the two should meet in a few lines at most.
