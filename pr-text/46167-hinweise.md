# 46167: CI error and review notes

Commit: `a78654416e8f05a5cb85c1a71326165532e95421`, one commit directly on `22c383dfa85ee5cfa014661fc0896905530c5201`, without main.

## CI, "Quick compile"

`crates/engine/src/tests/step_import_options.rs` matched the list of bodies as a slice. On main this list has been a `SharedSlice` since `b105d77ef2`, and a slice pattern does not work on it. The test now goes through the list with `iter()`, which builds with and without main.

Checked on a local merge with main (`682ba8d038`), which is not pushed and had no conflicts:

- With the old line the engine tests fail with the same E0529 as in CI. With the new line they build.
- `cargo check --tests` also passes there for kernel-solidcore, cadmpeg, io, doc, ui-egui, solidcore-step and solidcore-ops.
- The engine tests were checked there for import, clipboard, component links and history only (910 tests). All of them at once need more memory than the test machine has.

## Licence in the FreeCAD example files

The commit is the earlier `5839dfdc54bf16e4722a4091de97fd9fbd3e6c3d` plus this change and the one under "Build with the newest main". `make_faces_apart_fcstd.py` now sets the licence `MIT OR Apache-2.0` and the address `https://github.com/tangency-labs/solidcraft` before it saves. All four files (`faces_apart`, `faces_within_tolerance`, `faces_two_tolerances`, `faces_many`) were written again with the same FreeCAD 26.3.

Checked:

- Each `Document.xml` holds the new licence and address. The old text is gone. No file holds a person's name, an e-mail address or a local path.
- The shapes and colours in the files are byte for byte the same as before, so tolerances, face counts and volumes are too. Only the licence, the address, the dates, the document id, the object numbers and, in `faces_two_tolerances`, the order of two display entries changed.
- The four io tests that read these files pass, each with both readers. No cadmpeg test reads them.
- `cargo fmt --check` and `cargo xtask assets` pass.

## Build with the newest main

Checked on a local merge with main at `0290d1f0d3757a28062e8b8cf7bc68a8d206ff64` (2 January 2027, 15:36 UTC), which is not pushed and had no conflicts.

- A new test on main, `a_part_comes_from_its_worker_with_its_box_measured`, creates `Source::Item` without the field `join_faces` that this PR had added, so the kernel-solidcore tests did not build. The field is gone. Designs saved before this PR now use a variant of their own, `Source::ItemFacesApart`, so `Source::Item` has the same form as on main. The result of an import does not change.
- After that, `cargo check --tests` passes there for kernel-solidcore, io and cadmpeg. It passed for ui-egui and for engine before this small change, which is private to kernel-solidcore. The engine tests were checked for import, clipboard, component links and history only (923 tests), because all of them at once need more memory than the test machine has.
- On the commit itself the kernel-solidcore tests of import, stitch and repair were run again: 522 passed, 7 ignored. Clippy for kernel-solidcore and `cargo fmt --check` pass.

The other test numbers below are from `5839dfdc54b` and were not measured again.

## Answers

All nine notes were right and are fixed.

**5119761738, one accuracy for the whole FreeCAD file.** Fixed. Each object's accuracy is now written for that object alone, and only its faces are joined at it. Before, a block that says 0.0001 mm was closed at the 0.005 mm of a cube in the same file. New test `freecad_objects_in_one_file_keep_their_own_tolerances` with a new example file, for both readers. It fails when all objects get the largest value again.

**5119761745, coordinates of the opening.** Fixed. The place is now given in the coordinates of the design, at the first placement of the component that holds the part. `a_part_written_face_by_face_is_one_body` now also moves the component by 100 mm and expects x = 160 mm. Without the conversion it gives x = 60 mm and fails.

**5119761733, more than 1024 faces with "Import with cadmpeg".** Fixed. That reader takes at most 1024 shells in one body, so a larger object is no longer grouped for it. It is read as before, with its faces apart. The standard way still joins such an object. New test `a_freecad_object_of_very_many_faces_is_read` with 1025 faces. It fails without the limit ("more than 1024 shells").

**5119761759, more than two faces at one edge in a very large part.** Fixed. Above 1024 faces the part is still joined, because it could not be read at all otherwise, but the import now says that more than two faces meet at one edge and that the joining has to be checked. New test `more_faces_than_a_body_has_shells_say_where_three_of_them_meet` with 1057 faces. It fails without the message. The same part without the third face gives no message.

