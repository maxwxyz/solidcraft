## Change

A part's dimensions, datums and tolerances can sit on the 3D model itself (PMI, product and manufacturing information). When a new version of the part arrives, someone has to find out what became stricter, what became looser and what only looks different. Until now that meant reading two models side by side.

This adds one command, `annotation.compare`. It reads a saved version of a design and lists what became of every dimension, datum feature and feature control frame in the open design. It is for scripts, plugins and the assistant. It only reads: it opens no dialog, changes neither design and writes nothing. There is no window and no report yet.

Part of #36628.

Changes a default: no

**What each row says**

| Result | Meaning |
|---|---|
| `unresolved` | Not known. Several could be it, its face isn't found, or it can't be proven that it is the same one. Never read as equal or as moved |
| `moved_to_other_faces` | The same requirement, on faces or edges that are surely others, or on another placement of the same part |
| `changed` | Different in a way that is neither tighter nor looser: another datum order, another modifier, another size, a trimmed face, a face turned over, a datum that moved |
| `tighter`, `looser` | The new limits lie inside the old ones, or the other way round |
| `added`, `removed` | Only in one of the two versions |
| `presentation_only` | Only its place, its leader or how its limits are written |
| `unchanged` | The same |

Each row has the old and the new value, the faces, and every reason on its own with its difference. A bore that got a tighter tolerance and a moved leader has two reasons, not one.

**How two versions are matched**

- First by the annotation's id and its component. An id alone isn't trusted: if the two have neither a face nor a datum letter in common, a better counterpart is looked for first.
- Then by type, datum letters and face names, only where exactly one fits. `matched_by` names the way, so these can be shown as proposals to confirm.
- Where several fit, all of them stay `unresolved` and list up to 20 candidates.
- If the two files have no feature in common, nothing is matched and a warning says so.

**What is compared**

- Values are compared in mm and degrees. Showing a design in inches instead of mm changes nothing.
- Tighter and looser are only said of the same size on the same faces. A tolerance on a bore that went from 12 to 14 mm is `changed`, whatever its new value is.
- A frame is read from its datums. If one of them moved, the frame is `changed`. If it isn't certain what a datum is on, the frame is `unresolved` too. A flat datum face that was only trimmed still gives the same plane, so only the datum's own row says it.
- A bore that was deleted and drilled again in the same place has a wall with a new name. That isn't a move. It stays `unresolved`, with the reason, for a person to confirm.
- A trimmed flat face gives the area it lost and the area it gained. A curved face gives its old and new area.
- Without `path`, the design's own file is used: what changed since the last save.

**What it doesn't do yet**

- Notes, and where a component is placed in an assembly, aren't compared.
- Fit codes such as H7 are compared as text. Their limits in mm aren't known here.
- On a curved face, lost and gained area aren't told apart.
- Construction planes and axes, and curves of other sketches, aren't followed on the model. A dimension on one that lies differently on its annotation plane now is `unresolved`.
- A design file keeps no older versions inside, so there is no choice of revision, only of a file.
- Window, review marks and the supplier report of #36628 are left for later steps.

Limits: 20,000 requirements per version, 1,000 rows per reply (200 if not given, `offset` for the next ones), 2,000 changed faces, edges and corners measured. What is past the last limit is `unresolved`, with the reason.

The command also joins the lists of commands that read a file, so a plugin or the assistant needs the same permission for it as for other file reading.

## Validation

Run on Linux at 13bde42044. All passed unless noted.

| What | Result |
|---|---|
| Tests of model annotations and drawing tolerances (`drawing_gdt`, `annotation_compare`), 21 of them new | 66 passed |
| `cad-geom`: points, cylinders and measured values (`loop_flatten`, `cylinder`, `expected_measure`), 1 of them new | 30 passed |
| Hostile parameters for every command (`hostile_params_never_panic`) | 5 passed |
| Command schemas (`schema::`) | 411 passed |
| Plugins and their permissions (`plugin::`) | 298 passed, 1 ignored |
| A selection of tests that go over all commands, files and naming | 200 passed, 3 ignored |
| `solidcraft-ui-egui`: file permission of the assistant, reading on a copy, all commands, run at 0b34136d6e | 85 passed, 2 ignored |
| `solidcraft-doc`: model annotations (`annotations`) and finding faces and edges by name (`name_lookup`), run at 0b34136d6e | 30 passed, 1 ignored |
| Clippy with `-D warnings`, all targets, for `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-egui`, `cad-geom` | clean |
| `xtask fmt --check`, `i18n --check`, `kernel-cases --coverage`, `lists`, `layers`, `app-geometry`, `mesh-decisions`, `assets`, `licences --check`, `skills`, `ui-containers`, `ui-modules`, `ui-text-ids`, `package-includes`, `maths-copies`, `raw-files` | passed |

The two rows marked 0b34136d6e weren't repeated: neither crate's own code has changed since that commit.

Not run here: the whole engine test suite, `cargo xtask ci` as one run, and the browser (wasm) checks. These are left to CI.

The new tests cover the examples of the issue that need no window, with values worked out by hand:

