Title: Check of 41636 (Edit Hole starts from the saved hole)

Checked: the commit `e83fe2e11e` of 41636, taken over unchanged as `e4886079fb` on the branch `claude/jolly-tesla-q0y7jr` (base `main` d3f0f86edc plus the fixes for #41582, #41583 and #41584).

## Result

The fix is right and needs no correction.

- Without the three new lines in `for_feature_filled`, `edit_hole_starts_from_the_saved_hole_whatever_is_selected` fails: `Bore selected: nothing else was picked for the hole`.
- With them it passes.
- In the app, with a hole clicked in the History and then edited: release 0.73.0 puts the hole itself into Target Bodies, shows no preview and keeps OK grey. With the fix Target Bodies is empty, the preview is there and OK is active.

## Numbers

Built with the `ci` profile on Linux x86_64 at `e4886079fb`. Every test ran in its own process.

- `solidcraft-ui-egui`, all tests with `hole`, `edit_feature` or `target_bodies` in the name: 421 passed, 0 failed, 2 ignored (`bench_ten_holes_over_many_bodies_and_over_one` and `whole_body_highlight_cost_from_the_models_own_triangles`, both are measurements marked as ignored in the code).
- Clippy with `-D warnings` for `solidcraft-ui-egui`, all targets, test code included: no findings (run at `4322a8f3fb`, which has the same code in this crate).

Not run: the full test suite and the browser build.

## Pictures

A plate with one hole. The hole is clicked in the History, then edited.

| Size | Before (release 0.73.0) | After |
|---|---|---|
| 1280×720 | `bilder/41636-edit-hole-before-1280x720.png` | `bilder/41636-edit-hole-after-1280x720.png` |
| 960×600 | `bilder/41636-edit-hole-before-960x600.png` | `bilder/41636-edit-hole-after-960x600.png` |

🤖 Generated with [Claude Code](https://claude.com/claude-code)
