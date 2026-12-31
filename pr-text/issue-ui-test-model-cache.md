<!-- Title: Tests: a Break Link test of the window fails because test programs no longer trust a saved model -->

## What happens

`control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` in `crates/ui-egui/src/control_job.rs` fails when `solidcraft-ui-egui` is tested on its own:

> assertion `left == right` failed: features evaluated once on the worker, never re-evaluated on the window thread
> left: 4, right: 2

It is not in `tests/KNOWN_FAILING_TESTS`. The program itself is not affected, only the test.

## Cause

The test opens a saved assembly and then counts the features computed. It expects that opening computes none, because the file holds the model. Here opening computes two.

Since d5e77eab25 (27 December, "Build: stamp the model cache key in the programs, not in solidcraft-io") only a finished program sets the digest of its source. In a test program it is `unknown`, and `source_trusted` in `crates/io/src/design/native_cache.rs` then refuses the saved model. The feature `trust-unknown-source` of `solidcraft-io` lifts this for tests, but only the test dependencies of `solidcraft-engine` ask for it, those of `solidcraft-ui-egui` do not.

## How it was checked

- 25 and 26 December, before that commit: the test passed, with the crate built in the same way.
- 31 December, on the branch for #44982: the test fails every time, also alone. The branch changes none of the files named here.
- The same test program with a digest set in the debugger before `main`: the test passes.

Not checked: the test on a plain main. The lines named above are the same in the base commit `7c82b5348f`.

## Possible fix

Ask for `trust-unknown-source` in the test dependencies of `solidcraft-ui-egui`, as `solidcraft-engine` does. Not tried. Other tests of that crate that open a saved design may then go another way than they do now, so they need a run.