- A tighter bore and a moved leader are two reasons. ±0.05 to ±0.02 is 0.06 mm less.
- The same design shown in inches is unchanged.
- A trimmed top of 3200 mm² has 2400 mm² left and lost 800. A longer box gained 400.
- Swapped datum order and another modifier are `changed`, never tighter or looser.
- Twins that can't be told apart, and copies of a pattern that were numbered anew, stay `unresolved`.
- A position tolerance that went from 0.1 to 0.05 while its bore grew from ⌀12 to ⌀14 is `changed`, never tighter.
- A frame that names a datum on a renumbered hole is `unresolved`. One whose datum moved is `changed`.
- A bore drilled again from the other side stays `unresolved`. A sheet that was turned over is `changed`, flat or curved.
- The same edge measured on the other placement of a part is `moved_to_other_faces`.
- A missing file, a broken file and another design are refused or matched with nothing.
- 3,007 annotations are read page by page. More than 20,000 are refused.

Time with the command line tool in the `ci` build, opening both files included:

| Case | Time |
|---|---|
| The example below, 7 requirements | 0.07 s |
| 200 frames on the walls of 200 holes, plate made thinner, so every wall is measured | 0.34 to 0.37 s |
| 19,007 requirements | 0.49 to 0.74 s |

If the saved file was written by another build of SolidCraft, its model is rebuilt first. With both files of the plate with 200 holes from another build, the call took 1.2 to 2.1 s.

## Screenshots of the behavior (when observable)

There is nothing to see in the window. This is a real call on the command line.

The part is a block of 80 × 40 × 30 mm with a ⌀12 bore, three datums, one dimension and three frames, saved as `before.sc`. Then four things were changed and it was saved as `after.sc`:

1. the bore's tolerance from ±0.05 to ±0.02,
2. the datum order of the profile frame from A, B, C to A, C, B,
3. the leader of the cylindricity frame, to the other side of the same bore,
4. a notch, 20 mm long, cut into the top.

```
solidcraft-cli exec --in after.sc annotation.compare '{"path": "before.sc"}'
```

The reply, shortened: only the changed rows, and of each version only the text. Reasons and values are as returned:

```
{
  "counts": [{"change": "changed", "count": 3}, {"change": "tighter", "count": 1}, {"change": "presentation_only", "count": 1}, {"change": "unchanged", "count": 2}],
  "total": 7,
  "rows": [
    {"kind": "datum", "id": 6, "change": "changed", "before": "C", "after": "C", "face": "F1:+y",
     "causes": [{"added_mm2": 0.0, "after": 2086.902664471, "before": 2286.902664471, "change": "changed", "delta": -200.0, "lost_mm2": 200.0, "unit": "mm2", "what": "scope", "why": "the face covers another area now"}]},
    {"kind": "frame", "id": 7, "change": "changed", "before": "⌓ | 0.1 | A | B | C", "after": "⌓ | 0.1 | A | C | B", "face": "F2:side",
     "causes": [{"after": ["A", "C", "B"], "before": ["A", "B", "C"], "change": "changed", "what": "datums", "why": "the same datums in another order"}]},
    {"kind": "frame", "id": 9, "change": "changed", "before": "⏥ | 0.02", "after": "⏥ | 0.02", "face": "F1:+z",
     "causes": [{"added_mm2": 0.0, "after": 2400.0, "before": 3200.0, "change": "changed", "delta": -800.0, "lost_mm2": 800.0, "unit": "mm2", "what": "scope", "why": "the face covers another area now"}]},
    {"kind": "dimension", "id": "k1", "change": "tighter", "before": "⌀12 ±0.05", "after": "⌀12 ±0.02", "face": "F1:-y|F2:side",
     "causes": [{"after": {"lower": -0.02, "max": 12.02, "min": 11.98, "text": "±0.02", "upper": 0.02}, "before": {"lower": -0.05, "max": 12.05, "min": 11.95, "text": "±0.05", "upper": 0.05}, "change": "tighter", "delta": -0.06, "unit": "mm", "what": "tolerance", "why": "the new limits lie inside the old ones"}]},
    {"kind": "frame", "id": 8, "change": "presentation_only", "before": "⌭ | 0.05", "after": "⌭ | 0.05", "face": "F2:side",
     "causes": [{"after": [34.0, 20.0, 15.0], "before": [46.0, 20.0, 15.0], "change": "presentation_only", "unit": "mm", "what": "leader", "why": "its leader ends at another point of the same face or edge"}]}
  ]
}
```

By hand:

- Bore: 12 ± 0.05 is 11.95 to 12.05, 0.10 wide. 12 ± 0.02 is 11.98 to 12.02, 0.04 wide. Difference −0.06 mm.
- Top: 80 × 40 = 3200 mm². The notch takes 20 × 40 = 800 mm², 2400 mm² are left.
- Back, datum C: 80 × 30 − π × 6² = 2286.90 mm². The notch takes 20 × 10 = 200 mm².

The checksum of `before.sc` was the same before and after the call.

## Integration status

- Based on `main` at 47d91ba1d8, start commit 17a427ae84. `main` hasn't been merged in since.
- Code commit: 13bde42044.
- The maths on points and circles is in `solidcore/crates/cad-geom`, with one new function, `same_ends`. The matching and the words are in the engine.
- No design format change, no new dependency, no new window or setting.
- The command's name and messages are in `assets/locales/pending/pmi-compare-versions.json`.
- The matching works with the ids designs have today. If #36632 brings ids that survive more edits, more rows can be matched for certain.
