# A construction point on a body's corner jumps to another corner, without a message, when a feature that made the corner is suppressed

Probably an addition to #40473 and not an issue of its own: there the whole body goes, here only the corner does. Only the title and the summary of #40473 were compared, not its text.

## Steps

1. Make a box, 40 x 30 x 20 mm, with a corner at the origin.
2. Cut a box of 6 x 12 x 10 mm out of its top, with its corner at (5, 9, 10).
3. Make a construction point on the corner of the pocket's floor at (5, 9, 10) (`construct.point.vertex` with `{"point": {"vertex": [5, 9, 10]}}`).
4. Suppress the pocket.

## Result

The point moves to (0, 0, 20), a corner of the box. `timeline.suppress` answers with no `failing`, so nothing says that the picked corner is gone.

## Expected

The point is reported as lost, as a construction point at the centre of a round edge is: "the reference `...` no longer exists as it was picked; reselect it".

## Where

`point` in `crates/doc/src/construct.rs`, the arm for `GeoRef::Vertex`. When the saved edge names no longer meet in a vertex (`named_vertex` gives none), it takes the nearest vertex of any body, at any distance.

Seen on `a5a2ebbfa8`, so it is older than the change for #36919.
