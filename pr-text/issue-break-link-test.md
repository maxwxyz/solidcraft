Title: `Test: break_link_runs_off_thread fails, because it compares a running total with the work of one step`

## What happens

The `solidcraft-ui-egui` library test `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` fails each time on Linux:

```text
assertion `left == right` failed: features evaluated once on the worker, never re-evaluated on the window thread
  left: 4
 right: 2
```

It is not in `tests/KNOWN_FAILING_TESTS`.

## Where it was seen

- Linux, `ci` profile, commit `8acedd84f9` ([#44271](https://github.com/tangency-labs/solidcraft/pull/44271) with the fixes from its review), run alone. That branch does not change `control_job.rs`.
- The same on the branch of [#44608](https://github.com/tangency-labs/solidcraft/pull/44608), four runs out of four.
- Not checked on `main` or in a release, and not on macOS or Windows.

## Likely cause (from reading the code, not proven by a fix)

`Model::recomputed` counts the features computed by every `evaluate` of a model and of the model it was copied from. The test compares two different things:

- `accepted_recomputed` is the total of the model after the job, which includes what opening the design computed;
- the synchronous twin takes the count after the job minus `twin_recomputed_before`.

Opening computes 2 features here and the job 2 more, so the total is 4 and the difference 2. The two agree only when opening the design computes nothing.

## Expected

The test takes the count before the job on both sides and compares the two differences. If opening should compute nothing here, that is the bug instead and the test is right to fail.

## How to reproduce

Run the library tests of `solidcraft-ui-egui` with the filter `break_link_runs_off_thread`.
