STEP and IGES export: the curves of sketches go into the file when you ask for them

Fixes #40200
Part of #40208 ([3D curves, surfaces and Forms in one workflow](https://github.com/tangency-labs/solidcraft/issues/40208))

## Change

A 3D sketch is often the thing you want to send: a rim line, a cable path, the centre line of a tube. Until now it could not leave SolidCraft as STEP or IGES. A design with only a 3D sketch was refused with "nothing to export: the design has no bodies", and beside a body the curves were left out without a word.

The STEP and IGES exports now write the curves of sketches when you ask for them:

- **In the app:** File › Export › CAD & 2D › STEP options… has a **Sketch curves** checkbox, and there is a new IGES options… row with the same one. It starts off for each export. A right-click on a sketch in the Browser has **Export STEP or IGES…**, which writes that sketch alone.
- **As a command:** `file.export` and `file.export_step` take `sketch_curves`: `true` for every visible sketch, or a list of sketches by name or id. `sketch_curves_only` leaves the bodies out.

```json
{"command": "file.export", "params": {"path": "rim.step", "sketch_curves": ["Rim line"]}}
```

Each sketch is one named set of curves where the design has it. In a STEP assembly it is in its component's product, so it follows the component's placement. Lines, arcs, circles, ellipses and splines are exact. Construction curves, centre lines and points are left out. A linked curve that the sketch knows by its points alone is written as a spline through them, and the reply names the curve and says how far off it can be. A sketch with nothing to write gives a message instead of an empty file.

Without the option the files are as they were.

