<!-- Branch: codex/scale-construction-point -->
<!-- Title: Scale takes a construction point or the middle of an edge as its base point -->

## Change

Scale makes a body larger or smaller about a base point, the one place that stays where it is. The Base point field took a corner, a face, a sketch point or the origin. A click on a construction point did nothing there, though a construction point is often made for exactly this, and neither did a click on the middle of an edge.

Now the field takes both, besides everything it took before:

- **A construction point.** The Scale saves the point itself, not where it was, so it follows when the point moves, also after saving and opening the design.
- **The middle of a straight edge.** It is saved as the middle of that edge and follows the edge.
- **A round edge** is saved as that edge, for its centre. Before, the click sent the place of the centre as if it were a corner.

A click on a face still takes the face.

The construction point or the edge can belong to another part. The Scale is then about the point where it is shown, and stays about it when either part is moved. For this the Scale saves one new value, `placed`, with a construction point and with the middle of an edge (`crates/doc/src/format/pending/scale-about-placed-point.rs`). A design saved earlier does not have it and keeps its result, also when its Scale is edited without picking another point.

Bodies of several parts can be scaled together about such a point. They are then scaled as one where they stand: with a factor of 0.5 and the point at x = 0, a body that starts at x = 200 starts at x = 100. Factors that differ act along the X, Y and Z of the first body's part.

A point picked in a field also stays what it is while many more snap points wake before OK. After 256 more, the middle of an edge was sent as a corner. This is the change of #40141, word for word.

Not changed here: a corner or a face of another part that is placed apart is still read as if it were on the scaled part, so the Scale is about the wrong place. That was so before this change; it is #40625, with a fix in #40626.

Commands can name the middle of an edge as `{"edge": [x, y, z], "snap": "middle"}` wherever they take a reference to the model.

Part of #39319. Builds on #39692, which builds on #39683.

Changes a default: no

## Validation

Commit `f4d78dbf08`:

- `cargo fmt --all -- --check`, `git diff --check` and `scripts/test-format-pending.sh`: clean. The last commit changes two files of the app crate alone; those were checked with `rustfmt`.
- On `2ff06a2a79`, one commit earlier, the engine's tests filtered to `scale`, `schema::tests`, `references_match`, `construct`, `frames::`, `perforat`, `timeline_edit` and `redefine`: 550 passed, 0 failed. The engine's code is the same on both commits.
- On `2ff06a2a79`, the app crate's tests filtered to `scale`, `only_scale`, `fields_of_one_purpose`, `round_pick_tests`, `snap_wake`, `clipboard`, `dialogs_move` and `dialogs_align`: 355 passed, 0 failed.
- The last commit puts the change and the test of #40141 in place of an own version of the same. In that form they ran on #40475 (`3f0744c760`), which has the same code there; on this branch they did not run. All tests ran with a 32 MB thread stack.
- On `6572c42758`, where this branch starts, five of the new and extended tests fail, in the versions of the first commit; the scene of two of them was corrected afterwards and not tried there again. `scale_about_a_construction_point_of_a_moved_and_turned_part_is_about_that_point` passes there: the command could do that already. `only_scales_base_point_takes_points_and_faces_alike` needs this change to compile.
- The five tests of the last two commits fail with the sources of `03532a00e9`, the commit before them: another point by an edit, bodies of two parts, the holes of a perforated sheet, the middle of an edge on a part whose move is not captured, and the picked middle after 256 other points. That was tried on the branch of #40626.

Not run: the whole test suite, Clippy, the tests of the `doc` crate and the other tests; CI does that.

New: Scale takes and follows a construction point, the middle of an edge and a round edge; a face stays a pick of its own, and a sketch point on another copy of its part is not taken; a construction point or the middle of an edge of another part is used where it is shown, also after either part moves and after saving and opening; an older Scale keeps its result, and reads another point given by an edit of its saved values where that is shown; bodies of two parts, one of them turned, are scaled as one where they stand, and so are the holes of a perforated sheet; a construction from the middle of an edge is right on a part whose move is not captured.

Test change: `scale_about_a_pick_on_a_moved_and_turned_part_is_about_that_pick` has the middle of an edge as another case, `hovering_a_round_pick_draws_its_axis_or_centre` has Scale's Base point as another field, `construction_picks_on_a_part_whose_move_is_pending_are_found_where_the_design_has_it` has the middle of an edge, `scaling_a_perforated_sheet_scales_its_holes` has a sheet in a part of its own, and the schema tests list the new form of a reference. No existing expectation changes.

## Screenshots of the behavior (when observable)

A 40 x 30 x 20 mm box and a construction point named Pin, 15 mm to the left of its front corner. Scale with a factor of 0.5, and a click on Pin for the Base point. The ring marks the click.

Before (release 0.72.0): the click is ignored, and the box shrinks about its own centre.

![Before](images/scale-point-before.png)

After: Pin is the base point, and the box shrinks towards it.

![After](images/scale-point-after.png)

The picture after is from a build of this branch merged with `codex/edge-middle-point-fields` (`9e0271c4d2`).

## Integration status

Starts at `6572c42758`, the head of #39692. Checked for text conflicts on `f4d78dbf08`: none with `main` at `60f0d7c85f`, with #40141 at `22ff61326b`, with #40221 at `95d0a75984`, with #40482 at `a727b92058` or with #40475 at `3f0744c760`. With #40468 at `55f533c9c0` there is one in `crates/doc/src/eval.rs`, where Scale finds its base point: #40468 adds its check `placed_by_what_is_there` before that, and both stay.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
