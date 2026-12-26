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

Limits are worked out only for the fits `H` and `h`, in grades 6 to 11, up to 500 mm, here and in `annotation.query`. That is a decision for this step: these are the fits whose limits follow from the standard tolerance alone, and every other fit code gets a note that its limits are not worked out. The values follow the published rule for standard tolerances, and the 20 that differ from the rounded rule are listed in `crates/sketch/src/fit.rs`. Where the values of fits may come from is still open in [the plan for tolerance tables](https://github.com/tangency-labs/solidcraft/issues/36591). This part can be taken out without changing the rest.

Not supported yet, and refused with that wording: angles, arc lengths, dimensions on a section through a body, and a dimension that runs straight from one corner to another when `to` is an edge.

The review of this step also led to corrections in the commands it builds on:

- what was picked on a deleted placement of a part is `lost`, also while the step that made the part is suppressed. It was `suppressed`, with the advice to unsuppress the step, which doesn't bring the placement back,
- `annotation.check` says that it couldn't tell whether a tolerance names its own feature as datum, also when it has another finding about its datums, such as one that isn't found,
- whether an edge only moved is told by its own length. An edge that went far and changed its length a little was taken for one that only moved.

First step of [repairing a lost PMI reference](https://github.com/tangency-labs/solidcraft/issues/36556). The issue stays open for saving the repair. It builds on [asking which PMI is on a face](https://github.com/tangency-labs/solidcraft/pull/39068), which has to land first.

Changes a default: no

## Validation

Run on Linux:

- At `cb890f7c40`, all 108 tests of `crates/engine/src/cmd/drawing_gdt_tests.rs`: pass, 9 of them new here.
- At `cb890f7c40`, `hostile_params_never_panic` for the `annotation.*` commands: pass.
- At `5f3089ce99`, all tests of `cad-geom`: 631 passed, 1 ignored.
- Clippy with `-D warnings` on the library of the engine at `cb890f7c40`, and on those of the doc crate and `cad-geom` at `5f3089ce99`, which has the same code of the two: pass. `rustfmt --check` on the changed files: pass.
- At `90ca8f010c`, 72 schema tests, 12 schema coverage tests, `feature_params_docs_list_shared_keys` and the 20 fit tests of the sketch crate, 2 of them new: pass.
- Before the review, at `e347fb0526`, `cargo clippy --lib -- -D warnings` for the sketch, doc and engine crates, `cargo fmt --all --check`, `cargo xtask lists` and `cargo xtask app-geometry`: pass.
- At `90ca8f010c`, `cargo xtask maths-copies`, `raw-files` and `ui-text-ids`: pass.
- At `ea8d56f852`, `cargo xtask mesh-decisions`, `layers`, `package-includes`, `ui-containers`, `skills` and `i18n --check --no-registry`: pass.

| Case | Expected | Measured |
|---|---|---|
| ⌀20 H7 before | 20 to 20.021 mm | 20 to 20.021 mm |
| the same dimension on the ⌀35 bore | 35 to 35.025 mm | 35 to 35.025 mm |
| 30 ±0.1 height, a slot cuts the top in two | two pieces at 30 mm, the slot's floor at 20 mm, none chosen | the same |
| distance from the side to a hole's centre, hole moved from 40 to 50 | 50 mm | 50 mm |

The limits are those of ISO 286-1 for IT7: 21 µm over 18 to 30 mm and 25 µm over 30 to 50 mm. The test in `fit.rs` compares all 78 widths, six grades in 13 size steps.

The tests also check that a preview and a refusal leave the design as it was and add no undo step, that a part placed twice keeps the placement, also when the old body is gone, and that very long names, huge numbers and unknown placements are refused.

## Before and after

There is no window for this yet, so these are commands and their replies. An 80 × 40 × 60 mm box has a ⌀20 H7 bore, a position tolerance on it, datum B on its axis and a parallelism to B. The bore is then replaced by a ⌀35 one. Replies are shortened.

| | Command | Reply |
|---|---|---|
| Before | `annotation.query {"status": "lost"}` | `dimension/3/k1`, `⌀20 H7`, `lost`. Advice: "delete it with sketch.delete on its plane, or undo the change that took what it measures" |
| After | `annotation.rebind {"id": "dimension/3/k1", "was": "F1:-y\|F2:side", "to": {"face": [57.5, 20, 30]}, "dry_run": true}` | `before`: `⌀20 H7`, `lost`, 20 to 20.021 mm. `after`: `⌀35 H7`, `ok`, 35 to 35.025 mm, controls the axis. `to`: `F8:side`. `uses`: datum B, the position tolerance, the parallelism through B. `views`: plane "Front" |
| After, a face cut in two, no `to` | `annotation.rebind {"id": …, "was": …, "dry_run": true}` | `candidates`: `F1:+z#[F1:-x,F3:-x]` and `F1:+z#[F1:+x,F3:+x]`, 30 mm, "a piece of the face the end was on, which a later step cut", and `F3:-z`, 20 mm. None is chosen |
| After, a wrong face | `to` is the box's flat front | "`F1:-y` can't take this end: the end is on something round, and this is a flat face" |
| After, an old name | `was` is `F99:side\|F1:-y` | "the dimension isn't on what `was` names, so it changed since it was read. It is on `F1:-y\|F2:side`" |
| After, no `dry_run` | the same call without it | "saving is not supported yet: it can only show what would change. Give dry_run: true" |

## Integration status

On top of [asking which PMI is on a face](https://github.com/tangency-labs/solidcraft/pull/39068), which has to land first. Until then the diff on GitHub shows its changes too. This change alone is 19 files, 1794 lines added and 61 removed. No conflicts.
