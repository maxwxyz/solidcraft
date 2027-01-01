# #39068 on the current `main`: Clippy and fmt

Checked: `d79f2c0a426aa4e15ef09926cb58f6b4f445578b`, the trial merge of `main` (`5415c4e86b`) and the fix `1af8b07ce6a832717502be47ebd498d98155d5f6`.

**Result: no findings. No new commit is needed, `1af8b07ce6` can stay as it is.**

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | no changes |
| `cargo clippy --workspace --all-targets --profile ci --locked --keep-going -- -D warnings` | every target without findings, except `solidcraft-engine` (lib test): stopped for lack of memory, not by a finding |
| `cargo clippy -p solidcraft-engine --lib --tests --profile ci --locked`, in two halves | no findings |
| `cargo xtask lists` | passed |
| `cargo xtask layers` | passed |
| `cargo xtask app-geometry` | passed, with one note, see below |
| `cargo xtask mesh-decisions` | passed |
| `cargo xtask ui-containers` | passed |

Linux, clippy 0.1.100 (20ddd01716 2026-11-25).

## The unit tests of `solidcraft-engine`

Clippy needs more than 13.7 GB for them in one go, and this machine has 16 GB. So they were checked in two halves, each with one half of the 21,796 test functions switched off. Every test function was checked once. The library itself was checked in one go with `-D warnings`.

With half of the tests off, helpers and imports of the other half count as unused. These messages were compared: no helper and no import is unused in both halves. There was no other kind of message in either half.

CI runs this target in one go. That is the only part not run here exactly as in CI.

## Seen on the way

`cargo xtask app-geometry` notes that the line for `axis_angle` in `crates/ui-egui/src/gizmo.rs` is out of date. It passes all the same, and the pull request does not touch that file, so the note comes from `main`.

The tests were not run here; another session does that.
