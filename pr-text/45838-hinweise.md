# Review notes on PR 45838 (issue 37829)

Correction commit: `c45abc4ff17b364736967fa7b2b853d15338c837`, one commit directly on `8d5c27a9541241dc06b198f4b3f37888dfd368ab`. Main is not merged.

"Counter-check" below means: the old behaviour was put back for one build, and the named test failed.

## Replies

**5115675839** (doc/src/eval.rs, count unexpected facets by output-face provenance)
Fixed. When groups were left as facets by hand, the warning now counts the mesh's triangles that became facets without being asked for, not the faces of the solid. Both pieces of one intentionally faceted triangle are exempt. Without such groups the count of the solid's facets stays as it was. Test with Repair off, a collinear filler triangle and an intentionally faceted side: `facets_left_by_hand_and_split_at_a_corner_are_not_warned_of`. Counter-check done.

**5115675843** (doc/src/mesh_reconstruct.rs, bound expanded edit storage)
Fixed. Edits keep their runs through replay, in the fitter as well. Only the edit being made is expanded, into one flag per triangle, and the run is checked for a cancel before each edit. Runs that overlap or lie outside the mesh are refused before anything is expanded. Test with 1,000 edits of a whole mesh that is stopped on the way: `edits_of_a_whole_mesh_are_made_one_at_a_time_and_can_be_stopped`. The test covers the cancel, the memory itself is not measured.

**5115675847** (doc/src/mesh_reconstruct.rs, divide the area by two)
Fixed. The area is now summed in `cad-geom` (`triangle_groups::area`) and a unit cube gives exactly 6 mm², tested there and through `mesh.groups`. Counter-check done. The area is no longer saved: `mesh.groups` returns it as information, and the identity of the mesh does not use it, see 5115675853.

**5115675853** (doc/src/mesh_reconstruct.rs, bind saved edits to the source geometry)
Fixed. The saved identity is now a digest of the triangle list and six numbers of the shape: the mean distance of the surface from its centre, four weighted sums of such distances, and the volume. A move or a turn keeps them, and another shape changes them. They are compared with a tolerance of 1e-8 of the size. Rebuild, preview, `mesh.groups` and `mesh.convert` use the same check, and there is no `groups.area` any more that could be omitted. The format is still pending, so the saved field was replaced. Tests: unit cube against 0.5 × 0.5 × 2.75 mm, scaling by 1.001 with just `groups.mesh`, a move, and a turn about a skew axis (`mesh_groups_are_not_taken_for_another_shape_of_the_same_area`), the form (`face_groups_are_not_shown_on_a_mesh_of_another_shape`), and a dent, a mirrored copy and a fold in `cad-geom`. Counter-check done for the rebuild and the form. The test of both commands also failed in that build, but already at the area.

**5115675856** (engine/src/cmd/mesh_groups.rs, read supplied lengths in the same units as conversion)
Fixed. A supplied `tolerance` or `distance` is read in the design's unit, the way `mesh.convert` reads it. A tolerance stored in a feature is evaluated as the rebuild does and is not converted again. Test in a centimetre design: `mesh_groups_reads_lengths_in_the_designs_unit`. Counter-check done.

