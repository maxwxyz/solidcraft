# Review findings of 44711, for reading only

## 5098834411 crates/engine/src/lib.rs:8465

** Minor** · **Performance & Scalability** · **Quick win**

**Carry callout history back when adopting computed commands.**

A caller can compute `annotation.plane.edit` through `scratch().compute_commands(...)`, then commit it with `accept_commands`. The scratch session records the transition, but `accept_computed` adopts the document and model without adopting `callout_edits` (crates/engine/src/lib.rs:9588-9589, crates/engine/src/lib.rs:9616-9628).

Consequently, `only_callouts_changed_since` returns false for an edit that direct execution recognizes. Both viewport and annotation reuse then rebuild unnecessarily. Adopt the transition history with the computed state, and test the direct and computed paths with the same edit.

## 5098834426 crates/ui-egui/src/file_load.rs:6133

** Minor** · **Functional Correctness** · **Quick win**

**Hold a successful result before testing late delivery.**

The worker gate runs before `compute` (crates/ui-egui/src/file_load.rs:1773-1780). This phase cancels the worker before releasing that gate. When released, `compute` immediately returns a cancellation error (crates/ui-egui/src/file_load.rs:2266-2267). Thus, this phase passes without producing an older successful result after the newer open.

The earlier completed-result phase only tests a result queued before cancellation. It does not cover this delivery order.

Add a test checkpoint after successful computation and before result delivery. Release it after the newer revision opens, then wait for an explicit completion signal instead of the 300 ms sleep. This makes the final assertion exercise the claimed race.

Based on learnings, synchronize after the checkpoint the race test must exercise.

_Source: Learnings_

## 5098834436 crates/ui-egui/src/model_annotations.rs:176

** Minor** · **Functional Correctness** · **Quick win**

**Include the component placement in the reuse check.**

For a component with two occurrences, unchanged annotation planes can remain at the first occurrence after the user activates the second and edits another callout. `holds` compares authored plane data, but not the placement used to calculate its cached positions.

Step by step

1. Cache a construction/view plane while occurrence A is active.
2. Activate occurrence B. `component.activate` changes `active_occurrence_path` without changing the document or model state (crates/engine/src/cmd/component.rs:786-799, crates/engine/src/occurrences.rs:1371-1378).
3. Edit a callout on another plane. The document changes through callouts only.
4. **This branch reuses the untouched plane at A's placement.** It skips `placed_frame`, whose result depends on the active occurrence (crates/ui-egui/src/model_annotations.rs:183-194, crates/ui-egui/src/dialogs.rs:12284-12285).

**Expected** — After the callout edit, the plane uses B's placement.

**From code** — The plane retains A's positions. Previously, that document edit recalculated every plane.

Include the placement inputs in the cache identity and per-plane reuse check.

## 5098834446 crates/ui-egui/src/viewport.rs:4422

** Minor** · **Functional Correctness** · **Quick win**

**Count shared-triangle cache hits as reused parts.**

When `taken_shared_tris` returns `Some`, this branch increments neither counter. Background opening populates that cache for large meshes (crates/ui-egui/src/open_meshing.rs:554-557, crates/ui-egui/src/viewport.rs:3520-3529). Their first scene therefore reports neither built nor reused parts.

Handle the cache hit explicitly and increment `self.packed.1`, as the other warmed-cache branch does.

## 5098834450 docs/control-protocol.md:1303

** Minor** · **Functional Correctness** · **Quick win**

**Exclude `features_evaluated` from the window-lifetime monotonicity guarantee.**

This field reads the active session’s `model.recomputed` (`crates/ui-egui/src/view_work.rs:61`). Switching documents replaces that session (`crates/ui-egui/src/documents.rs:872`), so the value can decrease. `timeline.compute_all` also replaces the model (`crates/engine/src/lib.rs:4952-4954`).

Document this field separately as a model-lifetime count. Otherwise, clients that follow the “counts that only grow” contract can calculate invalid deltas.

