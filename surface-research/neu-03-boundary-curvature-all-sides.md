Boundary Surface: Curvature on curves of both directions, so a patch can fit smoothly on all four sides

### What are you trying to do

I have a gap in the middle of a surface and close it with four edges. On all four sides I want the new face to continue the curvature of its neighbour, not only the tangent. Otherwise reflections show a corner at every seam.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`surface.boundary`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_boundary.rs#L28) takes curves in two directions, and Position, Tangent or Curvature on body edges.
- Tangent works on curves of both directions. Curvature does not. It is refused with "curvature (G2) continuity on curves of both directions; use Tangent there" ([line 222](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/kernel-solidcore/src/boundary_network.rs#L222)).
- The kernel notes describe the same limit: "G2 on curves of both directions is not supported yet".
- `surface.patch` takes G2 on every edge of a loop, but no curves inside that guide the shape.

### How you imagine it working

- The continuity choice per edge stays as it is. Curvature is accepted on all four sides.
- The curves inside the network still lie on the result.
- If two neighbours contradict each other at a corner, the message names the corner and the two edges, and says by how much. The rest of the preview stays visible.
- The result reports gap, angle and curvature difference for each side, in the same form as Continuity Analysis.

### How to check

Take the surface z = 0.01 · x² + 0.01 · y² over 60 × 60 mm, built exactly as a B-spline surface of degree 2 × 2. Cut it into 3 × 3 fields of 20 mm and remove the middle one. Fill the hole with Curvature on all four edges.

- [ ] All four seams reach G2 in `inspect.continuity` with its default tolerances: gap up to 0.001 mm, angle up to 1°, curvature jump up to 0.01 1/mm. The aim is an angle under 0.01°.
- [ ] The neighbour's curvature across the seam at (10, 0) is 0.02 / 1.04^1.5 = 0.01886 1/mm. The new face has the same value there within 0.0001 1/mm.
- [ ] The area of the fill is within 0.1% of 405.285 mm², the area of the removed field.
- [ ] A flat sheet instead of the curved one: area 400 mm², all values 0.
- [ ] One curve through the middle in each direction: the result still contains both curves within 0.001 mm.
- [ ] One neighbour tilted by 2°, so that a corner has no common tangent plane: refused, and the message names the corner.
- [ ] A network with Curvature in one direction only gives the same result as before.

### Where the work goes

- **Kernel:** the second derivative across the boundary for both directions, and a rule for the twist in the corners. Today's blend at the corners covers the first derivative.
- **App:** accept the choice, show the values per side.

### Related

#34061 and #35148 cover closed curves in a network, #35149 curves that are closed in both directions. #759 covers Patch. The shared measurement is discussed in #36297.