**5115675863** (engine/src/cmd/mesh_groups.rs, don't skip a tolerance seed)
Fixed. A seed is skipped only when growth from another seed of the same group already reached it, because only then both grow over the same surface. The test compares the combined selection with the union of the two single ones, for every group that reaches into another: `a_selection_by_distance_grows_over_every_given_groups_surface`. Counter-check done, so the case is now replayed.

**5115675868** (engine/src/tests/mesh_convert.rs, apply the deviation check to the corner group too)
Fixed. The deviation is now required for every group, and the exception for the corner applies to the angle alone. The stricter test passes without a change to the code.

**5115675871** (feature-mesh-fit/src/groups.rs, preserve the selection boundary)
Fixed for visibility, declined for the stroke. The clean-up now gets an eligibility predicate: a triangle that the stroke did not take is changed only if its middle shows, or if hidden triangles are selected too. Test: `a_stroke_leaves_no_triangle_alone`, counter-check done. The stroke is not a condition on purpose: the clean-up exists for long triangles whose middle the stroke just missed while it took the ones around them. Requiring the stroke to contain the middle would turn it off.

**5115675876** (feature-mesh-fit/src/groups.rs, track which source group produced each fitted face)
Fixed. The builder is a mirrored file that this project does not change, so the identity is not carried through it. When the faces alone leave open which of several pieces on one surface is missing, the piece whose triangles are found among the solid's facets is the one named. The test drops the first and the second half of the bore in turn and checks the group by its triangles: `the_piece_left_as_facets_is_told_from_another_on_its_surface`. Counter-check done. A natural case was not found here either; the test constructs it.

**5115675881** (ui-egui/src/dialogs_mesh_groups.rs, move the zoom calculation)
Fixed. The calculation is now `cad_geom::triangle_groups::surroundings`, with tests for small and degenerate extents. The camera and its framing stay in the form.

**5115675882** (ui-egui/src/dialogs_mesh_groups.rs, let only the starting viewport finish a gesture)
Fixed. The gesture stores the view it began in, and only that view extends, ends, clears or draws it. Test with a drag in the focused tile and a second tile that looks from below: `a_window_over_face_groups_is_the_views_it_began_in`. Counter-check done.

**5115675888** (ui-egui/src/dialogs_mesh_groups.rs, convert the evaluated angle to degrees)
Fixed with `to_degrees()`. Test with 40° on the R3 corner, whose facets turn by more than 0.7° and less than 40°: `a_selection_grows_over_edges_up_to_the_angle_in_degrees`. Counter-check done.

**5115675890** (ui-egui/src/dialogs.rs, wait for the pending group edit)
Fixed. OK, Apply and Enter wait until the requested group is fitted and then submit with it. If the fit refuses the group, the form stays open with the refusal and nothing is converted. The fit also goes on when the section is closed. Test for both outcomes: `ok_waits_for_the_face_group_asked_for`. Counter-check done.

**5115675891** (docs/book/src/guide/files.md, describe the display limits)
Fixed. The guide says that there are seven colours, so groups can share one, and that the view and the list number the first 200 groups.

**5115675892** (docs/book/src/guide/files.md, include both meanings of `?`)
Fixed. The guide names both causes: no supported surface holds the triangles, or the surface does not meet its neighbours.

## Changed sentences for the PR text

Under "See them", replace "`?` one that becomes facets because its surface does not meet its neighbours" with:

> `?` one that becomes facets although nobody asked for it, because no surface holds its triangles or its surface does not meet its neighbours

and "Every group has its own colour in the view, its number, and a row" with:

> Every group has a colour in the view, a number, and a row

Under "Make Group", add at the end:

> OK waits for a group that is still being fitted, and stays in the form if that group is refused.

Replace "When the triangles of the source have changed, the conversion asks for the groups to be selected again and does not apply old triangle numbers to other triangles." with:

> When the triangles of the source or its shape have changed, the conversion asks for the groups to be selected again and does not apply old triangle numbers to another mesh. This holds for the rebuild, the preview and both commands.

Under "Validation", change the first line to the correction commit and replace the test numbers with those below.

## Checks that ran

All of these ran on the content of the correction commit, and all passed:

- `cad-geom`, all library tests: 1,353 passed, 1 ignored.
- `solidcraft-feature-mesh-fit`, all tests: 67 passed, 2 ignored, and 3 of its example.
- `solidcraft-doc`, tests for meshes, format, lineage and pending changes: 404 passed, 3 ignored.
- `solidcraft-engine`, library tests for meshes (with `mesh_convert` and `mesh_groups`), schemas, hostile parameters, undo and cancelling: 1,329 passed, 2 ignored.
- `solidcraft-engine`, test program `integration`, tests for meshes, schemas and coverage: 922 passed.
- `solidcraft-ui-egui`, tests for the face groups, mesh forms, other forms, tiled views and texts: 819 passed, 3 ignored.
- Clippy with `--all-targets` and warnings as errors: `cad-geom`, `solidcraft-feature-mesh-fit`, `solidcraft-doc`, `solidcraft-engine`, `solidcraft-ui-egui`.
- `cargo xtask app-geometry`, `layers`, `mesh-decisions`, `lists`, `maths-copies`, `ui-containers`.
- `scripts/test-format-pending.sh`.
- `cargo check` of `solidcraft-ui-egui` for wasm32.
- rustfmt on the changed files.

Not run: the full suite, the full `cargo xtask ci`, the other integration test programs (they compile under Clippy), and the app by hand on a screen. No new screenshots were made: the form looks the same.

There are no new interface texts. The changed texts are the guide and the parameter descriptions of the two commands, both in English only, as before.

## Notes

- `groups.area` is no longer an input of `mesh.convert` and `mesh.groups`. `groups.mesh` is now an object with `digest` and `shape`, to be passed back as `mesh.groups` returned it. Neither command form has been released.
- A design saved with an earlier build of this branch, with groups changed by hand, holds the old field, which this version does not know. Opening such a file was not tested; convert the mesh again.
