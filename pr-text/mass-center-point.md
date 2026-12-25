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
- A renamed body is still found, also at a further placement of its component. The point also stays on its body when the component or its features move to another component, when a link changes, and when a linked file is updated after a part was moved or renamed in it.
- A body joined into another by Combine counts as the body it is part of now, at the placement that was picked, and the step says so.
- If a body is gone, or none of them has a mass, the step fails with the reason. It never falls back to the origin, to the bodies that are left or to another placement of the same part.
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

Placements of one 20 mm cube, 200 mm apart, with a point on each. The points have to stay in place and on their bodies, and each design is also opened again: a placement moved into another component and out again with undo and redo, a pattern of components moved the same way, the body or its component renamed, its features moved to another component, one placement linked, extracted or replaced, and a linked design or STEP file updated after a part was moved in it. When the first placement is deleted, the step fails and names the body.

Tests run at the last commit, `a51377e822`, all passed:

- `solidcraft-engine`: 459 integration tests chosen by name (construction geometry, mass and measuring, components, placements, links, patterns, Combine, deleting) and 765 library tests (construction, mass, inertia, command contracts). Two of the 459 first stopped for lack of memory beside a build, and passed when run again.
- `solidcraft-doc`: 160 library tests chosen by name (construction geometry, assemblies, placements, renames, pending formats, and the two cost tests of this step).
- `solidcraft-ui-egui`: 659 library tests chosen by name (dialogs, Point window, timeline, icons, command help).
- `cargo check --profile ci --all-targets` for these three crates.
- `cargo xtask` `lists`, `assets`, `icons`, `licences --check`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes` and `i18n --check --no-registry`, `rustfmt --check` on the changed files and `scripts/test-format-pending.sh`.

Run earlier, at `aef22e61e2`: 858 tests for schemas and command contracts, and 364 of `solidcraft-doc` on evaluation cost and reuse. At `e0a67abbed`: the 4 mass tests of `cad-geom`, which has not changed since.

Not run here: the full test suites, clippy, the wasm check and `cargo xtask kernel-cases --coverage`. They are left to CI.

Not tested: a design saved without the bodies of its links, whose linked file changes while the design is closed.

## Screenshots of the behavior (when observable)

To be added.

## Integration status

Based on upstream `main` at `0b976da3bc`. Checked again against `29ae86b186` on 25 December 2026: it merges without conflicts. The tests were not run again after a merge.

[#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372) changes some of the same files. This change only adds cases there and takes nothing from it.
