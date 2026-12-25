Compare Bodies: show the distance between two surfaces as colours, with the largest value marked

### What are you trying to do

I rebuild a surface with fewer control points, convert a Form, or trace a scan. Then I want to see where the new surface is off, and by how much. One number for the maximum doesn't tell me whether it is one spot or the whole side.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`inspect.compare`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/compare.rs#L27) measures two bodies, also open surfaces. It returns the largest and the mean distance in both directions, the place of the largest one, and a list of regions.
- The option `color` paints **whole faces**, in one of two colours. On a surface with one large face the whole surface turns red.
- A point cloud can already be compared with a body point by point.

### How you imagine it working

1. Select two bodies and start **Compare Bodies**.
2. The first body is coloured by its distance to the second one. The colour key has a range that can be typed, like in Draft Analysis.
3. The largest value on each side is marked with a label, for example "+0.31 mm".
4. Distances have a sign: plus on the side the normal points to, minus on the other.
5. Two edges or 3D curves can be compared in the same way. The largest and mean distance are shown on the curve.
6. It is a view only. The design and its colours don't change. The existing `color` option stays.

```json
{"command": "inspect.compare", "params": {
  "a": "Rebuilt", "b": "Original", "map": {"range_mm": [-0.1, 0.1]}}}
```

### How to check

| A against B | Largest | Mean |
|---|---:|---:|
| flat sheet 40 × 30 mm, moved up by 0.3 mm | +0.300 mm | +0.300 mm |
| the same sheet, tilted from 0 at x = 0 to 0.4 mm at x = 40, measured from the tilted one to the plane of a larger flat sheet | +0.400 mm at x = 40 | +0.200 mm |
| cylinder ⌀20.2 against ⌀20, same axis and length | +0.100 mm | +0.100 mm |

- [ ] The table is right within 0.001 mm.
- [ ] Row 2: the colour at x = 20 is the one for 0.2 mm. The colours run evenly, without a step at a triangle edge.
- [ ] Swapping A and B changes the sign in rows 1 and 3, not the size.
- [ ] A part of A that has nothing opposite in B, within a distance that can be set, is grey and is listed as "not compared". It doesn't count in the mean.
- [ ] The marked largest value is the same as in the reply of the command.
- [ ] Switching the view off leaves the design unchanged, without an undo step.

### Where the work goes

- **App:** colours from the samples that the command takes already, the key, the label.
- **Kernel:** a closest point with a side for open surfaces, if the present sampling doesn't give the sign.

### Related

#39290 shows the value under the pointer for the other analyses and should cover this one too. Rebuild (#33297, #34063) and the Forms conversion (#23996) are the first users.
