# Six window tests fail when only the window's own package is tested in the dev profile

## What happens

Running the library tests of the `solidcraft-ui-egui` package on their own, in the plain `dev` profile, ends with six failures. Whoever tests only the package they changed gets a red result without having broken anything, and has to find out each time that the failures are not theirs.

The program itself is not affected; both causes are in how the tests are built.

**Three tests drop an unhandled texture update**

- `fonts::tests::a_fallback_face_with_a_line_gap_stays_on_the_first_faces_baseline`
- `fonts::tests::a_leading_face_with_a_line_gap_keeps_its_text_in_the_middle_of_the_row`
- `render_workspace::tests::frame_chips_use_smaller_free_regions_and_hide_only_what_does_not_fit`

They stop with "Dropped TexturesDelta with 1 unapplied deltas. Deltas need to be handled." The message is a debug assertion in `vendor/egui/crates/epaint/src/textures.rs`, line 337. The `dev` profile has debug assertions on, the `ci` profile has them off.

**Three tests expect a saved model to be reused, and it is not**

- `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run`: 4 features evaluated instead of 2
- `prefs::tests::stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten`: `import_reused` is false instead of true
- `timeline::tests::a_feature_taken_from_a_saved_design_shows_no_time_until_it_is_evaluated_again`: the design has no saved geometry to read

A test program does not know which source it was built from, and such a build trusts no saved model (`source_trusted` in `crates/io/src/design/native_cache.rs`). The feature `trust-unknown-source` of `solidcraft-io` lifts that for tests, but only the development dependencies of `solidcraft-engine` turn it on. `solidcraft-ui-egui` lists `solidcraft-io` there without it, so the feature is missing whenever the engine's tests are not built along.

## What I expected

The tests of a package pass on their own as well as together with the whole workspace, in the `dev` and in the `ci` profile.

## Where

Linux, `main` at `543b8090ca` with only the empty claim commit `d38e64959ba7278f278a002fe3f8fb60e48f8379` on top. All six failed there in a run of only these tests, and again in two complete runs on a later commit that does not touch them. I did not check whether they pass in the `ci` profile or together with the whole workspace; the causes above come from reading the code and the messages. The last release cannot show this, as it contains no tests.

## Possible fix

- Turn on `trust-unknown-source` in the development dependencies of `solidcraft-ui-egui`, as the engine does.
- Let the three texture tests take or clear the texture update before they drop it.
