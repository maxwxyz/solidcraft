# STEP import: the holes an AP242 file describes are listed with their body

## Change

A STEP file can say more about a hole than its shape shows: that it is a counterbore for a screw, that it is 8 mm H7, how deep it was meant to be. Until now SolidCraft dropped these records and kept only the faces. Now an import lists them, so a person or a script preparing a quote, an inspection or a machining job gets what the sender wrote instead of guessing it from the shape.

- **Where:** the replies of `file.insert_step` and `doc.open` have a new part `file_holes`, and so has `inspect.holes`. It lists the holes by body, marked `source: "file"`. The holes `inspect.holes` measures on the faces stay as they were; the two lists are never merged.
- **What:** round hole, counterbore, countersink, counterdrill and spotface, each with diameter, depth or through, bottom, tolerances, position, axis and its faces on the body. Lengths come out in millimetres and angles in degrees, whatever the file's units.
- **Only what the file says:** nothing is recognised from the shape and nothing missing is filled in. No feature is made and the design's file format does not change.
- **Assemblies:** a hole belongs to its part. `inspect.holes` lists it at every place the part has.
- **What is wrong is said on the hole** (`findings`): a stated diameter that is not the cylinder's, a hole without a face, a face in two holes, a size without a unit, statements that exclude each other. `not_read` names what was left out, such as a kind of hole the reader does not know.
- **Later changes:** the sizes stay the file's. When the design has since resized the hole, shifted it in the body, remade its wall or cut it away, `inspect.holes` says so on it.

The standard has two valid ways to write a hole, two for a tolerance and two for its faces. All are read, and `record` names the one a hole uses. The names and rules come from the published AP242 schema (edition 4). `docs/step-import.md` has the table.

The list is part of the import's report, so it is still there after saving and reopening.

**Limits:** a fit such as H7 is passed on as written, its deviations are not worked out. The older of the two forms has no place for tolerances. Threads are only named in `not_read`. Pockets, slots, process plans and holes that belong to an assembly instead of a part are not read, and a STEP export does not write the records. Files read by the cadmpeg reader have no list.

Part of #36642.

Changes a default: no

## Validation

At da96a85dcd:

- `solidcraft-engine --test integration`, filters `cmd::holes`, `cmd::file`, `step_merge` and `schema`: 893 passed, 5 of them new.
- Clippy with `-D warnings` and all targets: clean for `solidcraft-engine`. For `solidcore-record`, `solidcore-step`, `solidcraft-kernel-api`, `solidcraft-kernel-solidcore` and `solidcraft-doc` it was clean at 9d3a0d01df, and they have not changed since.

At 9d3a0d01df, for crates that have not changed since:

- `solidcore-step --lib`: 475 passed. The hole tests cover every kind, both forms, both kinds of tolerance, both ways to the faces, inches, missing units and hostile records.
- `solidcraft-kernel-solidcore --lib`, filter `step_in`: 339 passed, 5 of them new.

At 1a05133917, before one message was reworded and two expressions were written the way Clippy asks:

- `solidcraft-doc --lib`, filters `import`, `model_cache` and `eval_cost`: 91 passed.
- `solidcraft-engine --lib`, the import, file, hole and schema tests and `hostile_params_never_panic`: 1268 passed, 1 failed. `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed` fails only when it runs in one process with `a_step_file_opens_at_once_when_the_session_does_not_wait_or_is_stopped`, which holds back all import checks of the process. Alone it passes (3 of 3 runs). Test programs built without this change fail the same way when the two run together (5 of 6 runs).
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `skills`, `maths-copies`, `raw-files` and `licences --check`: passed. The panic site check, run for `solidcore-step`, finds no new site.

**Speed.** One pass over the file's records, then every hole goes by id. Median of 5 runs of the hole reading, beside the time to parse the same text, measured with a temporary test that is not part of this change:

| Records | Holes | Parse | Read the holes |
|---|---|---|---|
| 200,027 | 0 | 178 ms | 22 ms |
| 1,000,027 | 0 | 835 ms | 115 ms |
| 4,000,027 | 0 | 3.4 s | 0.54 s |
| 4,011,027 | 1,000 | 2.9 s | 0.54 s |
| 4,110,027 | 10,000 | 3.0 s | 0.53 s |

A whole import is far more than parsing: 400 plates in 213,813 records took 12.1 s on the same machine, so the pass over the records is about 0.2 % of it.

| Example below | Expected | Listed |
|---|---|---|
| Dowel A and B, both 8 mm | H7 on one, 0/+0.05 mm on the other | H7 and 0/+0.05 mm |
| Screw | 6.6 mm through, 11 mm wide for 6.5 mm | the same |
| Flat head | 5.5 mm through, 11 mm at 90° | the same |
| Pin, stated 5.2 mm, modelled 5 mm | 5.2 mm and a finding | 5.2 mm, `diameter_differs`: the cylinder is 5 mm wide |

