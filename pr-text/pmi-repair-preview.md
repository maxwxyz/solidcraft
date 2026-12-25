# PMI: see what a dimension becomes on another face before you repair it

## Change

SolidCraft can keep dimensions, tolerances and datums on the 3D model itself (PMI). Such a dimension is attached to a face or an edge. When a design change takes that face away, for example because a ⌀20 bore is replaced by a ⌀35 one, the dimension is lost. Until now the only advice was to delete it and start again, and its fit, its tolerances and the datum on it went with it.

This adds the first step of a repair, for people and programs that drive SolidCraft by commands: `annotation.rebind` shows what would change if one end of the dimension went on another face or edge. It is only a preview. It needs `dry_run: true`, and without it the command says that saving is not supported yet.

You give it:

- `id`, the dimension as `annotation.query` names it,
- `was`, the face, edge or corner its end is on now, also from `annotation.query`,
- `to`, a point on the new face or edge, or its name. Without `to` you get the faces that could take the end.

The reply has:

- the dimension before and after: text, state, size, limits, fit, and the axis or middle plane that a tolerance on it controls,
- what `annotation.check` would say afterwards,
- the datums and tolerances that use the dimension, and the annotation planes that show them,
- what drawings have on the same face or edge. A drawing keeps its own reference, so this is only named,
- the faces that could take the end, each with its reason and the size it would give.

No face is ever chosen, also when there is only one. These are refused with the reason: a flat face for a bore, a face that runs another way, a boss for a hole's fit, another part or another placement of the part, and a `was` the dimension isn't on any more. When the face is only away because its step is suppressed, nothing needs repair, and the reply gives the call that brings the step back.

