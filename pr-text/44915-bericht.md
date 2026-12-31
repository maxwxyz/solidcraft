# Report on the notes for PR 44915 (#37754)

**Commit:** `a73ef61f8c8022fdb0c7bfc07de2b610cd138ddf`, one commit on the head `5644f254b74765d387e641cdf485cf14ca1f5830`. main is not merged. It is on the session branch `claude/peaceful-ptolemy-f6itla` only (joined with `-s ours`, so take it by its SHA) and has no `pr-text` in it.

All eleven open notes are right. 5103217320 was closed before and is not touched.

| Note | One sentence for the reply | Test |
|---|---|---|
| 5103217376 (Major) | Enter in a changed value now waits until that value has been read and matches, for a rebuild in this design as for a new one. | `rebuild_as_timeline_waits_for_the_value_enter_ends` |
| 5103217408 | Bores are now sorted by a total order and then grouped in columns 1e-6 mm wide, so the sort has no cycle to stumble over. | `bores_nearly_above_each_other_have_one_order` |
| 5103217401 | Two arcs now count as the same side only if they turn the same way. | `only_what_lies_elsewhere_has_moved` |
| 5103217413 | Wall coverage is now an acceptance test, so an area that is not a number leaves the wall unexplained. | `a_wall_without_an_area_is_named` |
| 5103217387 | A trial edit after which the part no longer measures what its width or height says is now refused, with both sizes named. | `an_edit_the_whole_height_does_not_survive_is_refused` |
| 5103217353 | The reading now belongs to the place the part was shown at, so a joint that is dragged or played starts a new one before OK is free. | `rebuild_as_timeline_reads_a_moved_part_again` |
| 5103217328 | The component that was active is active again after a rebuild that fails or is cancelled. | `a_rebuild_beside_the_body_keeps_to_names_and_component` |
| 5103217338 | New parameters now keep clear of every reserved name, text parameters included, with the same check that `parameters.add` uses. | `a_rebuild_beside_the_body_keeps_to_names_and_component` |
| 5103217345 | `here: true` now counts as a change to the design, and a blank path is no path, as in the handler. | `a_rebuilt_timeline_writes_a_file_only_where_its_command_does` |
| 5103217342 | The depth of the profile now comes from one function in `cad-geom`, used at both places. | none of its own: same value |
| 5103217361 | The ends of the drawn axis now come from `cad-geom`; the window only projects and paints. | `a_line_is_carried_past_both_ends` |
| 5103217371 | Font size, strokes and marks of the overlay now come from the theme tokens. | none of its own: looks only |

**Shared with 44443:** 5103217353, 5103217345 and 5103217361 concern code that is also in `39229712f0`. If 44443 merges first, these places need a look when 44915 is brought up to date.

## Limits that stay

- 5103217387 guards the trial edits of the dialog and of `inspect.check_timeline`. In the finished design, a later edit can still move the top of a round off the part, so that the dimension holds the round and not the outline. Constraints that exclude this do not exist in the sketch yet.
- An outline whose width or height is held by an arc centred on or behind the axis, such as a half disc, is refused: "its section could not be rebuilt". Nothing in the design changes. The cause is in the sketch solver, not in this PR. The text for an issue is in `pr-text/issue-far-dimension.md`.

## What ran

On the state of this commit, in debug builds:

- solidcore `cad-geom`, all library tests: 1112 passed, 1 ignored.
- Engine, `timeline_rebuild` and `control_pending`: 26 passed. `schema` and `hostile` ran before with the same code and passed; after that only the test for 5103217387 was corrected.
- Window, `rebuild_as_timeline`, `dialogs_all` and `catalog`: 114 passed.
- Clippy `-D warnings`, all targets: `cad-geom`, doc, engine and ui-egui are clean.
- `cargo xtask` lists, app-geometry, layers, mesh-decisions, ui-containers, assets: pass.

**The tests need the fixes:** with the fixes for 5103217387, 5103217328 and 5103217338, 5103217345, 5103217376 and 5103217353 switched off, exactly their three engine tests and two window tests fail. With the old `prism.rs`, exactly the three tests for 5103217401, 5103217408 and 5103217413 fail. 5103217328 and 5103217338 share one test and were switched off together.

Not run: the full `cargo xtask ci`, `cargo xtask i18n`, a build for the browser, the app itself, macOS and Windows.
