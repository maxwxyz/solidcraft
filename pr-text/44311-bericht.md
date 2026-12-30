# Report: twelve review findings on pull request 44311 (Cut Mesh, #37755)

Head of the work: `85542f11892763a4336c6282cb94860910f8fd7b`, on top of the pull request's head `acd304f2c59507d482a7c91ced19b94d79faab44`. It is reachable only from `claude/epic-knuth-ltkfk1`. Nothing was pushed to the pull request's branch, `main` was not merged, and nothing was written on GitHub.

## Findings

All twelve were right. "Without the fix" means that the fix was taken out again and the named test failed.

| | Finding | Result | Test |
|---|---|---|---|
| 1 | 5097937356, looks of the sides | Fixed. Each side takes the material, the appearance and the identification colour of the mesh body, by the function that already does so for split pieces. A side that an edit keeps only later gets them too. What was chosen for a side stays. | `a_cuts_sides_are_made_of_what_the_mesh_was_and_look_like_it`, fails without either part |
| 2 | 5097937359, face anchor in `component.move_features` | Fixed. The plane of a mesh cut is carried like a sketch's: the anchor's component and paths, and a captured construction plane. An inserted mesh can only be moved between components that stand in the same place (existing limit of the move), so that is the case tested. | `a_cut_moved_with_the_face_it_lies_on_stays_on_it`, fails without the fix |
| 3 | 5097937362, origin plane paths in `occurrence.reparent` | Fixed as for a mirror. | `a_cut_by_a_components_origin_plane_keeps_it_under_another_component`, fails without the fix |
| 4 | 5097937374, `body_names` with the negative side | Fixed. A single name goes to the side kept. Two names are the positive side's and the negative side's, whichever is kept, when the cut is made and when it is redefined. | `a_list_of_two_names_names_the_sides_whichever_is_kept`, fails without the fix |
| 5 | 5097937389, construction plane for a further placement | Fixed. The cut keeps the construction plane, with the place it has for that placement, and follows it. A copy of the cut pasted with an offset moves that place too. | `a_cut_of_a_further_placement_follows_its_construction_plane`, fails without either part |
| 6 | 5097937394, reply of a kept failed cut | Fixed. The reply gives the feature and its error, and the failed feature stays. | `a_cut_that_misses_is_kept_failed_where_failed_features_are_kept`, fails without the fix |
| 7 | 5097937401, explicit plane without an origin | Fixed for `mesh.cut`, made or redefined: a missing or `null` origin is the world's, as `[0, 0, 0]` is. `sketch.create` has the same fault on `main` and was left alone, see below. | `an_explicit_plane_without_an_origin_is_through_the_worlds_in_a_moved_component`, fails without the fix |
| 8 | 5097937407, overlay while rolled back | Fixed. | `cut_mesh_previews_the_cut_and_makes_the_kept_sides`, fails without the fix |
| 9 | 5097937412, a touch counted as a cut | Fixed. The plane cuts only where it crosses a triangle, or where triangles above and below it meet, directly or through faces that lie in it. The winding no longer decides. | `a_plane_that_only_touches_a_face_is_a_miss_whichever_way_it_is_wound`, fails without the fix |
| 10 | 5097937423, winding of separate regions | Fixed. The outermost loop of each region decides for that region. | `shells_that_stand_apart_are_capped_each_by_its_own_winding`, fails without the fix |
| 11 | 5097937429, a hole that touches its outline | Fixed. The first point off the outline decides. The region is then filled with the hole left open, or not at all and both loops are named. | `a_hole_that_touches_its_outline_is_never_capped_over`, fails without the fix for some of its starting points |
| 12 | 5097937433, cancelling the last fill | Fixed. | `a_mesh_cut_cancelled_in_its_last_fill_returns_cancelled`, fails without the fix |

With finding 10 a closed tube that is wound inward and stands apart is filled by its own winding. Before, it was named as a hole without an outline. One case of `what_cannot_be_filled_stays_open_and_says_why`, a test of this pull request, asked for that and was taken out.

Changed on the way:

- The paste of features moves a captured construction plane of a mesh cut too (finding 5 makes such planes possible).
- Pasting between designs was looked at and left alone: it takes only sketches.
- The guide says that the sides take the material and the appearance, and that a plane that only touches the mesh is refused.

## What ran

At `85542f11892763a4336c6282cb94860910f8fd7b`, or at a commit before it that has the same product code (Linux, `ci` profile):

- solidcore: 16 tests of the cut and its caps in `solidcore-faceted`, 11 mesh tests in `solidcore-ops`: passed.
- `solidcraft-engine`: 954 passed, 0 failed. These are the tests of `mesh_convert`, `component_frames`, `import_component`, the clone, transfer and paste of components and features, `frames_tests` and the command schemas. Seven of them are new.
- `solidcraft-ui-egui`: 665 passed, 1 ignored by the project: `preselect_tests`, `apply_off_thread_tests`, `context_menu`, the toolbar, and what else matches "mesh" there.
- `solidcraft-kernel-solidcore`: the 108 tests that match "mesh", the cut's among them: passed.
- Each of the twelve fixes taken out again, one at a time: the test named above failed every time.
- Clippy with `-D warnings`: clean for `solidcore-faceted` and `solidcore-ops` with their tests, and for the libraries of `solidcraft-engine` and `solidcraft-ui-egui`. Their tests were checked in the reduced form described below, without the lints for unused code.
- `cargo xtask` `fmt --check`, `lists`, `layers`, `app-geometry`, `mesh-decisions` and `ui-containers`: no new findings.

This machine has 14 GB for a build, and the full test programs of `solidcraft-engine` and `solidcraft-ui-egui` no longer fit. For these runs the test functions of the other modules were switched off locally. That switch is in no commit.

## What did not run

- The full test suites, `cargo xtask ci`, `cargo xtask wasm`, `cargo xtask kernel-cases`, Windows and macOS.
- The tests of `solidcraft-doc`: the crate did not change. The engine tests run its cut.
- The app itself, and new pictures: nothing in the dialog looks different.

## Sentences of the description to change

Under Change, replace

> Only the triangles the plane crosses are divided. All others, the colour and the shading normals stay as they are.

with

> Only the triangles the plane crosses are divided. All others, the colour and the shading normals stay as they are. Each side takes the material and the appearance of the mesh body.

and

> Its source, plane and settings are saved, not its triangles, so it follows its plane and Edit Feature reopens it.

with

> Its source, plane and settings are saved, not its triangles, so it follows its plane, also for a further placement of the mesh and when it moves to another component, and Edit Feature reopens it.

Under Rationale, replace

> In a closed mesh the largest loop is the outline, so a mesh wound inside out is filled too.

with

> In a closed mesh the outermost loop of each region is its outline, so shells that stand apart are filled each by its own winding, also one wound inside out.

Under Validation, replace the counts by the ones above and name `85542f11892763a4336c6282cb94860910f8fd7b`.

## Other fault found

`sketch.create` with an explicit plane without an origin has the fault of finding 7 on `main`: `pr-text/issue-sketch-plane-without-origin.md`. `sketch.redefine`, `mesh.section_stack` and `canvas.insert` go through the same lines and were not tried. Reduce Mesh has the same gap as finding 12: a cancel during its last step is not asked for. That was read in the code, not tried.
