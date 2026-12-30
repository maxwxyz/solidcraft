# Review findings on pull request 44311, head `acd304f2c59507d482a7c91ced19b94d79faab44`

The text below is the review bot's, unverified. Check each point in the code before changing anything.

## 5097937356, crates/doc/src/mesh_cut.rs:140

** Minor** · **Functional Correctness** · **Quick win**

**Cut Mesh sides lose the source body's appearance.**

If a user assigns an appearance to the source body before cutting, neither kept side inherits it. The sides are created as new bodies with no `split_from`, and the appearance propagation for new bodies skips them. The sides then use the default look.

Correct the cut so that each kept side receives the source's appearance when it is created. Keep any appearance already stored under a side's name.

Do not set `split_from` on the sides to get this result. `split_from` marks a piece of a split body, and the source body remains after a Cut Mesh. Setting it would route the sides through split-piece logic.

The existing `carry_looks` helper copies from `(piece, source)` pairs and skips pieces that already have a look. It also copies material and identification tint, as it does for solid cut pieces. Confirm that mesh sides should inherit material before relying on it.

Sides that a later re-evaluation creates need the same treatment. `carry_looks_to_late_pieces` reads only `split_from` pieces, so it does not reach them.

## 5097937359, crates/engine/src/cmd/component_move_features.rs:128

** Minor** · **Functional Correctness** · **Quick win**

**Rebase Cut Mesh face anchors when moving features.**

Create a mesh cut on a solid body's planar face at the design root. Then move the mesh import, solid feature, and cut together into an identity-placed component. This keeps all inputs together and requires no geometry transform.

The move changes feature ownership, but the later anchor-rebasing branch handles only sketches (`crates/engine/src/cmd/component_move_features.rs:254-296`). The cut's anchor retains its old component. `FaceAnchor::source_to_author` then rejects the changed ownership (`crates/doc/src/face_anchor.rs:154-157`), so scratch validation refuses the move.

Apply the face-anchor component, path, and captured-placement updates to `MeshCut` too, including identity-frame moves. The existing scratch validation protects the original document.

## 5097937362, crates/engine/src/cmd/component_reparent.rs:339

** Minor** · **Functional Correctness** · **Quick win**

**Rebase datum-plane paths as well as face anchors.**

`mesh.cut` accepts an occurrence-origin plane such as `o:3/origin/XY` (`crates/engine/src/cmd/features.rs:8722-8724`). If occurrence 3 moves beneath occurrence 7, that reference must become `o:7/3/origin/XY`.

This branch calls only `anchor_mut`, which ignores datum planes (`crates/engine/src/cmd/sketch_face.rs:431-439`). The cut therefore retains the old path. Datum evaluation resolves that stored path, and refresh refuses the reparent operation when the cut breaks.

Call `plane_paths` here and propagate its depth result, as the Mirror branch does at Line 353. Keep the existing face-anchor updates.

## 5097937374, crates/engine/src/cmd/mesh.rs:614

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve a two-slot `body_names` list.**

With `keep: "negative"` and `body_names: ["Top", "Bottom"]`, this inserts an empty slot and stores `["", "Top", "Bottom"]`. The evaluator reads the negative name from slot 1, so the negative body becomes `Top`, not `Bottom` (crates/doc/src/mesh_cut.rs:128-133).

The parameter contract defines the list as positive, then negative (crates/engine/src/schema/mesh.rs:197-199). Shift only a single-name shorthand. Preserve an explicit two-slot list during creation and redefinition.

## 5097937389, crates/engine/src/cmd/mesh.rs:686

** Minor** · **Data Integrity & Integration** · **Quick win**

**Keep the construction-plane reference live.**

When the user cuts a further mesh placement with a named construction plane, this branch replaces the reference with `PlaneRef::Custom`. Later edits to the construction plane cannot update that cut. The custom plane contains no feature reference (crates/doc/src/walk.rs:599, crates/doc/src/walk.rs:635).

For example, cut an occurrence translated by 7 mm with a construction plane at world Z=12 mm. The stored cut stays at local Z=5 mm even after the construction plane moves to world Z=14 mm.

Retain the construction reference with the captured relative placement. `PlaneRef::Construction::placement` supports live plane geometry with a captured transform (crates/doc/src/document.rs:189-195). The PR states that the saved feature follows its plane.

## 5097937394, crates/engine/src/cmd/mesh.rs:710

** Minor** · **Functional Correctness** · **Quick win**

**Return retained feature failures before requiring a cut report.**

When `keep_failed_features` is enabled and the plane misses the mesh, `add_feature_in` returns the failed feature with its original `error` (crates/engine/src/cmd/features.rs:2082-2093). Evaluation produces no cut report on that failure (crates/doc/src/mesh_cut.rs:124).

This lookup then returns `"the cut made no mesh body"`. Command rollback removes the failed feature, so the user cannot retain it for correction despite enabling that preference (crates/engine/src/lib.rs:4986-4993, crates/engine/src/lib.rs:7698-7723).

