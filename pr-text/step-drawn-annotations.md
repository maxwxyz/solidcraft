# STEP import: annotations a file only draws are listed with their faces and views, instead of 60 general warnings

## Change

A STEP file can hold a tolerance as data (type, value, datums, faces) or only as a drawing: lines and filled triangles that look like a tolerance frame. SolidCraft reads the data. For a file that only has drawings, an import with PMI said "0 datums, 0 tolerances" and gave one general warning for each drawing, so the part looked as if it had no requirements.

This adds the command `annotation.graphics.list`. For each drawing it gives the name, the kind the file calls it, the faces it points to (with their names in the design, where the design has them), the saved views that show it, its annotation plane, its size in mm, its number of points, and whether the same file also holds that requirement as data.

- `file.insert_step` and `doc.open` with `pmi: true` count the drawings in `pmi.drawings`: how many there are, how many have no data behind them, and how many annotations only have a place.
- The general warnings become one that says the same and names the command. It appears for the files that gave the general warnings before; other files get no new warning.
- A drawing never counts as a tolerance or a datum, and no value is read from its lines.
- Nothing new is saved. The command reads the STEP text a design keeps anyway, so it also works on designs imported earlier. Nothing is shown in the window yet.
- Limits for each file: 10,000 drawings, 1,000,000 points, 2,000,000 triangles, 32 sets inside each other. A wrong index, a loop or a missing view gives one message, and the part and the other drawings still come in.

Not read yet, and named in `not_read`: trimmed curves, splines and other curve types, and tessellated items other than curve sets and triangulated surface sets. Coordinates are in the part's own axes: where an assembly places the part is not applied.

The page `docs/formats/step-drawn-annotations.md` says what is read.

Part of #36564.

Changes a default: no

## Validation

Run on commit `96d480f527`. The tests of `solidcore-step` and `solidcraft-kernel-solidcore`, the Clippy runs of `solidcore-record`, `solidcraft-ui-egui` and `--no-default-features`, and the replies below are from `1f31231a19`; the only change between the two is in an engine test.

Counts over the 17 public NIST AP242 files, read twice: by the reader's own test, and through `file.insert_step` with `pmi: true` followed by `annotation.graphics.list` in the command line build. In every file, the counts in the import reply equal those of the list.

| | Expected | Measured |
|---|---|---|
| Annotations | 900 | 900 |
| with a drawing | 800 | 800 |
| of these also held as data | 681 | 681 |
| FTC-08, graphics only: drawings | 60 | 60 |
| FTC-08, graphics only: tolerances and datums | 0 | 0 |

The reader's test also reads the five NIST AP203 files: 141 annotations, 141 drawn, none held as data.

- `cargo test -p solidcore-step --lib -- --include-ignored drawing tessellated`: 19 passed. They cover circles and ellipses, polylines, filled triangles, inches, nested placements, placeholders, each limit, and broken records. The ignored one is the NIST count above; it needs the files in `SOLIDCORE_STEP_CORPUS`.
- `cargo test -p solidcraft-kernel-solidcore --lib -- step_in`: 335 passed, 6 ignored.
- `cargo test -p solidcraft-engine --lib` with the filters `drawing_gdt`, `annotation`, `doc_open_says_what`, `hostile_params`, `schema`, `coverage`, `body_index`, `insert_step`, `label`: 570 passed. This includes `hostile_params_never_panic` and a new test that imports a file with a drawing with data, one without, a placeholder and a broken one, saves the design, opens it again and lists them.
- `cargo test -p solidcraft-ui-egui --lib -- copy_read_audit`: 2 passed. The new command runs on a copy of the design, so it does not hold the window.
- `cargo xtask wasm`: 61 crates build.
- Clippy with `-D warnings`, all targets: `solidcore-step`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-engine`, `solidcraft-ui-egui`. Library only: `solidcore-record`. Also `solidcraft-kernel` with `--no-default-features`.
- `cargo fmt --all --check`, and `cargo xtask` with `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-containers`, `ui-modules`, `raw-files`, `ui-text-ids`, `assets`, `icons`, `skills`, `licences --check`, `i18n --check`, `kernel-cases --coverage`: all pass.

No line of an existing test changed.

## Screenshots of the behavior (when observable)

Nothing changes in the window, so these are the replies. The file is the public NIST test case FTC-08 in its graphics-only version, `nist_ftc_08_asme1_ap242-e1-tg.stp`.

**Before**, as described in #36564 for SolidCraft 0.71.0: 0 datums, 0 tolerances, and 60 general warnings of the kind "tessellated geometry TESSELLATED_ANNOTATION_OCCURRENCE is not supported yet".

**After**, `file.insert_step` with `pmi: true` (the fields that matter here):

```json
{
  "bodies": ["PartBody", "BRepFtrWithContract"],
  "pmi": {
    "datums": 0,
    "drawings": { "drawn": 60, "place_only": 0, "without_data": 60 },
    "tolerances": 0
  },
  "warnings": [
    "property `pmi validation property` has no text value; skipped (×65)",
    "property `tessellated validation property` has no text value; skipped (×3)",
    "the file draws 60 annotations (tolerance frames, datums, dimensions, notes) and holds no value or other data for 60 of them. Drawings are not brought in as tolerances: annotation.graphics.list says what each one is"
  ]
}
```

One of the 60 drawings from `annotation.graphics.list`. This file gives the part as triangles, so its faces have no names in the design:

```json
{
  "feature": 7, "item": 25921, "name": "Flatness.1", "kind": "flatness",
  "views": ["MBD_A"],
  "faces": [{ "record": 7581 }],
  "data": [],
  "plane": { "origin": [146.0182500006, 0.0, 0.0], "normal": [1.0, 0.0, 0.0], "x": [0.0, -1.0, 0.0] },
  "drawn": {
    "points": 313, "size_mm": [96.106881, 31.923195],
    "min": [-19.981552, -198.016129, -29.923691], "max": [-19.981552, -101.909248, 1.999504]
  }
}
```

One of the 52 drawings of `nist_ftc_08_asme1_ap242-e2.stp`, which has exact faces and also holds the tolerance as data (its plane and box left out here):

```json
{
  "feature": 3, "item": 1232, "name": "Feature Control Frame (53)", "kind": "perpendicularity",
  "views": ["MBD_A"],
  "faces": [{ "body": "Extrude (2)", "face": "F3:face:17", "record": 5872 }],
  "data": [{ "kind": "tolerance", "record": 431 }],
  "drawn": { "points": 532, "size_mm": [41.675508022308236, 6.350000388920318] }
}
```

A copy of the graphics-only file with three faults put in by hand: a line that names point 9 of 2, a set that holds itself, and a view whose camera is missing. Both bodies and the other 58 drawings come in, and `pmi.not_read` has one message for each fault:

```json
[
  "view `MBD_B` (#59001): it has no camera: #58966 is not in the file",
  "drawing `Flatness.1` (#25921): #25286: tessellated index refers to a missing vertex",
  "drawing `Flatness.2` (#26116): #26106 holds itself"
]
```

## Integration status

Based on `main` at `47d91ba1d8`.
Newer commits of `main` are not merged yet, and nothing was run on a merge with them. Open pull requests that touch neighbouring code: #38945, #39072, #40678, #40762.
