# PR 40770: step-records after the new drawing.rs

- Commit: `12e071e065a6118afbcdb09210ee78d4718132ac`
- Base: `c6a6a1a25f8b1be5723fea3c96104da1f5c14930` (head of the PR, main not merged)
- Files: `xtask/src/step_records.rs` (one entry in `MENTIONS`), `xtask/step-records.txt` (one line)

## Decision

The check listed 33 records, not 32. None of them becomes `used`. `drawing::read` has two callers: `summary`, which writes the import's line, and `step_read_drawings`, which `annotation.graphics.list` and the `pmi.drawings` count of an import use. No feature, body, datum, tolerance, dimension or saved view of the design is made from what it returns. It walks the lines and triangles and keeps only counts, a box and a size.

So the whole file is one place in `MENTIONS`, as `pmi/review.rs` and `tasks.rs` already are. A record that is `used` through another file is still checked there; a name that stands only in `drawing.rs` no longer counts as read.

| Record | Line in drawing.rs | What the code does with it | Place | State |
|---|---|---|---|---|
| `angular_location`, `angular_size` | 97 | sorts a linked record as a dimension | MENTIONS | `named`, as before |
| `plus_minus_tolerance` | 99 | excluded from the tolerances | MENTIONS | `helper`, as before |
| `datum_target`, `placed_datum_target_feature` | 101 | sorts a linked record as a datum | MENTIONS | `named`, as before |
| `dimensional_size` | 544 | finds the faces a dimension is on, for the list | MENTIONS | `named`, as before |
| `tessellated_annotation_occurrence` | 45 | counted and listed; its shape is skipped as a body | MENTIONS | `named`, as before |
| `annotation_curve_occurrence`, `annotation_fill_area_occurrence`, `annotation_occurrence`, `annotation_placeholder_occurrence`, `annotation_placeholder_occurrence_with_leader_line`, `annotation_point_occurrence`, `annotation_symbol_occurrence`, `annotation_text_occurrence` | 49 to 56 | counted and listed | MENTIONS | `named`, as before |
| `leader_curve` | 57 | counted and listed like the other occurrences | MENTIONS | `silent` to `named` |
| `draughting_callout` | 193 | groups the occurrences of one annotation | MENTIONS | `named`, as before |
| `draughting_model` | 206 | gives units and the views' names, for the list | MENTIONS | `helper`, as before |
| `annotation_plane` | 208 | gives the plane in the list | MENTIONS | `silent`, as before |
| `model_geometric_view` | 212 | gives a view's name in the list; the view is not brought in | MENTIONS | `silent`, as before |
| `draughting_model_item_association`, `draughting_model_item_association_with_placeholder` | 217 | links an annotation to its data and faces, for the list | MENTIONS | `helper`, as before |
| `item_identified_representation_usage` | 219 | finds the faces of a shape aspect, for the list | MENTIONS | `helper`, as before |
| `feature_for_datum_target_relationship` | 231 | follows a datum target to its feature, for the list | MENTIONS | `helper`, as before |
| `geometric_set` | 470 | holds an annotation's lines or a placeholder's place | MENTIONS | `silent`, as before |
| `geometric_curve_set`, `tessellated_geometric_set` | 716 | hold an annotation's lines | MENTIONS | `named`, as before |
| `annotation_fill_area` | 716 | holds an annotation's lines | MENTIONS | `helper`, as before |
| `planar_box` | 562 | gives a plane's or a placeholder's place | MENTIONS | `helper`, as before |
| `repositioned_tessellated_item` | 678 | placement, used for the box and the size only | MENTIONS | `named`, as before |
| `tessellated_curve_set`, `complex_triangulated_surface_set` | 692, 703 | gone through for counts and size | MENTIONS | `named`, as before |
| `tessellated_surface_set` | 705 | the shared part of a triangle set | MENTIONS | `helper`, as before |

`leader_curve` changes because the list's head asks for it in the pull request that changes what the reader does: with `pmi: true` the import now counts an annotation drawn with it in `pmi.drawings`, exactly as it does for the other occurrences. This was decided by reading the code; there is no test of its own for it.

## What ran, on the commit's tree

- Before the change: `cargo xtask step-records` failed with the 33 lines.
- After: `cargo xtask step-records` passes, also with main as the base: 139 used, 0 kept, 96 named, 1331 helper, 851 silent (one `silent` fewer).
- `cargo test -p xtask step_records`: 11 passed, 0 failed, `this_tree_passes` among them.
- `cargo fmt --all --check`: clean.

### Second round, on `12e071e065a6118afbcdb09210ee78d4718132ac`

| Check | Result |
|---|---|
| in `solidcore/`: `cargo clippy --workspace --all-targets --keep-going -- -D warnings` | passes; one manifest warning (unused dependency `spade` in `solidcore-kernel`), which the PR does not touch |
| panic-site inventory, against `solidcore/` at the merge base `5a781566a226a046935bb80b6983722e7f4a70f2` | passes; no line for `solidcore-step/src/tessellated.rs` or `drawing.rs` is needed |
| `cargo test -p solidcore-step` | 628 passed, 0 failed, 4 ignored |
| `cargo clippy -p xtask --all-targets -- -D warnings` | passes |
| `cargo test -p xtask` | 446 passed, 0 failed |
| `cargo fmt --all --check` in `solidcore/` | clean |

Nothing in it is caused by the PR, so there is no second commit.

### Trial merge with main `61f7bf0e9a9eab1994dc2916877b3b109a5bbce5`

No conflicts. Twelve files changed on both sides and merge by themselves, `xtask/src/step_records.rs` and `xtask/step-records.txt` among them. On the merged tree `cargo xtask step-records` passes (143 used, 0 kept, 98 named, 1325 helper, 851 silent), and so do the panic-site inventory and clippy for `solidcore-step`. The merge was thrown away and is on no branch.

Not run: the app crates (kernel adapter, engine, window) with clippy and tests, the wasm build, the kernel rig; on the merged tree only the three checks above.

## Two sentences for a comment

The STEP record check failed because the new `drawing.rs` names 33 records that the list calls `named`, `helper` or `silent`; what that file reads only goes into the import's message and count and into `annotation.graphics.list`, so it is now listed in `MENTIONS` as a place that brings nothing into the design, and no record was marked `used`. `leader_curve` changed from `silent` to `named`, because an import with PMI now counts annotations drawn with it.