**5119761753, search in a list for every face.** Fixed. The kept faces are looked up in a set. The order of the faces stays the same. No new test, because the result does not change.

**5119761761, geometry outside solidcore.** Fixed. The size of a set of edges is now measured in solidcore (`solidcore_ops::curve_reach`). It uses the points where a curve turns back instead of eight points along each curve. Only a curve whose turning points cannot be found is still measured by points along it. New test `curves_reach_to_where_they_turn_back`.

**5119761764, work on every frame.** Fixed. The place of the opening is found once and kept until the design or its model changes. The text of the tooltip is the same. New test `an_open_imports_gap_is_sought_once_in_each_state`. Without the kept value it counts 5 searches instead of 1 and fails.

**5119761767, rounding twice and "-0.00 mm".** Fixed. A coordinate is rounded once, and the minus sign is left out only when every digit shown is zero. New test `a_small_negative_length_has_no_minus_sign_as_zero`.

**5119761773, text replaced inside names.** Fixed. Nothing in the STEP text is replaced any more to state the accuracy. New lines are only added at the end of the data. The tests `joining_accuracies_are_stated_for_each_item_alone` and `a_marked_object_gets_its_name_back_and_its_own_accuracy` use names that contain the searched text.

## Changed sentences in the PR text

Under "Change", replace

> If they do not close, the part is one open body. The import says so, gives the place of the first gap, and names the commands that can close it: Patch, Stitch or Repair Part.

with

> If they do not close, the part is one open body. The import says so, gives the place of the first gap in the coordinates of the design, and names the commands that can close it: Patch, Stitch or Repair Part.

Replace

> How close the faces have to be is taken from the file.

with

> How close the faces have to be is taken from the file. In a FreeCAD file each object has its own accuracy, and one object does not change how another one is joined.

Replace

> One limit: a box without a lid, written face by face, also gets the message about a gap. The file looks the same as one where a face was lost.

with

> Limits:
>
> - A box without a lid, written face by face, also gets the message about a gap. The file looks the same as one where a face was lost.
> - A part of more than 1024 loose faces is joined even where more than two faces meet at one edge, because it could not be read otherwise. The import then says that the joining has to be checked.
> - "Import with cadmpeg" does not join the faces of a FreeCAD object of more than 1024 faces. It reads them apart, as before.

## New test numbers

Replace the list under "Tests on the final code" with:

- solidcore-step: 627 passed, 3 ignored. solidcore-ops, tests of curves: 74 passed. cadmpeg: 108 passed.
- kernel-solidcore, tests of import, stitch and repair: 522 passed, 7 ignored.
- io, all tests: 1854 passed, 8 ignored, 1 failed. The failing test, `agent_path_in_temp_dir_needs_a_scope_and_the_temporary_folder`, expects the source folder to be outside the temporary folder, and here it was in `/tmp`. With another temporary folder it passes.
- engine, tests of STEP, import, clipboard, component links and history: 782 passed, 9 ignored.
- ui-egui, tests of timeline, import and browser: 1002 passed, 6 ignored.

Also:

- FCStd and STEP example files read with the program before and after this commit: 156 files, the same bodies, volumes and messages. One of them cannot be read, before and after.
- Clippy with `-D warnings` passes for all targets of solidcore-step, solidcore-ops, kernel-solidcore, cadmpeg, io, kernel, kernel-api, doc and ui-egui, and for the engine library.
- `cargo fmt --check` and `cargo xtask` lists, layers, app-geometry, mesh-decisions, ui-text-ids, `i18n --check --no-registry`, `licences --check` and assets pass, and so does `scripts/test-format-pending.sh`.
- The engine and ui-egui tests ran before the last small edits: formatting, and how a curve without known turning points is measured. The other tests listed above ran on the final code, except solidcore-step, which has not changed since.

Not run for this commit:

- the doc tests. 352 passed on `22c383dfa85`. In doc only the function for the place of the opening changed, and the engine test covers it. The doc tests build and pass Clippy.
- solidcore-cadir, which has not changed (72 passed before).
- the complete suites of kernel-solidcore, engine and ui-egui, and Clippy on the engine tests.
- the reading times in the PR text. They are from `22c383dfa85` and were not measured again.
- new screenshots. The texts in the existing ones are the same.

There is no test that fails without the fix for 5119761753 (the result is the same, only faster). The tests for 5119761761, 5119761767 and 5119761773 are new and pass, but were not run against the old code.
