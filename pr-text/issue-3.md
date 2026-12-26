Title: PMI: a dimension on a deleted placement still counts as valid (already fixed on main)

**No issue and no pull request needed.** Release 0.73.0 has this bug, the current `main` does not. This note keeps the evidence.

### What happened in release 0.73.0

A part is placed twice. A dimension measures the first placement, then that placement is deleted. The part itself is still there through its second placement.

- `annotation.list` still reports the dimension as `"status": "ok"`.
- `annotation.check` finds nothing.
- The STEP export with PMI writes the dimension.

If the part is placed only once, the dimension is correctly reported as `lost`, also in 0.73.0.

### Example

```json
[
 {"command":"component.create","params":{"name":"Part"}},
 {"command":"solid.box","params":{"length":30,"width":20,"height":10,"corner":[0,0,0],"body_name":"Block"}},
 {"command":"component.activate","params":{"component":0}},
 {"command":"occurrence.copy","params":{"occurrence":"Part:1","translate":[0,0,40]}},
 {"command":"annotation.plane.add","params":{"on":{"view":"front"}}},
 {"command":"sketch.dimension","params":{"sketch":"Front","entities":[{"edge":[0,0,5],"body":"Block"},{"edge":[30,0,5],"body":"Block"}],"type":"horizontal","text_at":[15,-10]}},
 {"command":"selection.delete","params":{"occurrences":["Part:1"]}},
 {"command":"annotation.list","params":{}},
 {"command":"annotation.check","params":{}},
 {"command":"file.export_step","params":{"path":"two.step","pmi":true,"bodies":["Block"]}}
]
```

| | Release 0.73.0 | Own build of 23dfac997e, based on `main` d3f0f86edc |
|---|---|---|
| `annotation.list` | `k1`, `ok` | `k1`, `lost` |
| `annotation.check` | no findings | one finding, `lost`: "what it measures is gone from the model" |
| Dimensions in the STEP file | 1 | 0, with the note "dimension k1 on Front: the model geometry it measures is gone" |

The same example without the delete gives `ok` and one dimension in the STEP file on both.

Also tried with a dimension on one edge, between two vertices and between two edges, each after deleting the placement, the component and the feature that makes the part: `lost` in all nine cases on the own build.

### Where it was fixed

Commit b7dfb6de50 (2026-12-24, part of #36558, merged with #38946) made `plane_now` in `crates/engine/src/cmd/annotation.rs` count links that are only marked as lost. It is not in 0.73.0. The test `a_diameter_on_a_deleted_placement_is_lost_and_gives_no_datum_axis` in `crates/engine/src/cmd/drawing_gdt_tests.rs` covers it.

#40764 does not change this function, so it is not the fix and does not conflict with it.

### Tested with

- Release 0.73.0, `solidcraft-cli`, Linux x86_64 (Ubuntu container)
- Own build as above. The example was run through the control channel of the desktop app, not with `solidcraft-cli run`.
