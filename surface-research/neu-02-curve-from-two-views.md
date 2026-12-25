3D sketch: get one curve from a top view and a side view, also when they have several segments

### What are you trying to do

I know what an edge line looks like from above and from the side. I draw both views as normal sketches and want the curve in space that matches both. This is how the rim of a housing, the edge line of a body panel or the sheer line of a boat is usually defined.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`sketch.intersection_curve`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/sketch_project.rs#L64) can already do the basic case. Each side takes **one** sketch curve, which stands for its extrusion along the normal of its sketch. The result is a linked 3D curve that follows changes.
- If a view has several segments, the step has to be repeated for every pair that meets, and the result is a set of separate curves.
- The command calls this "where they meet", and nothing says that it gives a curve from two views. Someone who looks for it won't find it.

### How you imagine it working

Extend **Intersection Curve**. No new tool:

1. For each side, pick a chain of curves or a whole sketch, as well as the single curve of today.
2. Optional: a direction per side. Default is the normal of its sketch, as today.
3. The preview shows the result as one chain. Where the two views allow several solutions, for example two closed outlines, all pieces are shown and can be picked.
4. Where one view is longer than the other, the curve ends where both exist. The message says which view was cut and where.
5. The result is a linked chain. Move a point in either view and it follows.

```json
{"command": "sketch.intersection_curve", "params": {
  "a": {"sketch": "Top", "curves": ["l0", "a1"]},
  "b": {"sketch": "Side", "curves": ["l0"], "direction": [0, 1, 0]}}}
```

### How to check

Top view on XY: a line from (0,0) to (40,0), then a tangent arc with radius 20 mm around (40,20) to (60,20). Side view on XZ: a straight line from (0,0) to (60,30), so z = x / 2.

- [ ] The result is one chain from (0, 0, 0) to (60, 20, 30).
- [ ] The length is 78.017 mm: 40 · √1.25 = 44.721 mm over the line, and 33.296 mm over the arc.
- [ ] The two pieces meet at (40, 0, 20) with an angle of 0°.
- [ ] Side view only up to x = 50: the curve ends at (50, 2.679, 25), and the message names the side view as the shorter one.
- [ ] Two circles ⌀20 around the origin, on XY and on XZ: two closed ellipses with half axes 10 and 14.142 mm, each 76.404 mm long. Both are shown, none is dropped.
- [ ] Change the slope of the side view: the curve follows, and a Sweep along it rebuilds without a new pick.
- [ ] A script with one curve per side, as today, gives the same result as before.

### Where the work goes

- **App:** chains and whole sketches as input, the direction, the message and the search terms.
- **Kernel:** intersect the two extruded chains and join the pieces into one ordered chain. The intersection of two extruded curves exists already.

### Related

#36473 asks for whole sketches as the source for projection. The pick should work the same way in both tools. #34067 adds 3D curves as the source for projection.
