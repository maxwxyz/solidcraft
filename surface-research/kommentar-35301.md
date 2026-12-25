One part has changed since the report: the import now says that it leaves free curves out, with their number and some names ([`free_curves.rs`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/kernel-solidcore/src/step_in/free_curves.rs#L38), read at `0b976da3bc`, not run). So the loss isn't silent any more, but the curves are still missing.

A proposal for how they could come in, so that they can be used right away:

- Each curve set becomes one 3D sketch in its component, with the name from the file. Its curves are fixed.
- No new kind of object is needed. Sweep, Loft, Boundary and Project already take 3D sketch curves.
- Lines, circles, ellipses and B-splines stay exact. 3D control-point splines in a sketch have no own knots today (#34997), so a B-spline with uneven knots needs that first, or a fixed curve that keeps its exact form, as linked curves do.
- Points in a set become 3D points.
- Curves that merely repeat the edges of a body in the same file are left out, and the message says how many.

Checks:

- [ ] The file attached here gives 1 surface and 9 sketches with one curve and two end points each.
- [ ] The control points match the file within 0.000001 mm.
- [ ] A Sweep along one of the curves works without another step.
- [ ] A file that holds only curves opens, instead of "no bodies".

The other direction, writing 3D sketch curves to STEP and IGES, had no issue yet. It is NEW-05, and the two can share a test file.
