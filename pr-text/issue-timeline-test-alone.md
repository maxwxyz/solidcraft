# A Timeline test fails when the window crate's tests are built on their own

## What happened

`timeline::tests::a_feature_taken_from_a_saved_design_shows_no_time_until_it_is_evaluated_again` fails when the tests of `solidcraft-ui-egui` are built without those of `solidcraft-engine`. It stops at `crates/ui-egui/src/timeline.rs:2898`: `geometry()` returns `None`, because the model cache in the design saved a moment before counts as another build's.

The app is not affected. Only this way of running the tests is.

## Steps to reproduce

1. Build and run the library tests of the package `solidcraft-ui-egui` alone, in the `ci` profile.
2. The test named above fails, every time.

## Cause

`crates/io/src/design/native_cache.rs` (`standing`, `source_trusted`) takes no model cache as its own while the evaluation source is `"unknown"`, which it is in every test program. The feature `trust-unknown-source` of `solidcraft-io` lifts that for tests. Only the dev-dependencies of `solidcraft-engine` turn it on (`crates/engine/Cargo.toml:151`). Built together with the engine's tests the window crate gets the feature too, so the test passes there; built alone it does not.

A possible fix: turn the feature on in the dev-dependencies of `crates/ui-egui/Cargo.toml` as well, where `solidcraft-io` is already listed.

## Version

Seen on Linux on a branch based on `b485406bef` (main of 2026-12-29, 0.77.0). The branch does not change the test, `crates/io` or either manifest. The cause was read from the sources at that commit; the test was not built separately there, and not checked in a release.