## Screenshots of the behavior (when observable)

A command reply, no window. The part is a plate made in SolidCraft and exported as STEP; the hole records were added to that file with a small script. The picture is SolidCraft's own (`solidcraft-cli snapshot`) of the imported file, the labels are drawn over it from the reply below.

![The imported plate with what the file says of its five holes](https://raw.githubusercontent.com/maxwxyz/solidcraft/9e2fe5e82d4cfecc5899f11f9f838d8ce8f447d1/pr-text/step-read-holes.png)

<details><summary>Input: the records of the two 8 mm holes, as in the file</summary>

```
#801=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));
#811=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(8.0),#801);
#812=LIMITS_AND_FITS('H','hole','7','ISO 286-2');
#813=CARTESIAN_POINT('',(12.0,12.0,12.0));
#814=DIRECTION('',(0.,0.,-1.));
#815=AXIS2_PLACEMENT_3D('',#813,#814,$);
#816=SHAPE_REPRESENTATION('',(#815),#9);
#817=BASIC_ROUND_HOLE('dowel','',$,$,#811,#812,#816,.T.);
#818=BASIC_ROUND_HOLE_OCCURRENCE('Dowel A','',#17,.T.,#817);
#819=GEOMETRIC_ITEM_SPECIFIC_USAGE('','',#818,#751,#656);
#820=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(8.0),#801);
#821=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.0),#801);
#822=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.05),#801);
#823=TOLERANCE_VALUE(#821,#822);
#824=CARTESIAN_POINT('',(68.0,12.0,12.0));
#825=DIRECTION('',(0.,0.,-1.));
#826=AXIS2_PLACEMENT_3D('',#824,#825,$);
#827=SHAPE_REPRESENTATION('',(#826),#9);
#828=BASIC_ROUND_HOLE('dowel','',$,$,#820,#823,#827,.T.);
#829=BASIC_ROUND_HOLE_OCCURRENCE('Dowel B','',#17,.T.,#828);
#830=GEOMETRIC_ITEM_SPECIFIC_USAGE('','',#829,#751,#642);

```

</details>

<details><summary>Reply of <code>file.insert_step</code> (its <code>file_holes</code>, line breaks shortened)</summary>

```json
{
  "file_holes": {"bodies": [{
    "body": "Plate", "source": "file", "holes": [
      {"id": 818, "name": "Dowel A", "kind": "simple", "record": "BASIC_ROUND_HOLE", "center": [12.0, 12.0, 12.0], "axis": [0.0, 0.0, -1.0], "diameter": 8.0, "diameter_tolerance": {"fit": "H7", "fit_source": "ISO 286-2"}, "through": true, "faces": [8]},
      {"id": 829, "name": "Dowel B", "kind": "simple", "record": "BASIC_ROUND_HOLE", "center": [68.0, 12.0, 12.0], "axis": [0.0, 0.0, -1.0], "diameter": 8.0, "diameter_tolerance": {"lower": 0.0, "upper": 0.05}, "through": true, "faces": [7]},
      {"id": 847, "name": "Screw", "kind": "counterbore", "record": "COUNTERBORE_HOLE_DEFINITION", "center": [25.0, 34.0, 12.0], "axis": [0.0, 0.0, -1.0], "diameter": 6.6, "through": true, "steps": [{"depth": 6.5, "diameter": 11.0, "diameter_tolerance": {"lower": 0.0, "upper": 0.2}}], "faces": [2, 4]},
      {"id": 858, "name": "Flat head", "kind": "countersink", "record": "COUNTERSINK_HOLE_DEFINITION", "center": [55.0, 34.0, 12.0], "axis": [0.0, 0.0, -1.0], "diameter": 5.5, "through": true, "cone": {"angle_deg": 90.0, "diameter": 11.0}, "faces": [0, 6]},
      {"id": 869, "name": "Pin", "kind": "simple", "record": "BASIC_ROUND_HOLE", "center": [40.0, 14.0, 12.0], "axis": [0.0, 0.0, -1.0], "diameter": 5.2, "depth": 8.0, "through": false, "bottom": {"kind": "flat"}, "faces": [14], "findings": [{"detail": "its cylinder, face #748, is 5 mm wide, and the file states 5.2 mm", "kind": "diameter_differs"}]}
    ]
  }]}
}
```

`inspect.holes` gives the same list for this design.

</details>

## Integration status

Built on `main` at 47d91ba1d8. It merges without conflicts with `main` at e180a578b5; nothing was built or tested on that merge. `not_read` has the form the reader's PMI report uses.

