# Review findings on 40339 and 40366

- Head of 40366: `3a16f01044e480fae2cf28c1715327ca29ed2c03`, pushed.
- 40339 stays on `328b2074ab835f6fc95192242a41c1554348cb4d`. Nothing was pushed to `claude/signs-1-input`; the fixes to its files are part of 40366.
- Done on 3a16f01044, no failure so far: `display-units` 11 passed, `ui-kit` 855 passed, `solidcraft-doc` filters `expr::` and `config::rules` 61 passed, `ui-egui` filters `dim_view`, `params_`, `dialogs_weld`, `weld_panel`, `transform_feedback`, `design_properties` and `a_reported_status` 325 passed. Clippy for `ui-egui`, `ui-kit`, `display-units` and `solidcraft-doc`: clean. `cargo xtask fmt --check`, `lists`, `ui-containers`, `ui-modules`, `layers`, `skills`, `app-geometry` and `mesh-decisions`: pass.
- Still running: all unit tests of `ui-egui` and `solidcraft-doc`, and the `generator` tests of the engine.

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
