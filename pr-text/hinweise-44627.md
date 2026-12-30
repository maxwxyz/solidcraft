# Review findings of 44627, for reading only

## 5098841102 crates/engine/src/cmd/drawing_check.rs:535

** Minor** · **Functional Correctness** · **Quick win**

**Exclude held views from current-model rule verdicts.**

If a deferred sheet still shows the hinge at 0°, driving the model hinge to 30° makes this loop report `angle_mismatch` for a parallelism frame that still fits the displayed geometry. This contradicts the command’s as-shown contract.

Step by step

1. Add a parallelism frame on the hinge leaf’s top face, with the plate’s top face as datum A. The existing hinge fixture supplies these picks. (`crates/engine/src/cmd/drawing_gdt_tests.rs:5822-5842`)
2. Set updates to deferred and run `drawing.update`. Then drive the model hinge to 30° without updating the drawing. Stale views retain their previous marks. (`crates/engine/src/drawing_scene.rs:5920-5932`)
3. **The new loop evaluates the current model instead of the retained drawing state.** `verdicts` uses current view sessions and current feature directions. (`crates/engine/src/cmd/drawing_gdt_rules.rs:305-325`)
4. The existing reference-status checks remain `Ok` because the references still exist. The newly added rule result reports the angle mismatch.

**Expected** — Check the displayed geometry, or leave this rule unchecked until Update.

**From code** — The sheet shows the parallel faces, but the check reports their current 30° angle. This trace was not executed.

Pass the held-view information into this path. Skip the new verdicts for held views or evaluate them against the retained model state.

