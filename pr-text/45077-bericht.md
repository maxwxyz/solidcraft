# Report on the twelve notes for PR 45077 (#44942)

**Commit:** `7fdabfa243753479efd8fba5cd9c21714398ce28`, one commit on the head `5178e26b7fc55563e896841ebee581cc03d229a3`. main is not merged. It is on the session branch `claude/peaceful-ptolemy-f6itla` only and has no `pr-text` in it.

All twelve notes are right. Each is fixed in this commit.

| Note | Real | What was wrong and what it does now | Test |
|---|---|---|---|
| 5104968015 (Major) | yes | Enter set a result whose OK is held back. The command itself now refuses a result that is not confirmed, and Enter in a value no longer asks for it. | `fit_linkage_shows_the_pose_where_the_motion_breaks` |
| 5104968029 (Major) | yes | With the point cleared or a joint chosen that drives no four-bar, the old result stayed and could be set. It goes, a search under way stops, and OK compares what was asked with what the dialog asks now. | `fit_linkage_forgets_a_result_with_its_point_or_joint` |
| 5104968021 (Major) | yes | In the browser the whole search ran in one frame. It now goes on for about 30 ms in each frame, as opening a file does there. The time and **Stop** are drawn in between. No JavaScript. | `fit_linkage_searches_in_the_frames_without_a_thread`, `a_search_in_steps_is_the_same`, `a_search_in_steps_finds_the_same`, `work_stops_at_each_rest_and_ends_the_same` |
| 5104967957 | yes | A parameter could lift the marker off the height of an `[x, y, z]` target without that counting. The height is now part of the error, of the search and of the verdict. `[x, y]` targets are compared in the plane as before. | `a_parameter_that_lifts_the_marker_counts_for_the_error`, `a_height_is_met_or_missed_like_a_place` |
| 5104967965 | yes | A miss whose motion nothing had confirmed could be set. It keeps its verdict, a warning says so, and OK and Enter are held back. | `fit_linkage_holds_back_a_miss_nothing_confirmed`, `a_result_nothing_confirmed_can_not_be_set` |
| 5104967912 | yes | "No linkage can be built" claimed more than a search can show. It is "No linkage found within these ranges" now, in all eight languages. | text only |
| 5104967919 | yes | The test accepted an empty path. It asks for more than ten points now. | `the_arms_of_the_reference_linkage_come_out_at_20` |
| 5104967933 | yes | The test accepted fewer hits than targets. It asks for three now. | `free_targets_keep_their_order_and_pivots_can_vary` |
| 5104967941 | yes | Without `targets` but with `vary`, the command refused. It answers the linkage as it is, as its schema says. | `without_targets_it_is_the_linkage_as_it_is` |
| 5104967948 | yes | Driving the results got the full time once more. Search and driving share `budget_s` now, three quarters and one quarter. | `the_search_and_the_driving_share_the_time` |
| 5104968036 | yes | A way of more than ten turns was dropped, and the next one was reported for the wrong target. Such angles are refused with a message now. | `inputs_too_far_apart_are_refused`, `what_can_not_be_asked_is_refused` |
| 5104968045 | yes | A crank made longer than the ground added a whole turn to two joint angles, so limits refused a good result. The angles go on from where they were. | `a_dimension_set_adds_no_whole_turn_to_a_joint` |

## Limits that stay

- One step of the search in the browser is one linkage. Where a parameter can only be tried by building the parts again, one step takes as long as that rebuild.
- When the time is up, driving stops at the next pose. Building a result on the design once is not cut short, so a request can go over `budget_s` by that.

## What ran on this commit

- solidcore `cad-geom`: all 1285 library tests pass, 1 ignored. Clippy with all targets is clean.
- Engine, `motion` and `schema`: 1033 passed, 1 ignored.
- Window, `fit_linkage`, `trace` and `dialogs_all`: 50 passed.
- Clippy `-D warnings` with `--all-targets` for engine and ui-egui: clean. That builds all test files of both.
- `cargo check --target wasm32-unknown-unknown -p solidcraft-ui-egui`: passes.
- `cargo xtask` lists, app-geometry, layers, mesh-decisions, ui-containers, assets: pass.
- Just before the commit, on the same code but for two test corrections: engine `motion joints:: schema hostile control_pending plugin parameters read_only` with 2219 passed, 6 ignored and one failure, and window `fit_linkage trace dialogs_all dialogs_dense catalog locale i18n length_input` with 293 passed and one failure. Both failures were new tests of mine that asked wrongly. They are corrected and in the runs above.

## Proof that the tests need the fixes

With the fixes switched off, five engine tests and four window tests of the table fail, and the other tests of this feature pass. The same was done for the joint angles in `cad-geom`. Not proved this way: the shared time, whose old form had no function to test, the three-hits check, which only tightens a test, and the changed text. `a_height_is_met_or_missed_like_a_place`, the refusal in `cad-geom` and the tests of the steps are for functions that did not exist before.

Not run: the full `cargo xtask ci`, `cargo xtask i18n`, the app in a browser, macOS and Windows. No new pictures: nothing they show has changed.

## Changes to the PR text

Whole text with these changes: `pr-text/44942.md` on the session branch.

- Old: **Targets** are typed or picked in the view, in order, in the coordinates of the design or of a fixed part.
  New: **Targets** are typed or picked in the view, in order, in the coordinates of the design or of a fixed part. A target given with its height counts as met only where the height is right too.

- Old: **Find Dimensions** searches on a copy, beside the window, with a time limit and a Stop button. The design does not change.
  New: **Find Dimensions** searches on a copy, beside the window, with a time limit and a Stop button. In the browser it works a little in every frame, so the window goes on there too. The design does not change.

- Old: **A miss is called a miss.** OK is off for a result whose motion breaks, jumps or could not be confirmed.
  New: **A miss is called a miss.** OK and Enter set nothing where the motion breaks, jumps or could not be confirmed, or where the point or the joint is another one by now.

- Old: **A miss can still be set**, with its warning, because the nearest dimensions are often a useful start. A motion that breaks cannot.
  New: **A miss can still be set**, with its warning, once its motion is confirmed, because the nearest dimensions are often a useful start. A motion that breaks cannot.

- Old: It says when it was cut short.
  New: It says when it was cut short. In the browser, a parameter that needs the parts built again for each try can hold a frame for as long as one rebuild takes.

- **Validation:** the table is replaced by the runs on the new commit.

- Old: on the parent commit `b69f4ac4750088024d247749b86f4dc359753da2`
  New: on the first commit of this change (`8acac0e21d` here)

- Old: The reference case was also done in the running app on Linux with software rendering, with real parts whose arm length is a parameter. The pictures are from that run.
  New: The reference case was also done in the running app on Linux with software rendering, with real parts whose arm length is a parameter. The pictures are from that run, on `5178e26b7f`. The last commit changes nothing they show.

- Old: Not run: the full `cargo xtask ci`, `cargo xtask i18n`, the web build, macOS and Windows.
  New: Not run: the full `cargo xtask ci`, `cargo xtask i18n`, the app in a browser, macOS and Windows.
