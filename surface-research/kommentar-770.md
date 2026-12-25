The scope of this issue is on `main`, as far as I can read at `0b976da3bc` (not run):

- [`inspect.continuity`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_analysis.rs#L123) reports gap, angle and curvature jump per edge, and two further orders. It colours the seams.
- [`inspect.curvature_comb`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L28) takes edges and faces, for faces along their isoparametric curves.
- [`inspect.isocurve`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L56) shows the lines of a face, with a count.

Two cases are outside the scope written here and are still missing. They have their own issues now:

- the seam between **two separate surface bodies**, before Stitch: NEW-01
- combs and smallest radius on **3D sketch curves**: NEW-06

If the three completion gates pass (box edge 90°, fillet edge below 0.01°, line into arc 1/r), this one could be closed.
