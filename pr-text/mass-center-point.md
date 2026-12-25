# Construct: a point at the center of mass that follows the bodies and their materials

Branch: `claude/mass-center-point`

---

## Change

The center of mass was only a figure to read. To hang a part from it, put a sketch on it or place a joint there, you had to type its coordinates into a point, and do it again after every change of the design.

Point at Center of Mass, in the Construct menu, makes a construction point there. It is a step of the timeline: pick one or more bodies, and the point is worked out again on every rebuild. Sketches, planes, joints and patterns use it like any other construction point. Edit Feature opens it again with its bodies. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). This is the first of three steps. The axes and the buttons in the Properties window build on it.

```json
construct.point.mass_center { "bodies": ["A", "B"], "name": "Balance" }
```

How it decides:

- It weighs the bodies as the Center of Mass command does: exact volume times the density of the material. Both now use the same code (`crates/doc/src/weigh.rs`), so the two agree.
- It takes the bodies as they are at its step. A change to their shape, their material or Include in Mass moves it. A cut made after it does not.
- One later step does move it: a Move of all its bodies takes the point along, as it does for any construction built on bodies ([#10127](https://github.com/tangency-labs/solidcraft/issues/10127)). The `leave` list of the Move keeps it in place.
- Bodies left out of the mass do not count. A surface body does not count either, and the step says so.
- A renamed body is still found. A body joined into another by Combine counts as the body it is part of now, and the step says so.
- If a body is gone, or none of them has a mass, the step fails with the reason. It never falls back to the origin or to the bodies that are left.
- In a component the point is in that component's coordinates, so it moves with the component.
- A step inside a component sees each of its bodies once. Two placements of the same body are refused there, and the message says to activate the root, where both can be weighed.
- A design without such a step does no extra mass calculation.

Not part of this: one point for a whole assembly with moving parts.

Changes a default: no

## Validation

Two 20 mm cubes, A centered at (10, 10, 10) and B at (90, 10, 10). All values in mm, compared to within 1e-9, those of the sketch to within 1e-6:

| Case | Expected | Measured |
|---|---|---|
| Same material | (50, 10, 10) | (50, 10, 10) |
| B twice as dense | (63.333, 10, 10) | (63.333, 10, 10), the same as Center of Mass |
| Density of B's material edited to three times that of A | (70, 10, 10) | (70, 10, 10) |
| B 40 mm long, from x = 80 to 120, same material | (70, 10, 10) | (70, 10, 10), the same after saving and opening again |
| B's Include in Mass turned off | (10, 10, 10) | (10, 10, 10) |
| B cut in half after the point | (50, 10, 10) | (50, 10, 10) |
| Both bodies moved 5 mm up after the point | (50, 10, 15) | (50, 10, 15) |
| Sketch on a plane through the point, B 20 mm, 40 mm and 20 mm long | x = 50, 70, 50 | x = 50, 70, 50, the last two in the design opened again |
| Point in a component moved by 100 mm | (110, 10, 10) in the design, (10, 10, 10) in the component | the same |

Also tested: undo of a material change, a renamed body, a body joined into another by Combine, a deleted body, a body opened by Unstitch, all bodies left out of the mass, a perforated sheet, two placements of one part, wrong parameters, the dialog with bodies selected before, Edit Feature with nothing changed and with a body taken out, and the Type row of the Point tool.

A cost test counts the bodies that are weighed: 0 in a design without the step, 2 for a point on two bodies, 0 when only another body's material changes or a later feature is added.

Tests run at `e145cef7f8`, all passed. Those of `solidcraft-doc` and the 858 ran at `aef22e61e2`, which has the same engine and document code:

- `solidcraft-engine`: 210 integration tests (construction geometry, mass and measuring), 858 for schemas and command contracts, and 548 library tests chosen by name (construction, mass, inertia, command contracts).
- `solidcraft-ui-egui`: 643 library tests chosen by name (dialogs, Point window, timeline, icons, command help).
- `solidcraft-doc`: 90 tests on construction geometry, references and pending formats, and 364 on evaluation cost and reuse.

At the last commit, `e0a67abbed`, which only changes a test in `solidcore/crates/cad-geom`: the 4 mass tests of `cad-geom`.

Also at `e0a67abbed`: `cargo xtask` `lists`, `assets`, `icons`, `licences --check`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes` and `i18n --check --no-registry`, `rustfmt --check` on the changed files and `scripts/test-format-pending.sh`: passed.

Not run here: the full test suites, clippy, the wasm check and `cargo xtask kernel-cases --coverage`. They are left to CI.

## Screenshots of the behavior (when observable)

To be added.

## Integration status

Based on upstream `main` at `0b976da3bc`. Checked again against `29ae86b186` on 25 December 2026: it merges without conflicts. The tests were not run again after a merge.

[#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372) changes some of the same files. This change only adds cases there and takes nothing from it.
