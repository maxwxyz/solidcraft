<!-- Branch: codex/edge-middle-point-fields -->
<!-- Title: Construction planes, axes and points, Cell Grid and Living Hinge take a click on the middle of an edge -->

## Change

Some tools ask for one point on the model: Point At Vertex, Axis Through Two Points, Plane Through Three Points, Tangent Plane, the anchor of a cell grid or a living hinge, and others. The middle of a straight edge is a point people often want there, and Offset Plane and Plane at Angle already take it. In these tools a click on it did nothing: the pointer showed no point and the field stayed empty.

Now all of them show the middle of the edge under the pointer and take a click on it. These fields change:

- **Construct**: the point fields of Point At Vertex, Point at Average of Points, Axis Through Two Points, Axis Perpendicular To Face or Plane, Plane Through Three Points, Plane Through Axis And Point and Plane Through Point, Square To Line, and At point in Tangent Plane. They save a reference to the middle of that edge, so the plane, axis or point follows when the edge gets longer or moves.
- **Cell Grid and Living Hinge**, Anchor. These two commands save only where the anchor is, for the middle of an edge as for a corner before. Living Hinge still takes no sketch or construction points for that reason.

The Construct fields are now built as point fields (`SelInput::point`), like the other fields for one point. Two things come with that: they also take the origin's point shown in the view, and they no longer take a sketch point on another copy of its part, where OK failed before. They keep taking points of a point cloud.

A round edge in Point At Vertex is unchanged: the click takes the edge, and the point is its centre.

Part of #39319. Builds on #39692, which builds on #39683.

Changes a default: no

## Validation

Commit `9e0271c4d2`:

- `cargo fmt --all -- --check` and `git diff --check`: clean.
- The app crate's tests filtered to `round_pick_tests`, `snap_wake`, `selection`, `fields_of_one_purpose` and the Construct, Tangent Plane, Cell Grid and Living Hinge dialog tests: 60 passed, 0 failed. The test program was built without optimisation (`opt-level=0`) and run with a 32 MB thread stack.
- The new and extended tests fail on `6572c42758`, where this branch starts, and the other tests in `round_pick_tests.rs` pass there. The longer list in the table test was not tried there.

Not run: the whole test suite, Clippy and the other tests; CI does that.

New: a click on the middle of an edge fills every one of these fields, and each construction and a tangent plane follow that middle when the part changes.

Test change: `every_point_field_takes_every_kind_of_model_point` and `a_point_field_leaves_a_sketch_point_on_another_copy` now cover the Construct fields too, and expect Cell Grid and Living Hinge to take the middle of an edge, which they refused before. The table test `fields_of_one_purpose_take_the_same_picks` lists the Construct fields.

## Screenshots of the behavior (when observable)

A 40 x 30 x 20 mm box, Construct, Point At Vertex, and a click on the middle of the top front edge at (20, 0, 20). The ring marks the click.

Before (release 0.72.0): the field stays empty and OK stays off.

![Before](images/edge-middle-before.png)

After: the point is taken, and OK makes a construction point there.

![After](images/edge-middle-after.png)

The picture after is from a build of this branch merged with `codex/scale-construction-point` (`03532a00e9`).

## Integration status

Starts at `6572c42758`, the head of #39692. Checked for text conflicts on `9e0271c4d2`: none with `main` at `47d91ba1d8` and none with #40141 at `22ff61326b`. With #40221 at `95d0a75984` there is one in `crates/ui-egui/src/dialogs.rs`, where both sort the construction tools' fields by purpose: `Takes` gets #40221's cases plus `Point`, and `At point` in Tangent Plane becomes `SelInput::point`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