If the feature reply contains an error, return that reply without requiring cut statistics.

## 5097937401, crates/engine/src/frames.rs:309

** Minor** · **Functional Correctness** · **Quick win**

**Map the default origin of an explicit cutting plane.**

The new `HerePlane` route maps an origin only when the request supplies one (crates/engine/src/frames.rs:1287-1288). However, `custom_plane_form` defines an omitted or null origin as the world origin (crates/engine/src/cmd/sketch.rs:1754-1760).

In an active component translated by Z=5 mm, a plane containing only `x_dir` and `y_dir` therefore cuts at world Z=5 mm. Adding `"origin": [0, 0, 0]` cuts at world Z=0 mm. These equivalent inputs must produce the same cut.

Materialize the default origin before mapping the explicit plane. The existing helper has the same limitation for sibling commands, but this registration newly exposes it through `mesh.cut`.

## 5097937407, crates/ui-egui/src/dialogs_mesh_cut.rs:249

** Minor** · **Functional Correctness** · **Quick win**

**Hide the overlay during preview reselect.**

When the user holds the preview-reselect modifier, `preview.rolled_back` hides the GPU preview and restores the source mesh. However, the viewport still calls this function, which draws the cap triangles, contours, and arrow over the restored mesh (`crates/ui-egui/src/viewport.rs:14039`, `crates/ui-egui/src/viewport.rs:16113`, `crates/ui-egui/src/viewport.rs:17467`).

Add `app.preview.rolled_back` to this return condition so the overlay also disappears while the user selects replacement geometry.

## 5097937412, solidcore/crates/solidcore-faceted/src/mesh_cut.rs:628

** Minor** · **Functional Correctness** · **Quick win**

**Do not treat triangle winding as proof of a crossing.**

For a consistently inward-wound, open 4 × 4 × 2 box with its floor missing, cutting at the roof (`z = 2`) only touches the mesh. This assignment puts the roof on the positive side and the walls on the negative side. Their shared edges then form a cut contour.

A bounded source probe returned one loop and pieces with 2 and 8 triangles. The same geometry with outward winding correctly returned “the plane does not cut through the mesh.” Open-mesh import preserves consistent inward winding (`crates/kernel-solidcore/src/meshbody.rs:322-337`).

Require a geometric crossing before coplanar faces can establish a cut. Preserve the promised refusal for touch-only planes.

## 5097937423, solidcore/crates/solidcore-faceted/src/mesh_cut/cap.rs:256

** Minor** · **Functional Correctness** · **Heavy lift**

**Determine outline winding separately for independent regions.**

The largest loop sets the outline direction for every shell. A smaller, separate shell with opposite winding is therefore classified as a hole, even when nothing surrounds it.

A bounded source probe used a 4 × 4 outward-wound square tube and a separate 1 × 1 inward-wound tube at `x = 10`. The smaller tube received no cap and was reported as `Hole`. The same smaller tube alone was capped correctly. The importer permits this combination because it preserves winding per connected sheet (`crates/kernel-solidcore/src/meshbody.rs:322-337`).

Group contours by containment and determine each exterior region’s direction independently. An unrelated shell must not change whether another shell can be capped.

## 5097937429, solidcore/crates/solidcore-faceted/src/mesh_cut/cap.rs:289

** Minor** · **Functional Correctness** · **Quick win**

**A hole that touches its outline is capped over.**

When a hole's first cut point lies on the outer contour, the hole is reported `Unclear` but is not removed from the outer contour's fill. The outer loop is then filled as if the hole were not there, so its cap covers the bore. The bore must stay open. Keep the hole in its region, so the fill validates it, or leave the enclosing region open and report its loops as `Unclear`. Either choice must apply for every start vertex of the hole. The current result depends on which vertex starts the hole's point list.

Step by step

1. A hole contour's first point lies on an outer contour edge. (cap.rs:276)
2. `outer.holds(at)` returns `None` for that point. (cap.rs:90-110)
3. **The hole is reported `Unclear` and dropped from its region, while the outer region is kept.** (cap.rs:287-291)
4. The outer region is filled with its own loop only. (cap.rs:303-316)
5. The cap triangles are added to the kept pieces. (cap.rs:322-347)

**Expected** — The bore stays open. The enclosing region is not capped across it.

**From code** — The bore is covered by a cap. Its rim remains open, and the warning names only the hole.

## 5097937433, solidcore/crates/solidcore-ops/src/lib.rs:408

** Minor** · **Stability & Availability** · **Quick win**

**Check cancellation before returning the cut.**

If cancellation occurs during the last fill callback, `cap` performs no further cancellation check and this function returns `Ok`. A single-region cap probe that requested cancellation inside `fill` reproduced the successful return.

This violates the ops guarantee that a call cancelled during execution returns `Cancelled`, even if its computation finishes (`solidcore/crates/solidcore-ops/src/cancel.rs:13-14`). `cancel::within` only installs the token; it does not filter successful results.

Return `Error::Cancelled` when the token is set before returning the completed cut.
