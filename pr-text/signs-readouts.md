Negative numbers in the window: a real minus sign (−) instead of a hyphen, and no sign on a rounded zero

## Change

Almost every negative number in the window is written with the keyboard hyphen `-`. It is short and sits low, so in a dense table or beside a dimension it is easy to miss. With this change a person reads the proper minus sign `−` there:

| Where | Before | Now |
|---|---|---|
| Parameters, Value | `-5.0000 mm` | `−5.0000 mm` |
| Quick measure on a corner | `-60.00 mm, -40.00 mm, 0.00 mm` | `−60.00 mm, −40.00 mm, 0.00 mm` |
| Properties, center of mass | `(-40.00, -25.00, -5.00) mm` | `(−40.00, −25.00, −5.00) mm` |
| View angles, Right view | `Yaw -90.0°` | `Yaw −90.0°` |
| A value field of a dialog that holds `-10 mm` | `-10 mm` | `−10 mm` |
| A length of −0.001 mm at two decimals | `-0.00 mm` | `0.00 mm` |

**Readouts** (measuring, properties, dimensions and labels on the model, the status line, dialogs, joints, rendering) write their numbers with the shared `Signed` helper from #40339. It also drops the sign of a value that rounds to zero.

**Value fields** still hold exactly the text that was typed, with `-`. Only the painted text has `−`, one character for one, so the cursor, the selection, undo and the check whether something was edited work as before. Names, comments, text parameters, threads such as `1/4-20` and ranges are painted as they are.

**Unchanged:** `-` can be typed everywhere. A copied value, the design file, exports and the replies to scripts keep `-`. That includes what a click on the quick measure readout, the copy buttons in Measure, a value in Properties and a cell in Parameters put on the clipboard.

One limit: a plain number field and the value box of a slider show `−` at rest and `-` while they have the keyboard. They are egui's own number field, which paints the text that is being typed as it is.

Not part of this pull request: drawings and sketch tolerances, the translated texts, and messages that come from the engine. The numbers in the drawing panels and in the joint dynamics rows are left for later because #38994 and #38995 are changing those lines.

Fixes #40332. Part of #40330.

Changes a default: no

Test change: these existing tests fix a text that the window paints, and that text now has the minus sign. No expected value, position or count changed.

| Test file | Before | Now |
|---|---|---|
| `dialogs_dense.rs` | `Missing edge at (-70 mm, 0 mm, 10 mm)` | `Missing edge at (−70 mm, 0 mm, 10 mm)` |
| `dialogs_assembly_tests.rs` | `Stopped at -1` | `Stopped at −1` |
| `dialogs_coupling_tests.rs` | `-2 deg / deg` | `−2 deg / deg` |
| `viewport_overlays_tests.rs` | `Yaw -90.0°`, `Roll -10.0°` | `Yaw −90.0°`, `Roll −10.0°` |
| `extrude_edit_tests.rs`, the value box beside the arrow | `-10 mm`, and the taper as its field holds it | `−10 mm`, and that taper with `−`; the check that the stored distance is `-10 mm` is unchanged |
| `drawing_sheet_page_tests.rs`, the offset while a view is moved | built with `-` | built with `−`, with a check of the two directions |
| `design_properties.rs`, a moment that rounds to zero | does not start with `-` | starts with neither `-` nor `−` |

In `gallery_tests.rs` and `keyboard_focus_tests.rs` of the UI kit only a call has one more argument.

## Validation

On Linux. The full test run of the final commit is still going; its numbers replace this list when it is done.

- On the final commit de2fee96a0: `cargo xtask lists`, `ui-containers`, `ui-modules`, `layers` and `skills` pass.
- On 49e64096e5, before the last commits of #40339 were merged: all 851 tests of `ui-kit` and all 10 tests of `display-units` pass.
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-ui-egui`, `solidcraft-ui-kit` and `solidcraft-display-units` was clean on 7bdb7d02e7, also before that merge.
- Not finished yet: the unit tests, the scenarios and the integration tests of `ui-egui` on the final commit, and Clippy after the merge.

## Screenshots of the behavior (when observable)

## Integration status

Builds on #40339, which brings the shared helper and reads a typed or pasted `−`. Its commits up to 0242fd6b2e are part of this branch, so #40339 goes in first. Merging its last four commits had no conflicts; one field that both sides had added to a test helper of the grid was joined into one.

#38994 and #38995 change the numbers in the drawing panels and in the joint dynamics rows. This pull request leaves those lines alone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx6yVBdXU4ZnzvMFWXJ
