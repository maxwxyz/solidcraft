Values: a pasted minus sign or dash is read like a typed "-" in formulas, fields, tables and scripts

## Change

A number copied from a standard, a data sheet or a web page often has a real minus sign (`−`) or a dash instead of the `-` on the keyboard. Formulas already read `−5 mm`, but other places did not. A value of `1e−3 mm` was refused, and with a parameter named `e` = 7 mm it became 4 mm without a word. In Extrude, the arrow keys and the step arrows did nothing on a pasted `−5 mm`.

Now all of these are read like a typed `-`:

| Character | As a sign (at the start, after an operator, a bracket or a comma) | Between two values |
|---|---|---|
| `-` `−` `﹣` `－` | minus | minus |
| `–` `‐` `‑` | minus | refused, and the message names the character |

`10–20 mm` is refused because a dash between two values usually means a range. Read as a subtraction it would be −10 mm, a wrong size without a word.

- **Formulas** follow this rule, exponents included: `1e−3 mm` is 0.001 mm, whether or not there is a parameter `e`. A dash as the sign of an exponent (`1e–3`) counts too. The issue does not list that case, but no other reading of it makes sense.
- **Value fields** turn these characters into `-` as you type or paste, so the arrow keys, the wheel, the step arrows and dragging the label work, and the design stores `-5 mm`. This includes the cells for values in the parameter and configuration tables, the value boxes in the view and the sketch dimension box.
- **Names, comments, text parameters and quoted text** keep the characters you typed.
- **Everything else that reads a number itself** uses the same rule: configuration rules, stored coordinates and directions, CSV and weld tables, tables of generator packages, point clouds, airfoils, `parse_int` and `parse_float` in scripts, plugin forms and command line values.

A formula that comes from a command, a script or the command line keeps its text as given and gives the same value.

The rule is in one place, `typed` in `crates/display-units`. The crate also gets `Signed` and `shown`, which write a real minus. Nothing uses those two yet: what the app shows does not change here (#40330 plans that).

What changes for designs that exist already:

- `−` in a stored formula reads as before and the text stays as it is. The one exception is the bug above: a stored `2e−3` in a design with a parameter `e` was 2 · e − 3 and is now 0.002.
- A configuration rule, a coordinate or a direction stored with `−` was not taken for a plain number in a few places. Now it is.

Two things are left out on purpose. The angle and offset fields in drawings and the joint dynamics are moved to the kit's number reader, which reads `−` already, by #38994 and #38995. And `craft-script` has its own short list of the characters, because that crate may not depend on a SolidCraft crate.

Fixes #40331

Changes a default: no

Test change: no expected value of an existing test changed. Lines that changed: one call of `wide_cell_editor` in `fields_tests.rs` passes the new argument that says whether a cell holds words; the Value column in `grid_tests.rs` takes its cell kind from the test, so one test can cover both kinds; the lists in `slider_tests.rs`, `dim_view.rs` and the fuzz alphabet in `expr.rs` got the new characters; the lists of kit fields in `ui_kit_guard_tests.rs` and `i18n.rs` name the new `value_cell_editor`.

## Validation

On Linux, on commit 0242fd6b2e unless stated otherwise. Only the tests around the change were run, in a build without optimisation to save time; the full suites are left to CI.

| Crate | Tests | Result |
|---|---|---|
| `display-units` | all | 10 passed (at 80b5488c87, unchanged since) |
| `ui-kit` | fields, grid, slider, value boxes, number parsing | 134 passed (at ad67d0284e, unchanged since) |
| `craft-script` | all library tests, normal dev profile | 72 passed (at ad67d0284e, unchanged since) |
| `doc` | formulas, parameters, rules, tables, weld import, directions, mirrored and moved bodies, hostile input | 193 passed |
| `io` | airfoils and point clouds | 22 passed |
| `engine` | library: tables and hostile input, with `hostile_params_never_panic`; integration: generator tables, parameters, CSV | 154 and 197 passed |
| `solidcraft-cli` | preview and render values; `export-snapshot`, `run`, `render` | 6 and 51 passed |
| `ui-egui` | value fields, stepping, value boxes, Extrude, parameter and configuration windows, plugin forms, joint offsets, text and kit guards | 795 passed, 1 failed (see below) |

- The one failure is the existing test `focused_only_steps_a_drag_or_type_number_only_during_its_edit`. It stops at a debug assertion in egui about textures that were not taken over, not at one of its own checks. It fails with the same message on `main` at 47d91ba1d8, and passes on this branch with that assertion switched off. This build has debug assertions switched on, the `ci` profile switches them off. It was not run with that profile here.
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-doc`, `solidcraft-ui-egui` and `solidcraft-cli`: clean. For `solidcraft-io`, `craft-script`, `solidcraft-ui-kit`, `solidcraft-display-units`, `solidcraft-engine` and the kit gallery it was clean on the same sources before the last test fixes, which touched none of them.
- `cargo xtask layers`, `app-geometry`, `ui-containers`, `lists` and `skills`: pass. `cargo xtask shared` was not run to the end.

The cases from the issue and where they are tested:

| Case | Test |
|---|---|
| `1e−3 mm` equals `1e-3 mm`, with a parameter `e` too | `a_pasted_exponent_stays_an_exponent_beside_a_parameter_e` in `expr.rs` |
| `–5 mm` is −5 mm; `10–20 mm` is refused and the message names the dash | `a_dash_is_a_sign_and_never_a_subtraction` in `expr.rs` |
| `−5 mm` pasted into Extrude: arrow keys, wheel, step arrows, dragging the label; the saved design has `-5 mm` | `a_real_minus_pasted_into_the_distance_steps_drags_and_is_saved_as_a_typed_one` in `extrude_edit_tests.rs` |
| A stored design with `−` in a formula and a coordinate is read as with `-` | `a_design_with_a_real_minus_reads_as_with_a_typed_one` in `doc/src/tests.rs` |
| Names, comments, text parameters and quoted text keep their characters | `a_pasted_minus_is_saved_as_typed_in_values_and_kept_in_words` in `params_dialog.rs`, `a_configuration_cell_takes_a_pasted_minus_as_typed_and_keeps_words` in `manage_dialogs_tests.rs`, and the tests of `typed` in `display-units` |

Not checked: a real window with a real clipboard, macOS, Windows and the browser. The window tests feed the paste event straight into the app.

## Screenshots of the behavior (when observable)

## Integration status

Branched from `main` at 47d91ba1d8, without a merge or a rebase since. Whether it merges with today's `main` was not checked.

- #38994 and #38995 change `drawing_workspace/panels.rs`, `placement.rs`, `detail.rs` and the joint dynamics in `dialogs_assembly.rs`. This branch leaves those places alone.
- The next steps of #40330 build on `crates/display-units` from this branch. Their four branches on the fork (message catalogs, info icon, model tolerance, readouts) merge with this one without conflicts, as of 25 December 2026.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NmuQ1PEwc7LYMeQz
