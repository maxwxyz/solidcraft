# Review findings of 44721, for reading only

## 5098798119 crates/engine/src/cmd/dimension_repair.rs:298

** Trivial** · **Maintainability & Code Quality** · **Heavy lift**

**Move the link-equivalence recipe into the geometry layer.**

This new recipe interpolates dimension values and runs trial solves to decide whether dimensions can share one value. Keep parameter lookup and command state in the engine. Put the trial-solve recipe in `solidcore/crates/solidcore-ops`, with any required geometric primitive in `solidcore/crates/solidcore`. This keeps geometric acceptance policy and its tests in the shared geometry layer.

As per path instructions, SolidCraft “computes no geometry”; a recipe that “only sequences kernel calls” belongs in `solidcore/crates/solidcore-ops`.

_Source: Path instructions_

## 5098798123 crates/engine/src/cmd/dimension_repair.rs:317

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve parameters that have session-only readers.**

If an uncaptured `occurrence.move` reads an otherwise unused, unmarked `d2`, `readers(&s.doc, held)` cannot see that use. This sets `keep` to false and removes `d2`. The pending move then stops following the dimension.

Step by step

1. Create a pending move with `translate: ["d2", 0, 0]` and `capture: false`. Pending expression moves are supported (crates/engine/src/cmd/occurrence_tests.rs:3894-3902).
2. **The reference repair drops the name despite its pending reader.** It clears `param`, leaves `driven_param` unset, and prunes the model parameter (crates/engine/src/cmd/dimension_repair.rs:317-332).
3. Move replay silently retains the old transform when expression evaluation fails. Capture Position subsequently replaces the failing expression with a numeric delta (crates/engine/src/cmd/component.rs:575-592, crates/engine/src/cmd/component.rs:2341-2378).

**Expected** — The pending move continues reading the reference dimension.

**From code** — The pose remains, but Capture Position loses its expression. Undo can recover the repair.

Include pending move readers, pending joint-base readers, and open Edit Face readers in the retention decision and preview. `check_pending_move_delete` already checks these session-owned uses (crates/engine/src/cmd/parameters.rs:287-295). The existing unnamed `toggle_driven` path has a similar gap; this new repair path promises to preserve readers.

## 5098798131 crates/ui-egui/src/dim_view/window.rs:250

** Minor** · **Functional Correctness** · **Quick win**

**Render repair geometry for finished-sketch dimension edits.**

A shown dimension of a finished sketch opens with `e.sketch` set and no active sketch. The new repair controls can offer and apply either repair, but this renderer requires `active_sketch`. The finished-sketch branch also calls only `edit_box`, not `window::paint`. Thus, choosing a repair shows its expression changes but no geometric preview. (crates/ui-egui/src/dim_view.rs:1448-1474, crates/ui-egui/src/dim_view.rs:2755-2775)

Call the preview renderer from the finished-sketch branch and use the offer’s sketch ID. Apply can still complete today, but this supported editor path lacks the geometric preview promised by the PR.

## 5098798140 crates/ui-egui/src/dim_view/window.rs:519

** Minor** · **Data Integrity & Integration** · **Quick win**

**Recheck the repair request after parameter-row input.**

If a row change and Enter arrive in the same frame, confirmation can submit the previously previewed value. Call `repair::refresh(app, e)` after `parameter_fields` and before confirmation. An unchanged request should retain its selected repair.

Step by step

1. Let `d1` read `width`, with `d2` holding its size. Preview a repair for `width = 65`.
2. Paste `70` into the width row and press Enter in the same frame. `offer` checks the old request before `parameter_fields` stores `70`. (crates/ui-egui/src/dim_view/window.rs:458-470, crates/ui-egui/src/dim_view/window.rs:606-610)
3. **Confirmation accepts the cached successful preview without checking the updated row.** `settle` then prefers the cached repair request over the current row changes. (crates/ui-egui/src/dim_view/repair.rs:110-121, crates/ui-egui/src/dim_view.rs:3820-3830)

**Expected** — The editor invalidates the old choice and handles the new value.

**From code** — The command applies `65` instead of `70`. Undo can recover the change.

