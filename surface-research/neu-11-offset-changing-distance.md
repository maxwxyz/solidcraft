Offset Surface: a distance that changes along the surface

### What are you trying to do

A cover should have 2 mm clearance at one end and 5 mm at the other. Or a wall should grow evenly from thin to thick. I need an offset of the whole surface with a distance that runs smoothly from one value to the other.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`surface.offset`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface.rs#L110) has one distance for all faces.
- #34044 asks for one distance **per face**, and #35564 for the join between them. That gives steps from face to face, or one value per face. It doesn't give a distance that changes within a face.
- Way around it: a loft between two offset edges. It only meets the surface at its ends, and the clearance between them isn't controlled.

### How you imagine it working

**Distance** in Offset Surface gets the choice **Constant** or **Changing**. For Changing:

1. Pick a direction, or an edge that the change follows.
2. Enter the distance at the start and at the end. More values in between are optional.
3. Between two values the distance changes evenly. With more than two values it can also run smoothly.
4. Each point moves along the normal of the surface, by the distance that belongs to its position.
5. The view shows the values at their places, like a fillet with a variable radius.

```json
{"command": "surface.offset", "params": {
  "faces": [[10, 0, 15]],
  "distance": {"along": [0, 0, 1], "at": [[0, 2], [1, 5]]}}}
```

`at` lists the position from 0 to 1 and the distance there.

### How to check

| Surface | Distance | Result |
|---|---|---|
| flat, 40 × 20 mm | 2 mm at x = 0 to 4 mm at x = 40 | tilted flat face, 800.999 mm² |
| cylinder ⌀20, 30 mm high | 2 mm at the bottom to 5 mm at the top | cone, ⌀24 to ⌀30, 2,557.382 mm² |
| the same cylinder | 2 mm at both ends | cylinder ⌀24, 2,261.947 mm², same as the constant offset |

First row: 40 · 20 · √(1 + 0.05²). Second row: π · (12 + 15) · √(30² + 3²).

- [ ] The three rows give these areas within 0.001 mm².
- [ ] On a spline face, the distance measured along the normal at 100 points matches the wanted one within the stated tolerance.
- [ ] Two faces that meet tangent stay joined, and the seam reports its angle. A changing distance tilts the surface, so the seam has to be measured, not assumed.
- [ ] A distance that would fold the surface over is refused with the place.
- [ ] Values can be expressions with parameters.
- [ ] Offsets with one distance don't change.

### Where the work goes

- **Kernel:** a fitted surface with a certified distance, and the exact cases for planes, cylinders and cones where the result is again such a face.
- **App:** the choice, the list of values, the labels in the view.

### Related

#34044 and #35564 should come first, since they decide how `distance` takes more than one value. #32919 is about the size of fitted offsets.
