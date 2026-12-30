Title: The test for remembered stand-up answers fails when the tests of solidcraft-ui-egui are built on their own

### What happens

`prefs::tests::stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten` fails when only this crate's tests are built, every time:

```
cargo test --profile ci -p solidcraft-ui-egui --lib stand_up_memory
crates/ui-egui/src/prefs.rs:16042: assertion `left == right` failed: remembered stand-up applies on a cache hit
  left: Bool(false)
 right: true
```

### Why

The test expects the second open of the same STEP file to be reused from the import cache. The cache is used only when the build knows its evaluation source, or with the feature `trust-unknown-source` of `solidcraft-io` (`import_store_identity`, `crates/io/src/design/native_cache.rs:1156`). The app sets the source when it starts, the library's tests do not. The feature is switched on only by the dev-dependencies of `solidcraft-engine` (`crates/engine/Cargo.toml:151`), so it applies when the engine's tests are built in the same cargo call and not when the window's tests are built alone.

### Suggested fix

Give `solidcraft-ui-egui` the same dev-dependency on `solidcraft-io` with `trust-unknown-source`.

### How it was checked

Seen on Linux on a branch based on `340be19893`, which does not touch the import cache, the test or either `Cargo.toml`. The cause is read in the code. Not run: the same test on `main`, in a build of the whole workspace, and with the suggested fix. It affects tests only, not the app.
