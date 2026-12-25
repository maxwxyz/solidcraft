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

Commit `a818f25a74`. Formatting of the changed files and `git diff --check` are clean. **Not compiled and not tested yet**: the first build is still running. The results go here once they are in.

New or extended tests, in `round_pick_tests.rs` and `dialogs_all_tests.rs`: every one of these fields takes a click on the middle of an edge; each construction and a tangent plane follow that middle when the part changes; and the table of fields with one purpose lists them.

## Screenshots of the behavior (when observable)

A 40 x 30 x 20 mm box, Construct, Point At Vertex, and a click on the middle of the top front edge at (20, 0, 20). The ring marks the click.

Before (release 0.72.0): the field stays empty and OK stays off.

![Before](images/edge-middle-before.png)

After: the point is taken, and OK makes a construction point there.

(The picture follows once the build is done: `images/edge-middle-after.png`.)

## Integration status

Starts at `6572c42758`, the head of #39692. Checked for text conflicts on `a818f25a74`: none with `main` at `47d91ba1d8`. With #40141 at `22ff61326b` there is one in `crates/ui-egui/src/round_pick_tests.rs`, where both add tests at the same place. With #40221 at `95d0a75984` there is one in `crates/ui-egui/src/dialogs.rs`, where both sort the construction tools' fields by purpose. Both sides are kept in each.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
