<!-- Branch: codex/edge-middle-point-fields -->
<!-- Title: Construction planes, axes and points, Cell Grid and Living Hinge take a click on the middle of an edge -->

## Change

Some tools ask for one point on the model: Point At Vertex, Axis Through Two Points, Plane Through Three Points, Tangent Plane, the anchor of a cell grid or a living hinge, and others. The middle of a straight edge is a point people often want there, and Offset Plane and Plane at Angle already take it. In these tools a click on it did nothing: the pointer showed no point and the field stayed empty.

Now all of them show the middle of the edge under the pointer and take a click on it. These fields change:

- **Construct**: the point fields of Point At Vertex, Point at Average of Points, Axis Through Two Points, Axis Perpendicular To Face or Plane, Plane Through Three Points, Plane Through Axis And Point and Plane Through Point, Square To Line, and At point in Tangent Plane. They save a reference to the middle of that edge, so the plane, axis or point follows when the edge gets longer or moves.
- **Cell Grid and Living Hinge**, Anchor. These two commands save only where the anchor is, for the middle of an edge as for a corner before. Living Hinge still takes no sketch or construction points for that reason.

The Construct fields are now built as point fields (`SelInput::point`), like the other fields for one point. Two things come with that: they also take the origin's point shown in the view, and they no longer take a sketch point on another copy of its part, where OK failed before. They keep taking points of a point cloud.

Two things that could lose the middle are fixed with it:

- A point picked in a field stays what it is while many more snap points wake before OK. After 256 more, the middle was sent as a corner. This is the change of #40141, word for word.
- On a part whose move is not captured yet, a construction from the middle of an edge finds the edge where the design has the part, as one from an edge or a corner does.

A round edge in Point At Vertex is unchanged: the click takes the edge, and the point is its centre.

Part of #39319. Builds on #39692, which builds on #39683.

Changes a default: no

## Validation

Commit `3f0744c760`:

- `cargo fmt --all -- --check` and `git diff --check`: clean.
- The app crate's tests filtered to `round_pick_tests`, `snap_wake`, `selection`, `fields_of_one_purpose`, `construct`, `tangent`, `cell_grid`, `living_hinge`, `scale`, `dialogs_move` and `dialogs_align`: 844 passed, 0 failed.
- The engine's tests filtered to `construct` and `frames::`: 274 passed, 0 failed. Both ran with a 32 MB thread stack.
- The new and extended tests of the fields fail on `6572c42758`, where this branch starts, and the other tests in `round_pick_tests.rs` pass there. The longer list in the table test was not tried there.
- The two tests of the last commit, `a_picked_middle_outlasts_the_points_woken_after_it` and the middle of an edge on a part whose move is not captured, fail without the change. That was tried on the branch of #40626, with the sources of #40476 at `03532a00e9`.

Not run: the whole test suite, Clippy and the other tests; CI does that.

New: a click on the middle of an edge fills every one of these fields, and each construction and a tangent plane follow that middle when the part changes; a picked middle is still sent as the middle after more than 256 other points woke.

Test change: `every_point_field_takes_every_kind_of_model_point` and `a_point_field_leaves_a_sketch_point_on_another_copy` now cover the Construct fields too, and expect Cell Grid and Living Hinge to take the middle of an edge, which they refused before. The table test `fields_of_one_purpose_take_the_same_picks` lists the Construct fields. `construction_picks_on_a_part_whose_move_is_pending_are_found_where_the_design_has_it` has the middle of an edge as another case.

## Screenshots of the behavior (when observable)

A 40 x 30 x 20 mm box, Construct, Point At Vertex, and a click on the middle of the top front edge at (20, 0, 20). The ring marks the click.

Before (release 0.72.0): the field stays empty and OK stays off.

![Before](images/edge-middle-before.png)

After: the point is taken, and OK makes a construction point there.

![After](images/edge-middle-after.png)

The picture after is from a build of this branch merged with `codex/scale-construction-point` (`03532a00e9`).

## Integration status

Starts at `6572c42758`, the head of #39692. Checked for text conflicts on `3f0744c760`: none with `main` at `60f0d7c85f`, with #40141 at `22ff61326b`, with #40482 at `a727b92058`, with #40468 at `55f533c9c0` or with #40476 at `f4d78dbf08`. With #40221 at `95d0a75984` there is one in `crates/ui-egui/src/dialogs.rs`, where both sort the construction tools' fields by purpose: `Takes` gets #40221's cases plus `Point`, and `At point` in Tangent Plane becomes `SelInput::point`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
