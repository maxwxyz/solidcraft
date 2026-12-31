# #45454, hint 5111996925: degree sign for the second angle

**The hint is right.** In `crates/feature-cam/src/lib.rs`, the message for a lobe too narrow for its roller wrote the roller's angle as `°` (line 210) and the profile's angle as `deg` (line 211).

- Commit: `e176967506b2111e4c0a52241c5ea41ceaeb31a9`, directly on `6ea6a057d0287bc30f63083bfebbce3322d11c07`, without `main`.
- Change: line 211 now writes `°` too. No other text a person reads in this crate has `deg` after a number. The one left (line 855) is in a test's own failure message.
- Test: the existing test that provokes this refusal now also checks its text: two `°`, no ` deg`.
- `cargo test -p solidcraft-feature-cam`: 7 passed, 0 failed.
- `cargo clippy --all-targets -p solidcraft-feature-cam -- -D warnings` and `cargo fmt --check`: clean.

Possible answer to the comment (not posted):

> Right, the second angle in that message now has the degree sign too, and the test for this refusal checks the text.
