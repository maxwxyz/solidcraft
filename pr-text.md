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

**Weld picks:** two points that round to the same text now read the same on either side of zero, so taking one out of the list goes by its place and leaves the other. "All points of this sketch" had the same comparison and dropped the points it had just added; they stay now.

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
| `viewport_overlays_tests.rs`, the section's status | `Y · -25.40 mm` and seven more of the kind | `Y · −25.40 mm` and so on |
| `extrude_edit_tests.rs`, the value box beside the arrow | `-10 mm`, and the taper as its field holds it | `−10 mm`, and that taper with `−`; the check that the stored distance is `-10 mm` is unchanged |
| `drawing_sheet_page_tests.rs`, the offset while a view is moved | built with `-` | built with `−`, with a check of the two directions |
| `design_properties.rs`, a moment that rounds to zero | does not start with `-` | starts with neither `-` nor `−` |

In `dialogs_weld_tests.rs` a pick is taken out with the panel's own event, which now names its place, instead of editing the list by hand; the picks left are the same. In `gallery_tests.rs` and `keyboard_focus_tests.rs` of the UI kit only a call has one more argument.

## Validation

On Linux, on commit a4ac1e409b:

| Crate | Tests | Result |
|---|---|---|
| `display-units` | all | 10 passed |
| `ui-kit` | all unit tests | 854 passed |
| `ui-egui` | all unit tests | 12569 passed, 61 ignored |
| `ui-egui` | `scenarios` | 217 passed, 1 ignored |
| `ui-egui` | `integration` | 133 passed, 4 ignored |
| `ui-egui` | `icon_audit`, `broken_view_preview` | 6 passed, 1 ignored |

- `cargo clippy --all-targets -- -D warnings` for `solidcraft-ui-egui`, `solidcraft-ui-kit` and `solidcraft-display-units`: clean.
- `cargo xtask fmt --check`, `lists`, `ui-containers`, `ui-modules`, `layers` and `skills`: pass.

After that the last two commits of #40339 were merged in 6ee23608ea. On that commit:

| Crate | Tests | Result |
|---|---|---|
| `solidcraft-engine` | `integration`, filter `generator` | 70 passed |
| `ui-egui` | unit tests, filter `dialogs_assembly` | 281 passed, 3 ignored |
| `ui-kit` | all unit tests | 854 passed |

- They include the three tests #40339 extends there: `a_table_number_with_a_real_minus_is_a_number`, `offsets_typed_as_expressions_stay_expressions_on_a_turned_part` and `a_minus_in_a_value_cell_is_written_as_typed_and_words_keep_theirs`.
- `cargo check --locked -p solidcraft-sketch`: passes.
- `cargo xtask lists`, `ui-containers`, `ui-modules`, `layers` and `skills`: pass.

The unit tests were built with the `ci` profile, `ui-egui` itself without optimisation and debug information, and ran in separate processes.

## Screenshots of the behavior (when observable)

## Integration status

Builds on #40339, which brings the shared helper and reads a typed or pasted `−`. Its commits up to e1e53f182a are part of this branch, so #40339 goes in first. The merges had one conflict, an import line in `dim_view.rs`; one field that both sides had added to a test helper of the grid was joined into one.

#38994 and #38995 change the numbers in the drawing panels and in the joint dynamics rows. This pull request leaves those lines alone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx6yVBdXU4ZnzvMFWXJ
