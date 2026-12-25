# Review findings on 40339 and 40366

- Head of 40366: `3a16f01044e480fae2cf28c1715327ca29ed2c03`, pushed.
- 40339 stays on `328b2074ab835f6fc95192242a41c1554348cb4d`. Nothing was pushed to `claude/signs-1-input`; the fixes to its files are part of 40366.

## Tests

40366, commit 3a16f01044, no failure:

| Crate | Tests | Result |
|---|---|---|
| `display-units` | all | 11 passed |
| `ui-kit` | all unit tests | 855 passed |
| `ui-egui` | all unit tests | 12573 passed, 61 ignored |
| `solidcraft-doc` | all unit tests | 3123 passed, 41 ignored |
| `solidcraft-engine` | `integration`, filter `generator` | 70 passed |

The three tests 40339 extends (generator, joint offsets, grid) are among them. Clippy with `-D warnings` for `ui-egui`, `ui-kit`, `display-units` and `solidcraft-doc`: clean. For the engine its library and `integration` tests: clean; its own unit tests need more memory than this machine has. `cargo xtask fmt --check`, `lists`, `ui-containers`, `ui-modules`, `layers`, `skills`, `app-geometry`, `mesh-decisions`: pass. Not run again on this commit: `scenarios`, `integration`, `icon_audit` and `broken_view_preview` of `ui-egui` (green on a4ac1e409b).

40339, commit 328b2074ab: no run of its own here. Its merge into 40366, commit 6ee23608ea: engine `generator` 70 passed, `ui-egui` filter `dialogs_assembly` 281 passed and 3 ignored, `ui-kit` 854 passed, `cargo check --locked -p solidcraft-sketch` passes.

## Text of 40366

`signs-readouts.md` has the additions: weld picks (under Change), `dialogs_weld_tests.rs` (under Test change), the new Validation and the new Integration status.

## Findings in the files of 40339, fixed in 40366

1. `config_rules.rs`, a bare number in a rule (7773cddb07): Fixed. The unit is only added when `expr::is_bare_number` accepts the text, so `inf`, `nan` and `−inf` stay names of parameters, and `−2,5` and `2 1/8` get their unit like in any formula.
2. `expr.rs` and `display-units`, a dash after `%` (7773cddb07): Fixed. `%` counts as an operator in both places, in its full-width form too, so `7 % –4` reads as `7 % -4`. A comma right after `%` is still refused.
3. `dim_view.rs`, `is_plain_value` (e1e53f182a): Fixed. It asks `expr::is_literal`, so `2 gap` and `−2 gap` are expressions and a picked reference goes in at the cursor instead of replacing them.
4. `params_named.rs`, a slider on a text parameter (e1e53f182a): Fixed. A text parameter never gets a slider, even when its text reads as a number such as `−5`.
5. `grid.rs`, `commit` (e1e53f182a): Fixed. The text that opened a value cell is read as typed before it is compared and written, so `−7` and Enter in quick succession stores `-7`. Cells of words keep theirs.
6. `grid.rs`, rows a paste adds (e1e53f182a): Fixed. The grid hands a new row over as pasted, and the parameters table reads the minus once the row's unit is known, so a new `text` parameter keeps `STRIP−4`.

## Findings in the files of 40366

7. `control.rs`, the reported status (c59ed3cb2f): Fixed. The new `unshown` is the exact inverse of `shown`: it only touches a minus sign on a number or in its exponent, so `part−A.sc` stays as it is. The transform readout and the click that copies a value in Properties use it too, because a material's name was changed the same way there.
8. `dialogs_weld.rs`, chips that read the same (3a16f01044): Fixed. The panel tells which places were taken out, and only those picks go. "All points of this sketch" used the same comparison and dropped the points it had just added; it keeps them now.
9. `fields.rs`, number drafts (48989fdfa7): Fixed. An editor that holds a value stores a typed `−` as `-`, whether or not it completes expressions. Editors of words keep it.
