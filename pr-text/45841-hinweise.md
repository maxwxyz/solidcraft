# PR 45841: answers to the 22 review notes

Base: `7adaa979b7c009ff6bdd6b8130dd157e5e53fdfd`. Nothing was pushed to the pull request's branch, `main` was not merged, 39068 is untouched.

| Commit | What |
|---|---|
| `9634f19aec7dafefb5f9409f11b082efc5154edc` | Work out the way a sheet's length runs in cad-geom (5115124600) |
| `613b92cfb9c7e6a970b3cd64c9b869c9e1eeb1cf` | all other fixes, with their tests |

Result in short: 19 notes fixed, 3 answered without a change (5115124564, 5115124566, 5115124592).

## Answers

| Note | Answer |
|---|---|
| 5115124564<br>`assets/locales/pending/general-tolerance.json:1` | Not changed: files in `assets/locales/pending/` are exempt from the attribution rows, as the asset check says, and the text is our own. |
| 5115124566<br>`crates/doc/src/drawing/template.rs:86` | Not changed: the predicate takes only SolidCraft's own sentence, word for word, and a drawing saved by an older release has nothing else that lasts to tell it by, since its mark as an old drawing goes as soon as its language or profile is set; any other wording stays whole, and the same sentence typed by a person states the same tolerances. |
| 5115124572<br>`crates/engine/src/cmd/annotation_general_tests.rs:70` | Fixed: the helper now requires a query row for every dimension on an annotation plane and leaves out only those of ordinary sketches. |
| 5115124577<br>`crates/engine/src/cmd/annotation_general.rs:324` | Fixed, both parts: dimensions of one feature are compared by what they allow, an inherited tolerance included, and a radius counts as the diameter it stands for. |
| 5115124579<br>`crates/engine/src/cmd/annotation_general.rs:400` | Reproduced; the part's general profile rightly stays, because a frame on one placement is for that placement only, but now the reply says so in `why` and lists the frame in `on_one_placement`, and the window says it too. |
| 5115124582<br>`crates/engine/src/cmd/annotation_general.rs:520` | Fixed: each surface profile is compared with the first one to the same datums in the same order, their modifiers included. |
| 5115124583<br>`crates/engine/src/cmd/annotation_general.rs:684` | Fixed: the title block prints up to twelve significant digits instead of six decimals, so a small deviation isn't printed as ±0 and close range limits stay apart. |
| 5115124586<br>`crates/engine/src/cmd/annotation_query.rs:530` | Fixed: the findings are worked out for the component of the row and kept per component; a test counts which components are read. |
| 5115124592<br>`crates/engine/src/cmd/annotation_rules.rs:657` | Not changed here: this selection comes from #39068, on which this pull request is based, and the parallel test it makes already is `cad_geom`'s. |
| 5115124597<br>`crates/engine/src/cmd/component_extract_references.rs:319` | Fixed: the faces left out are looked up as faces, each from a point on it, and one that a later feature cut becomes each of its pieces. |
| 5115124600<br>`crates/engine/src/cmd/drawing_general.rs:24` | Fixed: the direction is now worked out by `cad_geom::axis_geom::length_direction`, with a test there; what is left in the engine picks a case, halves a reading or calls the shared placement functions. |
| 5115124604<br>`crates/engine/src/cmd/drawing_general.rs:52` | Fixed: a sphere that reads as a radius gets the notice, one that reads as a diameter doesn't. |
| 5115124607<br>`crates/engine/src/cmd/drawing_general.rs:70` | Fixed: centre marks, centre lines and pitch circles are followed to the edges they are on, so the dimension takes the general tolerance of the part it measures. |
| 5115124611<br>`crates/engine/src/cmd/drawing_general.rs:97` | Fixed: a torus's tube radius counts as a size, and the way between two outlines as a distance. |
| 5115124616<br>`crates/engine/src/cmd/file.rs:6882` | Fixed: the other STEP writer's reply has the same warning. |
| 5115124619<br>`crates/engine/src/title_block_text.rs:238` | Reproduced and fixed: on a drawing that isn't in millimetres the surface profile says `mm`; the saved value isn't converted, so nothing is rounded. |
| 5115124622<br>`crates/ui-egui/src/model_general_tolerance_tests.rs:122` | Fixed: the test asks the engine for the face at a point instead of ranking centroids. |
| 5115124626<br>`crates/ui-egui/src/model_general_tolerance.rs:102` | Fixed: the fields show up to twelve significant digits, and a table or profile nobody edited isn't sent at all, so OK leaves the saved values as they are. |
| 5115124629<br>`crates/ui-egui/src/model_general_tolerance.rs:217` | Reproduced and fixed: the face of a further copy is looked up in the design as shown, so the window names and opens the right component. |
| 5115124632<br>`crates/ui-egui/src/model_general_tolerance.rs:239` | Fixed: a face the model doesn't have now stays on the list until someone takes it off with a button, and one that was cut shows all its pieces; `except` also takes a saved face by its names. |
| 5115124636<br>`docs/drawing-gdt.md:449` | Fixed: the guide names the fields that `null` takes away. |
| 5115124639<br>`docs/drawing-gdt.md:476` | Fixed: the guide says `from`. |

