Curvature Comb and Minimum Radius: take drawn and linked 3D sketch curves

### What are you trying to do

I draw a 3D spline for a rail, a tube or the edge of a surface. Before I build on it, I want to see whether its curvature runs evenly, and what its smallest radius is. A tube bender has a minimum radius, and a surface shows every bump of its edge line.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`inspect.curvature_comb`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L28) and [`inspect.minimum_radius`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L49) take sketch curves, body edges and faces.
- For sketch curves both look only in the list of flat curves ([lines 225](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L225) and [601](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_inspect.rs#L601)). 3D curves have ids such as `w1` and are kept in another list, so they are not found.
- Way around it today: build a surface or a tube on the curve and pick its edge.

### How you imagine it working

- Both tools take 3D lines, arcs, splines and linked 3D curves, alone or together with flat curves and edges.
- The teeth of a 3D curve point away from its centre of curvature, as they do on a body edge.
- Where two picked curves meet, the reply gives the angle and the curvature jump at that point. A designer sees at once whether the join is only tangent.
- While a 3D point is dragged, the comb follows, as it does in a flat sketch.

### How to check

| Curve | Curvature | Smallest radius |
|---|---:|---:|
| 3D arc ⌀20, in any position | 0.1 1/mm everywhere | 10.000 mm |
| helix on a cylinder ⌀20, pitch 20 mm | 0.09080 1/mm everywhere | 11.013 mm |
| 3D line | 0 | none, "straight" |

For the helix: radius = (10² + c²) / 10 with c = 20 / 2π.

- [ ] The three rows give these values.
- [ ] A line that runs tangent into the arc ⌀20: angle 0°, curvature jump 0.1 1/mm at the join.
- [ ] A 3D blend curve with G2 between the two: jump 0 at both ends within 0.0001 1/mm.
- [ ] One call with a flat curve and a 3D curve: both combs have the same scale.
- [ ] An unknown id is refused with a message that names it.
- [ ] Results for flat curves and edges don't change.

### Where the work goes

- **Kernel or shared maths:** nothing new expected. The comb for a body edge already works on a curve in space.
- **App:** find the 3D curve by its id and pass it to the same routine. This makes it a good first pull request.

### Related

#770 lists combs in its scope. #34065 and #34997 rebuild splines, where the comb shows whether the result is better. #29544 is about the handles of 3D splines.
