# STEP Edition 2 refuses PMI drawings

This happens only with #44985 and #44562 together. Each works alone.

## Steps

Run this with `solidcraft-cli run`:

```json
{"commands": [
  {"command": "solid.box", "params": {"length": 10, "width": 10, "height": 10, "body_name": "Box"}},
  {"command": "annotation.plane.add", "params": {"on": {"view": "top"}}},
  {"command": "annotation.datum.add", "params": {"plane": 2, "controls": {"face": [5, 0, 5]}, "at": [0, -10]}},
  {"command": "file.export_step", "params": {"path": "box.step", "pmi": true, "ap242_edition": 2}}
]}
```

## Result

No file is written:

```text
AP242 edition 2: #212 DRAUGHTING_PRE_DEFINED_COLOUR is outside the supported writer records
```

The same with `pmi_form: "drawings"`, with every file ending, and with or without `check_uncertainty`. With `pmi_form: "data"`, or with Edition 1, 3 or 4, the file is written.

With `dry_run: true` the reply for Edition 2 names the drawings as if they would be written. The check runs only when the file is written.

## Expected

Edition 2 is written with its drawings, like the other editions.

## Cause

#44562 checks every Edition 2 file against a list of the records SolidCraft writes (`simple` and `partial` in `solidcore/crates/solidcore-record/src/step/p21/edition_two.rs`). The drawings of #44985 are not on that list. The message names only the first record. A comparison of an Edition 1 file with the names in `edition_two.rs` gives these 16:

`ANNOTATION_PLANE`, `CHARACTERIZED_ITEM_WITHIN_REPRESENTATION`, `COMPLEX_TRIANGULATED_SURFACE_SET`, `COORDINATES_LIST`, `CURVE_STYLE`, `DRAUGHTING_CALLOUT`, `DRAUGHTING_MODEL`, `DRAUGHTING_MODEL_ITEM_ASSOCIATION`, `DRAUGHTING_PRE_DEFINED_COLOUR`, `DRAUGHTING_PRE_DEFINED_CURVE_FONT`, `REPOSITIONED_TESSELLATED_ITEM`, `TESSELLATED_ANNOTATION_OCCURRENCE`, `TESSELLATED_CURVE_SET`, `TESSELLATED_GEOMETRIC_SET`, `TESSELLATED_ITEM`, `TESSELLATED_SHAPE_REPRESENTATION`

Whichever pull request is merged second has to add them, with their fields. Links from known records to the new ones may need a change too.

## Test

`step_export_declares_the_edition_asked_for_and_changes_nothing_else` in `crates/engine/src/cmd/file.rs` is already on `main`. It fails on the merge with this message, so CI will show the error.

## Tested on

A local merge of #44985 (`e79c79d4da`), #44957 (`5efc33dd84`), #44562 (`894481d7a9`) and `main` (`aebc7b8a6f`), Linux.
