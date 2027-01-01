# PR 45455: answers to the nine review hints

Commit `318c5adf12b0f0595c72eae71c84b73d1e91b30d`, directly on `c7a5c1086afc3de9589864ae102ee53295e94afa`. `main` is not merged.

Follow-up commit `60f180999d11c91dda6bc06cff9bcb5244e38520`, directly on `318c5adf12`: the rest of 5110997465 and 5110997432.

The hint texts could not be read from this session, because its GitHub access covers the fork only. The answers
follow the descriptions in the orders; the follow-up commit was made after a comparison with the wording.

## Saved and copied texts

- **5110997476**: Correct, fixed: Properties copies a material name character by character, so `Alloy −5` stays `Alloy −5`, and only number cells are copied with `-`.
- **5110997455**: Correct, fixed: an expression in the add row stays as typed until the parameter is added, so `STRIP−4` keeps its sign when the unit Text is chosen last, while `−4 mm` is saved as `-4 mm`.

## Output for programs and logs

- **5110997471**: Correct, fixed in `318c5adf12`: `ui.describe` writes `-` on the numbers of the draft readout and of the status.
- **5110997465**: Correct, fixed in `60f180999d`: `ui.selectOther` gives the coordinates of a point with `-` in `label`, `short_label`, the group `name` and `picked`, while the list in the window keeps `−` and body names stay as they are.
- **5110997432**: Correct, fixed in `318c5adf12` and `60f180999d`: the messages in a problem report have `-`, also when the log is empty and its lines come from the messages, and lines that an earlier version wrote to the log with `−` are converted when they are read.
- **5110997409**: Correct, fixed: full-width punctuation such as `：` counts as a break before a number, so `偏移：−5 mm` is reported as `偏移：-5 mm`.

## Others

- **5110997422**: Correct, fixed: a detail region centre that is written as a zero is `0`, also for values such as -0.0000005.
- **5110997417**: Correct, fixed: a path or a file name keeps its characters in the window and in replies, for example `/tmp/Teil −5/Rib −2.step`.
- **5110997412**: Correct, fixed: a word longer than 2048 bytes, more than any written-out number needs, is no longer copied to look for a minus sign; this covers point clouds and the airfoil, weld and generator table readers.

## More places of the same kind, found in the diff

- The log on disk, the command log, the replies of `ui.start` and `ui.operations`, and a copied second moment of area have `-`.
- The other control replies were searched for texts made with `Signed` or `shown`: `ui.inspect`, the other modules of
  `ui.describe`, `ui.selection`, `ui.browser`, `ui.menu`, `view.pick` and the assistant's replies. They give raw values
  or already convert their texts, so nothing else was changed.
- Generator window: only JSON numbers get the sign, a zero has none, and texts stay as they are.
- Errors of background jobs, saves and operations are kept as the engine wrote them; only the window paints the minus sign.
- `crates/display-units` is now part of the key of the saved model, because `doc` reads the numbers of expressions with it. An existing test in `crates/io` demands this and failed until the crate was listed. The PR itself added the dependency, so its head `c7a5c1086a` has the same gap.

## Known limit

A name in free text without quotes, such as `Rib −5`, cannot be told from a number, so a reply writes it with `-`.

## Tests

### `60f180999d`

- `solidcraft-ui-egui --lib`, filters `select_other issue_report control module_host`: 631 passed, 0 failed, 2 ignored.
- With the two corrections switched off, `grouped_section_rows_keep_rim_numbers_and_point_coordinates` and
  `issue_report_lists_the_last_messages_and_a_failing_feature_that_is_not_the_latest` fail on the `−`.
- `clippy --all-targets -- -D warnings` for `solidcraft-ui-egui` and `cargo xtask fmt --check` are clean.
- The full suites were not run again.

### `318c5adf12`

Full test builds of the changed crates with no test module left out, profile `ci`.

| Run | Commit | Result |
|---|---|---|
| `solidcraft-ui-egui --lib`, all | `4d642cc9f6` | 12812 passed, 1 failed, 61 ignored |
| `solidcraft-ui-egui --lib`, filter `measure messages operations` | `318c5adf12` | 180 passed, the one above included |
| `solidcraft-ui-egui` `scenarios` / `integration` / `icon_audit` / `broken_view_preview` | `318c5adf12` | 222 / 145 / 5 / 1 passed |
| `solidcraft-display-units` / `-ui-kit` / `-ui-intent` / `-io` / `-doc`, `--lib` | `4d642cc9f6` | 12 / 865 / 6 / 1644 / 3173 passed |
| `solidcraft-io --test dxf_paths`, `solidcraft-doc --test saved_model_decode` | `318c5adf12` | 31 / 1 passed |
| `ui-kit-gallery` | `318c5adf12` | 9 passed |
| `solidcraft-engine --lib`, all | `318c5adf12` | 14357 passed, 4 failed, 56 ignored |
| `solidcraft-engine --test integration` | `318c5adf12` | 3529 passed, 9 failed, 10 ignored |
| `solidcraft-engine` `atomic_commands` / `step_export_regressions` / `weld_curved_app_joint` | `318c5adf12` | 3 / 3 / 1 passed |

`4d642cc9f6` and `318c5adf12` differ only in the body of one test in `crates/ui-egui/src/dialogs_dense.rs`. That test
was the one failure: its second pass closed a section that the first pass had opened.

The failures of `solidcraft-engine` are not from this PR. The same tests were run alone on the PR's parent
`242384ee72` and on `318c5adf12`, with the same result:

- `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed` and
  `checks_on_random_drives_match_fresh_measurements` pass alone on both; they failed only in the full run.
- `a_failed_save_keeps_a_drawing_files_link_and_what_it_cannot_read` fails on both as root, because root may write
  anywhere. It passes on `318c5adf12` as an ordinary user.
- `fillet_fit_taper_closes_to_a_point` fails on both.
- Nine of the ten tests of `sheet_3d_first` in `--test integration` fail on both.

Whether the last two groups also fail in CI was not checked.

Clean on `318c5adf12`: `clippy --all-targets -- -D warnings` for all crates above, the wasm check of
`solidcraft-ui-egui`, and xtask `fmt --check`, `lists`, `ui-containers`, `ui-modules`, `layers`, `app-geometry` and
`mesh-decisions`.

Not run: `cargo xtask ci` as a whole. The three weld timing targets of `solidcraft-engine` were built; all their tests
are marked `ignored`.
