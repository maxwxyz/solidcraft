@maxwxyz thank you, this does what the issue asks: the box closes, the loose lid is left out, and the repair says so with the right distance. Two things before it can go in.

1. **A design saved by a release.** The void fix changes a repair that already built: by your table, the box whose void misses a face was 4600 mm³ and is 3400 mm³ now. Someone may have such a design saved. Please add one saved by 0.79.0 and a test that opens it, in the way of `crates/engine/src/tests/repair_flat_face_with_a_hole_saved.rs`: shown as saved with 4600 mm³, then rebuilt with 3400 mm³ and the notice that it came out differently. A curved loose cap that 0.79.0 closed to a lens beside the box would be a good second one, because a later step may use its faces. If you would rather have us make these, say so here and we will.
2. **When the voids can't be told, the repair should say so.** In `repair()`, an error from `shells_nested` other than a stop goes only to the log. The void has been set aside by `sewn` and comes back from `unsewn` as a solid of its own, so the part has too much volume, is reported as closed, and the person sees nothing. Please carry this in the report and into the warning of the Repair step, for example "It could not be told whether a closed shell inside the part is a void. Check its volume."

Expected: with Patch holes on, the part closes without the loose face, the message names what is missing, voids stay voids, and nothing else of the part goes.
Actual: that is so by reading, for flat sheets and for curved ones on one surface. The two gaps are the ones above.
Not handled: an open piece of several curved surfaces stays with its holes named, and a part of loose flat sheets only is refused as before. Both are fine.
Callers: `repair` is called by the Repair feature in `eval.rs` alone outside tests. `points_on`, `signed_volume`, `surrounds` and `boxed_in` in `distance.rs` do for `pieces_with_voids` what they did before. `patched_pieces` takes the place of `sheet_doubled_by`, which has no caller left.
Tests checked: crates/engine/src/cmd/browser.rs::repair_part_leaves_a_loose_lid_out_and_names_it asserts 4000 mm³, 1600 mm², 6 faces, 1 shell, the gap of 0.5 mm, Undo, Redo, saving and opening, and the same part from STEP. crates/kernel-solidcore/src/repair.rs::a_thin_box_and_a_real_inner_shell_are_not_loose_faces asserts 3400 mm³ with the void or the box open.
Fails on main: yes, by reading: `main` refuses the box with the lid, and `loose_faces` is not in its reply.
Ran: nothing by me, I read it.
Old designs: the file in `pending/` is right, so a saved repair is built again. No test opens a design saved by a release, see 1.
Fixes coverage: every point of https://github.com/tangency-labs/solidcraft/issues/39294 has a test.
Bot findings: 5114573460 is right, see 2. 5114573465 is right and small: in `a_curved_loose_sheet_is_left_out_and_the_box_closes`, please compare `l.faces` with the sheet's own faces (`all` has them already). 5114573462 needs nothing for the app side.
Compromises: "An open piece of several curved surfaces also stays, with its holes named": accepted, it may be a real part of the body.
Files read: crates/doc/src/eval.rs, crates/engine/src/cmd/browser.rs, crates/engine/src/schema/browser.rs, crates/kernel-api/src/op_values.rs, crates/kernel-api/src/refusals.rs, crates/kernel-solidcore/src/distance.rs, crates/kernel-solidcore/src/lib.rs, crates/kernel-solidcore/src/repair.rs, crates/kernel-solidcore/src/surfaces.rs, crates/kernel/src/lib.rs, crates/kernel/src/result_versions/pending/exchange-repair-loose-faces.txt, solidcore/crates/solidcore-ops/src/record_check.rs

Reviewed at 2351e6a5c6.

<!-- review-lane v2 #45836 2351e6a5c6 CHANGES rev-big-110 -->