How a file names and groups the curves is written down in `docs/formats/sketch-curves.md`, so that an import ([curves from STEP and IGES as sketches, #35301](https://github.com/tangency-labs/solidcraft/issues/35301)) can turn each set back into one sketch. The set has the sketch's name and each curve the id it has in the sketch.

Choices the issue left open:

- **Hidden sketches.** `true` writes what the view shows. A sketch given by name is written also when it is hidden, as a body given by name is.
- **A sketch that is hidden at some placements only.** A STEP assembly holds a component once, so its curves are at every placement, and a warning says so. A flat STEP file and an IGES file hold one set for each placement that is shown. The first has the sketch's name, each other one also names its occurrence: `Rim line (Rim:2)`.
- **Nothing to write.** A named sketch without curves is refused by name. With `true` it is a warning, and the export is refused only when the file would hold nothing.
- **IGES in the app.** IGES export had no window, so there was no place for the checkbox. The new row opens one with only that option. The plain STEP and IGES rows still go straight to the save dialog.
- **Curves without an exact form.** Only a linked curve that the sketch keeps as points falls under this. There is no curve behind the points to measure against, so the spline goes through every one of them and breaks at corners. The warning gives the farthest it can be from the straight pieces that the sketch draws.
- **Other writers.** `writer: "cadmpeg"` and the formats that hold no curves refuse `sketch_curves` instead of dropping it.

Changes a default: no

## Validation

The last commit is `11668e5a47844da3fb2489949daa364ac771967b`. It touches only how `file.export` reads `sketch_curves_only`, in `solidcraft-engine`. What was run again on it is marked **last commit**. The rest ran on `bb8b846e2e` or `f641c70f55`, the two commits before it, which differ in the new export tests alone. All on Linux.

The example sketch below, exported by the command-line program and read back by a small script of its own, against the values in the issue. The new tests check the same with a small reader in the test file:

| | Expected | STEP | IGES |
|---|---|---|---|
| Entities of the sketch | 3 in one set "Rim line" | 1 set with a line, an arc and a spline | 1 group (402), 1 each of 110, 100, 126 |
| Length of the line | 30.000 mm | 30.000000 mm | 30.000000 mm |
| Length of the arc | 15.708 mm | 15.707963 mm | 15.707963 mm |
| Control points of the spline | within 0.000001 mm | the same numbers | the same numbers |
| Component moved by (100, 0, 0) | 100 mm along X | the product is placed at (100, 0, 0) | every point has X + 100 |
| Volume of the solid beside it, read back in SolidCraft | 40 × 30 × 5 = 6000 mm³ | 6000 mm³ within 0.000001 | 6000 mm³ within 0.000001 |

- **Last commit:** `cargo test -p solidcraft-engine --test step_export_regressions`: 10 passed, 7 of them new. They cover the table, a design with only a 3D sketch, one sketch without the bodies beside it, construction curves left out, a sketch without curves, planar sketches with an ellipse and a circle, and every refusal.
- **Last commit:** `solidcraft-engine --test integration`, every schema test and those with export in the name: 850 passed. One is new: the type, the schema and the command read the new parameters the same. The key lists of the two export commands have the new names.
- `solidcraft-engine --lib`, the file commands: 342 passed.
- `solidcraft-kernel-solidcore`: `step_export_bytes` 2 passed, which compares STEP files byte for byte with the stored ones, `--lib step_` 387 passed, `--lib iges` 50 passed.
- `solidcraft-io --lib`, STEP, export, assembly and format tests: 83 and 44 passed. `solidcraft-kernel --lib`: 66 passed. `solidcraft-kernel-api --lib`: 46 passed. `solidcraft-doc --lib project`: 100 passed, and the new `export_curves` test.
- `solidcraft-mcp --lib`: 326 passed, all of them.
- `solidcraft-ui-egui --lib`: File menu, STEP and IGES options and the Browser row 35 passed, also at 640 × 480 in German. Context menus, file picker, dialogs and translations: 413 passed.
- In `solidcore/`: `cad-geom` 628, `solidcore-record` 101 and `solidcore-step` 453 passed, clippy with `-D warnings` clean.
- **Last commit:** `cargo clippy --all-targets -- -D warnings` on the eight changed app crates: clean.
- `cargo xtask wasm` passed, 61 crates. `cargo xtask web-offline-test` passed.
- **Last commit:** `cargo fmt --all --check` and `cargo xtask` `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files` and `ui-text-ids`: passed.
- `cargo xtask i18n --check` and `kernel-cases --coverage`: passed.
- `cargo xtask shared` passed: 24 shared crates build and test on their own.
- The same three designs exported by the command-line program before and after: without the option, the STEP and the IGES file of the sketch beside the plate and of the moved component are the same byte for byte.

The `solidcraft-ui-egui` tests ran without optimisation to fit the memory of the machine.

## Screenshots of the behavior

### The example sketch

A 3D sketch **Rim line**: a line of 30 mm, an arc of ⌀20 over 90° on a tilted plane, and a spline on five control points. Alone, and beside a plate of 40 × 30 × 5 mm:

![The 3D sketch alone](sketch.png)
![The 3D sketch beside a plate](beside.png)

### The files, before and after

The sketch alone, before, to STEP and to IGES, with `sketch_curves` or without it:

```text
error: step 6 (file.export): nothing to export: the design has no bodies
```

After, with `"sketch_curves": true`, to STEP:

```text
#25=TRIMMED_CURVE('w1',#23,(#20,PARAMETER_VALUE(0.0)),(#24,PARAMETER_VALUE(30.0)),.T.,.PARAMETER.);
#33=TRIMMED_CURVE('w2',#30,(#31,PARAMETER_VALUE(0.0)),(#32,PARAMETER_VALUE(1.5707963267948966)),.T.,.PARAMETER.);
#38=B_SPLINE_CURVE_WITH_KNOTS('w3',3,(#10,#34,#35,#36,#37),.UNSPECIFIED.,.F.,.U.,(4,1,4),(0.0,0.5,1.0),.UNSPECIFIED.);
#39=GEOMETRIC_CURVE_SET('Rim line',(#25,#33,#38));
#40=GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION('only-on',(#39,#13),#9);
#41=SHAPE_REPRESENTATION_RELATIONSHIP('','',#18,#40);
```

and to IGES (parameter data of the line, the spline and the group with its name):

```text
110,1.0,2.0,3.0,11.0,22.0,23.0,0,1,3;                                  1P      1
126,4,3,0,0,1,0,0.0,0.0,0.0,0.0,0.5,1.0,1.0,1.0,1.0,1.0,1.0,1.0,      11P      8
1.0,1.0,0.0,0.0,0.0,10.0,5.0,2.0,20.0,-5.0,4.0,30.0,5.0,6.0,          11P      9
40.0,0.0,8.0,0.0,1.0,0.0,0.0,0.0,0,1,13;                              11P     10
402,3,1,7,11,0,1,17;                                                  15P     12
406,1,8HRim line;                                                     17P     13
```

Entities in the files of the sketch beside the plate:

| | STEP before | STEP after | IGES before | IGES after |
|---|---|---|---|---|
| Solid | 1 | 1 | 1 (186) | 1 (186) |
| Named set of curves | 0 | 1 | 0 | 1 (402) |
| Line, arc, spline of the sketch | none | 1 each | none | 1 each (110, 100, 126) |

### In the app, 1280 × 720

1. File › Export › CAD & 2D has the new row **IGES options…** under **IGES…**:
![The export menu with IGES options](menu.png)
2. **STEP options…** with **Sketch curves** ticked. It starts unticked each time:
![The STEP options with Sketch curves ticked](step-options.png)
3. **IGES options…** with the same checkbox ticked:
![The IGES options with Sketch curves ticked](iges-options.png)

   The save dialog that follows is the system's own.
4. A right-click on the sketch in the Browser: **Export STEP or IGES…** writes this sketch alone:
![The sketch's menu in the Browser](browser.png)

### Small window, 640 × 480

The menu fits. The STEP options are higher than the space there is, so the card scrolls, as it did before, and the checkbox is at its end:
![The export menu in a small window](small-menu.png)
![The STEP options in a small window, scrolled to Sketch curves](small-step.png)

## Integration status

Checked against `main` at `47d91ba1d8` (25 December 2026): merges without conflicts, not merged in. Both sides change `dialogs.rs`, `dialogs_dense.rs`, `cmd/file.rs`, `cmd/mod.rs`, `eval.rs` and `docs/mcp.md`, in different places.

- The STEP writer is in `solidcore/crates/solidcore-step`. The IGES writer stays where it was, in the adapter `crates/kernel-solidcore`, and takes the ends of each curve from the same solidcore function as the STEP writer. Moving the whole IGES writer into `solidcore/` would be a change of its own.
- The first commit does not build by itself. The third one completes it.
- Reading the curves back as a sketch is not part of this ([#35301](https://github.com/tangency-labs/solidcraft/issues/35301)).
