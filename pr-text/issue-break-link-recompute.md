# Break Link beside the window evaluates the design's features twice as often as in the window

`control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` in `crates/ui-egui` fails every time here:

```
assertion `left == right` failed: features evaluated once on the worker, never re-evaluated on the window thread
  left: 4
 right: 2
```

`left` is how many features the worker's result has evaluated, `right` how many the same command evaluates in the window. The rest of the test up to there passes: the reply, the links, the undo step and the bodies are right. So the result is correct and the cost is a second evaluation, which matters on a large linked design.

**How to see it:** `RUST_MIN_STACK=67108864 cargo test -p solidcraft-ui-egui --lib break_link_runs_off_thread`

**Seen on** two branches that do not touch linked designs and share no changes: `9d1289d972` (#40202) and the work for #37828 on `main` 689d6462bb. It failed 6 of 6 times alone and 3 of 3 times with the other `control_job` tests.

**Not checked:** an untouched `main`, the latest release, and the default build profile. Both builds had `opt-level = 0` for `solidcraft-engine` and `solidcraft-ui-egui`, on Linux with 4 cores. The cause has not been looked for.
