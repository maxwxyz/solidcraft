# 46161: the meshes of a drag are made on a few threads

Commit: f796f22d7afc8bad439f51abe446098f87dcdd13, directly on a5875e6e36bb65a0a6193690d3b2f66809c59646.

## Reply

Done. The parts of a drag that have no mesh yet wait in one list. One thread of the view takes it and shares it out with `kernel::for_each_on_threads` over at most 16 threads, one copy of each part first, as `ModelState::warm_display_at` does. Until then their boxes are those of the outlines, as before.

## What changes

- `warm_plan_meshes_in_place` (`crates/doc/src/eval.rs`) is new. `plan_mesh_in_place_soon` and `warming`, which this PR had added, are gone. `plan_mesh_soon`, the help for the one body under the pointer, is the same as on main again.
- `ground::measure` (`crates/ui-egui/src/viewport_ground.rs`) collects the waiting bodies of a frame and starts the thread, for joint drags and for parts drawn as a layer. A view has one such thread at a time.
- If the thread does not start, the boxes stay and a later frame asks again. No mesh is made on the window thread for this.
- When the drag ends or the model changes, the list begins no further mesh. Those already begun are finished: a mesh is kept with the solid it was made from, so none can be taken for another one. The next drag's list starts after them.
- In the browser no such thread can start, so a turned part without a mesh keeps the larger box of its outline there. Until now its mesh was made on the window thread.

## Test

`the_meshes_of_many_dragged_parts_are_made_a_few_at_a_time` in `viewport_ground_tests.rs`: 40 different parts and a bar, measured as a drag measures them. It counts the meshes being made at once (at most 16), checks that none is made on the window thread, that a drag that is over begins no more, and that the next one gets all of them. The 40 parts are bodies of a slow test kernel, which get no mesh in the end; the bar is a normal body and is measured by its mesh. It calls the function both kinds of drag use and does not move a pointer.

With one thread for each part, as before, it fails: "40 at once".

A thread that does not start has no test.

## What ran

- `solidcraft-ui-egui`, tests matching ground, shadow, drag_layer and joint_motions: 183 passed.
- `solidcraft-ui-egui`, tests matching viewport::, joint, motion, occurrence, preview, assemble, explode, dialogs_move and dialogs_align: 2086 passed, 1 failed, 12 ignored. This run was before the last edit of the new test (one check moved up), nothing else changed after it. The failure, `interference_window_unmarks_a_saved_occurrence_pair_and_not_a_session_one`, drags nothing and had failed once before on the first commit; it passed 5 times in a row afterwards. See `issue-interference-test.md`.
- `solidcraft-doc`, tests matching warm and plan_mesh: 16 passed, 2 ignored.
- Clippy with `-D warnings` for `solidcraft-doc` and `solidcraft-ui-egui`, all targets; `cargo fmt --check`; `cargo xtask` app-geometry against origin/main, layers, lists and mesh-decisions: no findings.
- `cargo check` of `solidcraft-web` and `solidcraft-ui-egui` for wasm32: passes.

Not run: the full `cargo xtask ci`, the rest of the `solidcraft-ui-egui` and `solidcraft-doc` tests, a real drag of 500 parts, and the browser itself.

## Changed sentences for the PR text

**Change, "Box of a turning part", add:**
A part whose mesh is not made yet has the box of its outline until it is. The parts of a drag wait for theirs in one list, which at most 16 threads work off. In the browser they keep the box of the outline.

**Validation, new tests, add:**
40 different parts in one drag, whose meshes are made at most 16 at a time.

**Validation, add:**
After the change to the threads: ground, shadow, drag layer and joint motions 183 passed; `solidcraft-doc`, tests matching warm and plan_mesh, 16 passed; Clippy for both crates and the wasm32 check pass.
