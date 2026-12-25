State on `main` at `0b976da3bc`, read and not run. [`surface.patch`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface.rs#L56) now takes:

- G0 to G4 for the whole loop or per edge
- up to 64 points that the patch passes through
- a fullness value, `crown`

From the scope above, one part is left: **curves inside the patch**. Points can stand in for them, but the surface can wander between two points, and the points don't follow when the curve changes.

Proposal for this last part:

- `curves`: sketch curves or 3D sketch curves inside the loop. The patch contains them within the tolerance.
- A curve may end on the loop or inside. If it ends on an edge with Tangent or Curvature, it has to leave the neighbour in the same way. If not, the message names the curve and the angle. Boundary Surface has the same rule for its crossing curves.
- The reply gives the largest distance between each curve and the surface.

A check with known numbers: a loop of four straight edges, 40 × 40 mm at z = 0, all G0. One curve inside, the arc from (−20, 0, 0) over (0, 0, 5) to (20, 0, 0). Its radius is (20² + 5²) / (2 · 5) = 42.5 mm.

- [ ] The patch contains the arc within 0.001 mm, measured at 100 points, also between the control points.
- [ ] The height at (0, 0) is 5.000 mm, and at (10, 0) it is √(42.5² − 10²) − 37.5 = 3.807 mm.
- [ ] The four edges stay straight.
- [ ] Changing the arc to 6 mm height rebuilds the patch.

The arc ends on two of the edges. With G1 to a flat neighbour there, the patch has to be refused, because the arc leaves it at 28.07°.

Two related issues: a condition for edges on a mirror plane is NEW-07, and #38491 describes a fill that wrinkles without a message.
