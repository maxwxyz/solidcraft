Title: Two ui-egui tests fail when only that crate's tests are built

## What happens

Two unit tests of `solidcraft-ui-egui` fail when the crate's tests are built on their own. They pass when `solidcraft-engine` is tested in the same build:

- `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run`: the number of evaluated features differs, 4 instead of 2.
- `timeline::tests::a_feature_taken_from_a_saved_design_shows_no_time_until_it_is_evaluated_again`: `geometry()` returns `None`.

The app is not affected. It costs time for anyone who tests only the crate they changed: the failures look like their own.

## Cause

A saved model is only trusted when the program knows its evaluation source, or when `solidcraft-io` is built with the feature `trust-unknown-source` (`source_trusted` in `crates/io/src/design/native_cache.rs`). A test program never sets the source. The feature is only enabled by the dev-dependencies of `solidcraft-engine` (`crates/engine/Cargo.toml`), so it is missing when `solidcraft-ui-egui` is tested alone.

## Expected

The tests pass however they are selected. Enabling the same feature in the dev-dependencies of `crates/ui-egui/Cargo.toml` should do it; this has not been tried.

## Checked

SolidCraft 0.77.0 on Linux, upstream commit `47f7f0b92c` with the change for #44490 on top, `ci` profile. That change only sets the stack size of threads and touches neither the feature nor the dev-dependencies. The unchanged base was not built separately. Alone: both tests fail every time, also when run singly. Built together with `solidcraft-engine`: both pass.
