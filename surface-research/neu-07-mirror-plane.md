Patch, Boundary and Match: let an edge continue smoothly across a mirror plane

### What are you trying to do

Many visible parts are symmetric. I model one half, mirror it and stitch the two. The middle must not show a line. For that, my surface has to meet the mirror plane at a right angle all along the middle edge.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`surface.loft`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface.rs#L104) with flat sketch sections already leaves square to the plane of its first and last section, if their continuity is above Position.
- [`surface.patch`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface.rs#L56), [`surface.boundary`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_boundary.rs#L28) and [`surface.match`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_match.rs#L22) need a neighbouring face for that. At a mirror plane there is none.
- Way around it: extrude the middle edge to a small helper strip, square to the plane, use it as the neighbour and hide it afterwards.

### How you imagine it working

- In the list where each edge has Position, Tangent or Curvature, an edge without a neighbour that lies in a plane gets one more choice, **Mirror plane**. The plane is found from the edge. A straight edge lies in many planes, so there the plane is picked.
- The surface then leaves the edge square to that plane.
- That is enough for a smooth curvature too: a curve that crosses a mirror plane at a right angle has the same curvature on both sides. The mirrored half therefore joins with G2 without a second condition. Only G3 needs more.
- Other edges keep their own setting.

```json
{"command": "surface.boundary", "params": {
  "u": [{"body": "Side", "edges": [[14.142, 0, 14.142]], "continuity": "g1"},
        {"sketch": "Middle", "curves": ["l0"], "continuity": "mirror", "plane": "YZ"}]}}
```

The names of the values are a proposal.

### How to check

A cylinder surface with radius 20 mm around Y, 30 mm long, from 0° (x = 20) to 45° (x = 14.142, z = 14.142). A Boundary Surface goes from that edge to the straight line x = 0, z = 20 on the plane YZ. It has no curves in the other direction. The result is mirrored at YZ and stitched.

| Setting | Angle at the middle seam after mirroring |
|---|---:|
| without a helper strip, Position on both edges: a flat face | 45° |
| new, Tangent on the side and Mirror plane in the middle | 0° |

The flat face rises by 5.858 mm over 14.142 mm, that is 22.5° on each side.

- [ ] The table is right in `inspect.continuity`. For the new setting the angle is below 0.01° and the curvature jump below the default tolerance of 0.01 1/mm.
- [ ] The result with a helper strip and the result with the new setting lie within 0.001 mm of each other.
- [ ] Patch with a loop whose other edges also reach the mirror plane at a right angle: same check, same limits. If one of them reaches it at another angle, both conditions can't hold, and the message names that corner.
- [ ] An edge that doesn't lie in the picked plane is refused, and the message says how far it is off.
- [ ] Moving the edge in its sketch rebuilds the surface and keeps the right angle.
- [ ] Existing features without the new choice don't change.

### Where the work goes

- **Kernel:** a neighbour that consists of a plane normal instead of a face. The tangent condition is the same as for a flat neighbour.
- **App:** the choice, the plane, the check that the edge lies in it.

### Related

#759 is the general issue for Patch, #35148 and NEW-03 are about conditions in Boundary Surface. #32686 and PR #39555 bring the same symmetry to 3D sketches.
