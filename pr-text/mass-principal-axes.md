# Construct: axes along the principal axes of inertia that follow the bodies and their materials

Branch: `claude/mass-principal-axes`, on top of `claude/mass-center-point`

---

## Change

Properties shows the principal axes of inertia, the three directions a body turns about without wobbling. You could read them, but not use them: a revolve, a joint or a pattern needs an axis in the design.

Axis Along Principal Axis, in the Construct menu, makes construction axes there. Pick one or more bodies and choose axis 1, 2 or 3, or all three in one undo step. The axes go through the center of mass and are worked out again on every rebuild. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). It is the second of three steps and builds on Point at Center of Mass.

```json
construct.axis.principal { "bodies": ["Block"], "which": 1 }
construct.axis.principal { "bodies": ["Block"], "which": "all", "name": "Balance" }
```

How it decides:

- The numbers and directions are those Properties shows: axis 1 has the smallest moment of inertia, axis 3 the largest, and the three are right-handed.
- If an edit makes two moments change places, their axes change places too. The help text says so.
- Some shapes leave a direction free. Across a round rod every direction is as good as the next. The axis then takes the nearest axis of the component, and its step says that the shape does not fix the direction. Two moments count as equal within 0.1 % of the largest, the limit Properties already used.
- Which bodies count, what they weigh, and what happens to a renamed, joined or deleted body is the same as for Point at Center of Mass A body whose component, features or link changes is followed the same way.
- `all` makes three separate steps. Each can be edited, renamed or deleted alone.

The new maths (`weighted_inertia`, `shifted_inertia`) is in `solidcore/crates/cad-geom`. The icon is original, drawn for this change.

Changes a default: no

## Validation

Expected and measured values, compared to within 1e-9 unless said otherwise. For the block, the cylinder and the three cubes the axes are also compared with the ones Properties gives for the same bodies.

| Case | Expected | Measured |
|---|---|---|
| Block 40 × 20 × 10 mm, turned 30° about Z | axis 1 along the long side, axis 2 along the 20 mm side, axis 3 along Z, all through the center (12.321, 18.660, 5) | the same |
| The same block shortened to 15 mm by its parameter, after saving and opening again | axes 1 and 2 change places, and a plane square to axis 1 turns with it | the same; directions to within 1e-6 |
| Cylinder, radius 10 mm, height 40 mm | axis 1 along the cylinder's axis; axes 2 and 3 along X and Y of the component, each step saying that the shape does not fix the direction | the same; center to within 1e-6 |
| Two 20 mm cubes 80 mm apart, one then twice as dense | axis 1 along the line between them, through (50, 10, 10), then through (63.333, 10, 10) | the same |
| A third cube beside them made denser | the axes turn, and are still the ones of Properties | the same |
| One cube left out of the mass | through the other cube's center, reported as free | the same |
| Cylinder in a component turned by 30°, axis 2 | X of the component, so 30° from X in the design | the same |

Also tested: undo takes all three axes back at once, Edit Feature to another axis and to the reversed direction (kept through a rebuild) but never to three axes, nothing left to weigh, wrong parameters and a damaged file, the dialog with a body selected before, and Edit Feature with nothing changed. The cost test now covers an axis too: it weighs its two bodies once, and none when another body's material changes.

The tests of the point for placements now make principal axis 1 of the same body beside each point. The axis has to keep the same body in its list, go through the point, and fail where the point fails. This covers a placement moved into another component and out again, a pattern moved the same way, a deleted first placement, features moved to another component, changed links, updated linked files and a component with a slash in its name. Each is also checked in the design opened again.

Tests run at the last commit, `cca53213bf`, all passed:

- `solidcraft-engine`: 489 integration tests chosen by name (construction geometry, mass and measuring, components, placements, links, patterns, Combine, deleting), 846 for schemas and command contracts, and 765 library tests (construction, mass, inertia, command contracts).
- `solidcraft-ui-egui`: 660 library tests chosen by name (dialogs, timeline, icons, command help), 16 integration tests (every dialog's place and width, ribbon, other windows) and the 5 of `icon_audit`.
- `solidcraft-doc`: 397 library tests chosen by name, 306 of them on evaluation cost and reuse, the others on construction geometry, assemblies, renames and pending formats.
- `cargo xtask` `lists`, `assets`, `icons`, `licences --check`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes` and `i18n --check --no-registry`, `rustfmt --check` on the changed files and `scripts/test-format-pending.sh`.

Run earlier on code that has not changed since: the 5 mass tests of `cad-geom` at `469b6870f3`, and the 10 tests of `solidcraft-geom` on mass properties, inertia and principal axes at `7f2525dff5`.

Not run here: the full test suites, clippy, the wasm check and `cargo xtask kernel-cases --coverage`. They are left to CI.

## Screenshots of the behavior (when observable)

To be added.

## Integration status

Built on `claude/mass-center-point` at `a51377e822`, which is based on upstream `main` at `0b976da3bc`. Merge that change first. Checked against `47d91ba1d8` on 25 December 2026: it merges without conflicts. The tests were not run again after a merge.

[#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372) changes some of the same files. This change only adds cases there and takes nothing from it.
