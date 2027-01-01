# Review notes on PR 45816

One commit on the head of the PR (`75d6972ec8c35339e2fb260b635ff3f787405b64`): `028dcc3b9a4e71490735f8825a1fe05d7abbd541`. main is not merged.

All six notes were right. Checking them turned up a seventh fault of the same kind, in the last section: it gave a wrong area without a word.

## Answers

### 5114913397

Right, fixed. `prune_params` keeps the parameters that the distance of a kept cut reads, and through the existing loop those they read. Test: `the_distance_of_a_kept_cut_takes_its_parameters_along` in `component_extract.rs`, with `SliceZ = Base + 3 mm` used by nothing but the cut. Without the fix the extraction is refused: "unknown parameter `SliceZ`". A parameter that nothing in the component uses still stays behind.

### 5114913402

Right, fixed. A measurement that has a name in expressions is renamed there also when its step is gone. One that can't be a parameter has no such name and is left as it was. Test: `a_kept_measurement_without_its_step_is_renamed_in_expressions_too` in `markups_tests.rs`.

### 5114913408

Right, fixed. On the pen wheel Keep Cut Area is behind More now, so every direction does what it did before. The menu of the mouse keeps the entry where it is. Test: `the_pen_wheel_of_a_cut_face_keeps_its_directions` in `section_browser_tests.rs` compares the wheel with the one of the same menu without the entry.

### 5114913383

Right, fixed together with 5114913394. The body that is cut and the body whose face or edge the plane follows are looked for each on its own, by the same rule as a measured body: the placement it was picked in, or else the only one that can be meant. Test: `a_kept_cut_follows_a_face_of_another_body_to_another_component` in `markups_tests.rs`. It moves only the other body, moves its component, suppresses the step and takes it back, and then moves the body that is cut as well. While the two are in different placed components the value is measured in the list and is no parameter, as between two bodies, and the row says so.

### 5114913394

Right, fixed. The face or edge a plane follows is carried along like a measured one, also when the measured body does not move. That was not enough by itself: a linked design calls its faces otherwise, and its flat faces can have another origin. So the face or edge is found again by its exact geometry, and the plane is converted to its frame there. If it can't be found, the measurement is lost with a reason and gives no number. Test: `a_kept_cut_follows_a_face_into_a_link_and_back` in `component_extract.rs`, with a plane on a face, one across an edge and a tilted one, through extraction with and without the components, both changes of the link mode, a move and breaking the link.

### 5114913389

Right, fixed, though the code came with #44989 and not with this change. The variables that the curves hide are looked up once. Measured with a sketch of 1,000 and 2,000 equation curves, in one run each: 50 ms and 197 ms before, 1.5 ms and 2.9 ms after. No test fails without this fix, because it changes only the time, and tests here must not depend on a clock. `an_equation_curve_hides_only_its_own_variable` in `crates/doc/src/tests.rs` holds on to the names that are found.

## Found while checking

A tilted plane that follows an axis (a round face or an edge) was measured at another angle once the body of that axis went to a component that is turned. In the test the area went from 179.17 to 125.00 mm² with the state `ok`, while the parameter kept 179.17 mm². This also happened when the axis is on the body that is cut. The direction of an axis was chosen by its largest coordinate, and that changes with the component. Now it is the direction it had where its feature made the body. Test: `a_tilted_cut_turns_with_what_it_follows` in `markups_tests.rs`, for an edge, an axis and a flat face.

A plane of a kept cut is stored by that direction too. Only builds of this PR can have saved one the old way, and only a plane that follows an axis of a body that an earlier step turned would be read at another angle.

Saved sections choose the direction as before. From the code they do not go along when the body they follow goes to another component: their plane is marked as stale there. This was read, not run.

## Tests

The program code of the commit is what was tested. After the engine and window tests only the test for 5114913389 went from `params.rs` to `tests.rs`, and the tests of `solidcraft-doc` ran again after that.

- Each new test was also run with the program code of the PR's head. All six tests of behaviour fail there, the one for 5114913389 was not run there.
- `solidcraft-doc`: 652 passed (expressions, parameters, measuring, sections, names, renaming, formats, equations).
- `solidcraft-engine`: 2,707 passed (kept measurements, areas, cuts, sections, parameters, schemas, component links, extraction, transfer and moving features), 1 failed: `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese`, known from before, the fonts of this computer.
- `solidcraft-ui-egui`: 400 passed (Measure, the kept list, sections, the menus of the view, the pen wheel).
- `solidcraft-exchange`, `edits`: 9 passed.
- Clippy on all targets of `solidcraft-doc`, `-engine` and `-ui-egui` with warnings as errors, `cargo fmt --check`, and the checks of lists, layers, geometry in the app, mesh decisions, containers, copies of maths and raw files: no findings.
- `cargo check` for wasm32 of `solidcraft-doc`, `-io`, `-exchange`, `-engine`, `-ui-egui` and `-web`: no errors.

Not run: the integration tests of the engine and the command line, the whole test suite, Windows and macOS. No new texts, no new fields in the format, no new pictures.

The commit carries a session line at its end, which can go when it is taken over.