## Tests

Every test is in a file that was there before. "Fails without" means: run on the code without that one fix, and it failed.

| Note | Test | Fails without |
|---|---|---|
| 5115124572 | helper `holds` in `annotation_general_tests.rs` | test fix, nothing to fail |
| 5115124577 | `two_dimensions_of_one_hole_that_allow_the_same_do_not_contradict` | yes, each of the two parts |
| 5115124579 | `a_profile_on_one_placement_says_why_the_parts_general_profile_stays`, and in the window `a_further_copy_of_a_part_names_the_parts_general_tolerance` | engine yes; the window's sentence comes after the check for 5115124629 and wasn't shown to fail on its own |
| 5115124582 | `surface_profiles_are_held_against_those_to_the_same_datums` | yes |
| 5115124583 | `a_general_tolerance_prints_its_own_places_and_its_profiles_unit` | yes |
| 5115124586 | `a_query_of_one_component_reads_no_others_dimensions` | yes |
| 5115124597 | `the_faces_a_general_profile_leaves_out_follow_extract_and_break_link` | yes, also for a face that was cut |
| 5115124600 | `a_length_is_measured_along_its_run_as_the_plane_shows_it` (cad-geom) | no bug, the maths only moved |
| 5115124604, 5115124611 | `a_sheets_radii_are_sizes_and_the_way_between_outlines_is_a_distance` | yes, sphere, torus and outlines each |
| 5115124607 | `a_distance_between_centre_marks_takes_the_general_tolerance_of_the_holes_part` | yes, marks, centre line and pitch circle each |
| 5115124616 | `a_step_export_names_the_general_tolerance_it_leaves_out` | yes |
| 5115124619 | `a_general_tolerance_prints_its_own_places_and_its_profiles_unit` | yes |
| 5115124622 | helper `index` in `model_general_tolerance_tests.rs` | test fix, nothing to fail |
| 5115124626 | `ok_keeps_the_saved_values_nobody_edited` | yes |
| 5115124629 | `a_further_copy_of_a_part_names_the_parts_general_tolerance` | yes |
| 5115124632 | `a_face_left_out_stays_on_the_list_by_the_names_it_was_saved_with`, and in the window `a_face_left_out_stays_on_the_list_until_someone_takes_it_off` | yes, both; the window's test stopped at the cut face, and the picture from before shows what it did with a lost one |

Runs:

- Engine, the areas touched (annotation, drawing, title block, component, schema, hostile parameters, export, parts, appearance, features): 5,522 passed, 4 failed, 17 ignored. Three of the four pass when run again alone: two had no memory left beside a build, and `a_failed_save_keeps_a_drawing_files_link_and_what_it_cannot_read` only fails as root. The fourth, `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese`, needs fonts this machine doesn't have; it failed the same way on `7adaa979b7`.
- After that only the centre line case of one test was sharpened; the 91 tests of the three areas concerned passed again.
- Engine, all integration tests at the final commit: 3,939 passed, 10 ignored, 9 failed; all nine are sheet metal tests that `tests/KNOWN_FAILING_TESTS` lists.
- Window crate, the areas touched: 1,414 passed, 3 ignored.
- cad-geom: the 18 tests of `axis_geom` passed.
- `cargo fmt --check` on the changed files; clippy with `-D warnings` on the engine and window crates at the final commit, on cad-geom, and on the engine at the first commit alone.
- `cargo xtask` lists, layers, app-geometry, maths-copies, mesh-decisions, ui-containers, i18n (without the command labels), skills.
- Not run: `cargo xtask ci` as a whole, the wasm build, the UI scenarios, the plugin and file tests outside these crates, Windows and macOS.

## What looks different

- The window, when a face left out isn't in the model: [before](45841-bilder/window-lost-face-before.png), [after](45841-bilder/window-lost-face-after.png).
- The title block on an inch drawing: [before](45841-bilder/title-block-inch-before.png), [after](45841-bilder/title-block-inch-after.png). On a drawing in millimetres it is as it was.
- On a face that has a surface profile on one copy only, the window says so in one more sentence (no picture).
