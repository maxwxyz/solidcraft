# Test `stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten` fails on Linux

**Version:** `858cea9a2a0972d4b53438519cf3dadb86588fc2`, which contains `main` at `47f7f0b92c771f362f7842a3f3c0957674cfe95d`, Linux, 4 cores, `ci` profile with `opt-level=0` for `solidcraft-ui-egui`.

`prefs::tests::stand_up_memory_reopens_changed_files_and_can_be_disabled_or_forgotten` in `crates/ui-egui/src/prefs.rs` fails every time, also alone:

```
crates/ui-egui/src/prefs.rs:15884:9: assertion `left == right` failed: remembered stand-up applies on a cache hit
  left: Bool(false)
 right: true
```

With `SOLIDCRAFT_IMPORT_CACHE_DIR` set to an empty folder it fails too, and the folder stays empty.

Possible cause, not verified: `write_import_cache` in `crates/engine/src/cmd/file.rs` writes on a thread of its own while the check of the parts runs on, and the test opens the file again at once.
