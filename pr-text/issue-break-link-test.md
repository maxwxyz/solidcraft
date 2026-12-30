# Result: two window tests fail when `solidcraft-ui-egui` is built alone

No issue text is needed: both tests pass with the one line that pull request 42278 adds.

- Commit: main `4ef038ed4f`, with the empty claim `263c077e86` for 36651 on top. Linux, as root, `--profile ci`, `ui-egui` at opt-level 0 and without debug information, `RUST_MIN_STACK=8388608` or more.
- Build: `cargo test --profile ci -p solidcraft-ui-egui --lib <test>`. The package is built alone, so no other package's test features are on.

| Test | main | main with the line |
|---|---|---|
| `control_job::tests::break_link_runs_off_thread_with_relative_link_and_matches_window_run` | fails | passes |
| `prefs::tests::stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten` | fails | passes |

The line, in `[dev-dependencies]` of `crates/ui-egui/Cargo.toml`, tried here and not committed:

```toml
solidcraft-io = { workspace = true, features = ["trust-unknown-source"] }
```

## What fails without it

- `break_link_runs_off_thread_with_relative_link_and_matches_window_run`: 4 features evaluated instead of 2, "features evaluated once on the worker, never re-evaluated on the window thread".
- `stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten`: `import_reused` is false, "remembered stand-up applies on a cache hit".

## Cause

It is a gap in the test build, not a fault in the product, and it has nothing to do with root rights.

In this test binary `solidcraft_io::evaluation_source()` is `"unknown"`. `crates/io/src/design/native_cache.rs` then trusts neither the model saved in a design nor the import cache, unless `trust-unknown-source` is on. Only the dev-dependencies of `crates/engine` turn it on. So opening the saved design evaluates its 2 features again: the first test counts them on top of the 2 the command evaluates, and the second finds no import to reuse. With the line, a debug print in the first test showed 0 features evaluated by the open, instead of 2.

## Not checked

Only these two tests were run. Whether other tests of the package depend on the same feature was not looked at, and nothing was run in CI.