The limits of the fits `H` and `h` in grades 6 to 11 up to 500 mm are now worked out, here and in `annotation.query`. For every other fit code a note says that they are not. The values follow the published rule for standard tolerances, and the 20 that differ from the rounded rule are listed in `crates/sketch/src/fit.rs`. Where fit values may come from is an open question in [the plan for tolerance tables](https://github.com/tangency-labs/solidcraft/issues/36591), and this part can be taken out without changing the rest.

Not supported yet, and refused with that wording: angles, arc lengths, dimensions on a section through a body, and a dimension that runs straight from one corner to another when `to` is an edge.

First step of [repairing a lost PMI reference](https://github.com/tangency-labs/solidcraft/issues/36556). The issue stays open for saving the repair. It builds on [asking which PMI is on a face](https://github.com/tangency-labs/solidcraft/pull/39068), which has to land first.

Changes a default: no

## Validation

Run on Linux at `90ca8f010c`. The one commit after it, `e347fb0526`, only renames a private method.

- The 7 new tests of the preview in `crates/engine/src/cmd/drawing_gdt_tests.rs`: all pass.
- All 106 tests of that file: 102 pass, 4 fail. Three of the four cannot pass on the base either, because they call commands in a way these don't take. For the fourth the cause is open:
  - `choices_find_a_point_where_its_part_is_shown_after_a_move_that_is_not_captured` calls `annotation.choices` without `characteristic`, which the command requires.
  - `a_query_finds_a_dimension_on_a_section_by_the_faces_it_is_taken_from` and `a_query_by_step_finds_a_diameter_on_the_outline_and_on_the_section_of_a_whole_body` give `sketch.intersect` a `sketch`, which it doesn't take.
  - `a_height_between_two_upright_edges_is_told_from_the_ends_it_is_measured_to` gets `unknown` instead of `width`. This change has no line in the code that decides it, but the base was not built to compare.
- 72 schema tests, 12 schema coverage tests and `feature_params_docs_list_shared_keys`: pass. `hostile_params_never_panic` passes for the `annotation.*` commands; the other commands were not run.
- The 2 tests of the fit widths in `crates/sketch/src/fit.rs`: pass.
- `cargo clippy --lib -- -D warnings` for the sketch, doc and engine crates at `e347fb0526`: clean. Test code was not linted.
- `cargo fmt --check`, `cargo xtask lists` and `cargo xtask app-geometry` at `e347fb0526`, `maths-copies`, `raw-files` and `ui-text-ids` at `90ca8f010c`, `mesh-decisions`, `layers`, `package-includes`, `ui-containers`, `skills` and `i18n --check --no-registry` at `ea8d56f852`: pass.

The engine's test program needs more memory than the machine had (15 GB), so it was built with the crate's other test modules left out. The rest of the engine's tests, the wasm build and Windows are left to CI.

| Case | Expected | Measured |
|---|---|---|
| ⌀20 H7 before | 20 to 20.021 mm | 20 to 20.021 mm |
| the same dimension on the ⌀35 bore | 35 to 35.025 mm | 35 to 35.025 mm |
| 30 ±0.1 height, a slot cuts the top in two | two pieces at 30 mm, the slot's floor at 20 mm, none chosen | the same |
| distance from the side to a hole's centre, hole moved from 40 to 50 | 50 mm | 50 mm |

The limits are those of ISO 286-1 for IT7: 21 µm over 18 to 30 mm and 25 µm over 30 to 50 mm. The test in `fit.rs` compares all 78 widths, six grades in 13 size steps.

The tests also check that a preview and a refusal leave the design as it was and add no undo step, that a part placed twice keeps the placement, and that very long names, huge numbers and unknown placements are refused.

## Request and reply

The change has no window, so these are calls instead of pictures. An 80 × 40 × 60 mm box has a ⌀20 H7 bore, a position tolerance on it, datum B on its axis and a parallelism to B. The bore is then replaced by a ⌀35 one.

Before, `annotation.query {"status": "lost"}` was all there was (run on this branch and shortened; this advice is not changed here):

```json
{"id": "dimension/3/k1", "text": "⌀20 H7", "status": "lost",
 "targets": [{"name": "F1:-y|F2:side", "status": "lost"}],
 "findings": [{"kind": "lost", "why": "what it measures is gone from the model",
   "fix": "delete it with sketch.delete on its plane, or undo the change that took what it measures"}]}
```

Now, `annotation.rebind {"id": "dimension/3/k1", "was": "F1:-y|F2:side", "to": {"face": [57.5, 20, 30]}, "dry_run": true}` (shortened):

```json
{"dry_run": true, "id": "dimension/3/k1",
 "before": {"text": "⌀20 H7", "status": "lost", "nominal": 20.0, "lower": 20.0, "upper": 20.021, "fit": "H7", "unit": "mm",
   "derived": {"feature": "axis"}},
 "after": {"text": "⌀35 H7", "status": "ok", "nominal": 35.0, "lower": 35.0, "upper": 35.025, "fit": "H7", "unit": "mm",
   "derived": {"feature": "axis", "direction": [0.0, -1.0, 0.0]}},
 "to": {"kind": "face", "body": "Box", "name": "F8:side", "made_by": 8, "edge": {"kind": "edge", "body": "Box", "name": "F1:-y|F8:side"}},
 "uses": [{"id": "datum/5", "text": "B"}, {"id": "frame/6", "text": "⌖ | ⌀0.1 | A"},
   {"id": "frame/7", "text": "∥ | 0.1 | B", "through": ["datum/5"]}],
 "views": [{"plane": 3, "name": "Front", "component": 0}],
 "candidates": [{"kind": "face", "name": "F8:side", "reason": "same_place", "nominal": 35.0,
   "why": "round about the same axis as what the end was on"}]}
```

A face cut in two, without `to`: both pieces are listed and none is chosen (only `candidates`, shortened):

```json
[{"name": "F1:+z#[F1:-x,F3:-x]", "reason": "same_face", "nominal": 30.0, "why": "a piece of the face the end was on, which a later step cut"},
 {"name": "F1:+z#[F1:+x,F3:+x]", "reason": "same_face", "nominal": 30.0, "why": "a piece of the face the end was on, which a later step cut"},
 {"name": "F3:-z", "reason": "same_kind", "nominal": 20.0, "why": "flat and square to the way the dimension runs"}]
```

Refusals:

| Call | Reply |
|---|---|
| `to` is the box's flat front | `F1:-y` can't take this end: the end is on something round, and this is a flat face |
| `was` is `F99:side\|F1:-y` | the dimension isn't on what `was` names, so it changed since it was read. It is on `F1:-y\|F2:side` |
| no `dry_run` | saving is not supported yet: it can only show what would change. Give dry_run: true |

## Integration status

Head `e347fb0526`, on top of [asking which PMI is on a face](https://github.com/tangency-labs/solidcraft/pull/39068) at `7af2248fb7`, which was still that branch's newest commit on 25 December 2026. No conflicts, and `main` was not merged in here. Until that pull request lands, the diff on GitHub shows its changes too. This change alone is 17 files, 1616 lines added and 34 removed.
