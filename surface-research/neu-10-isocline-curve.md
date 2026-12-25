3D sketch: a linked curve where a face reaches a given draft angle

### What are you trying to do

I design a moulded part. The parting line runs where the wall changes from "opens upwards" to "opens downwards", so where the draft angle is 0°. For a textured face I need the line where the draft falls below 3°. I want this line as a curve, so I can split the face there or start a parting surface from it.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`inspect.draft`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_analysis.rs#L40) colours the faces by draft angle. The border between two colours is this line, but it can't be used for modelling.
- [`solid.parting_draft`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/parting_draft.rs#L19) needs a plane as the parting. `inspect.silhouette` returns a picture mask for a view, not a curve. No command was found that gives the line itself.
- A curve through hand-picked points can stand in, but it doesn't follow when the shape changes.

### How you imagine it working

One more entry next to Isoparametric Curve and Intersection Curve in a 3D sketch, **Draft Angle Curve**:

1. Pick faces of one body.
2. Pick the pull direction, with the same field as in Draft Analysis.
3. Type the angle. 0° is the default.
4. The result is a set of linked 3D curves. They follow the body.
5. Split Face and Trim take these curves like other 3D curves (#37083).

A face that has the angle everywhere, such as a flat wall or a cone, has no single line. It is listed as "has this angle everywhere". A face that never reaches it is listed as "doesn't reach this angle". If no curve is left, the sketch stays as it was.

```json
{"command": "sketch.draft_curve", "params": {
  "faces": [[10, 0, 0]], "body": "Ball", "pull": [0, 0, 1], "angle": 30}}
```

### How to check

The draft angle is the angle between the face and the pull direction. Pull is +Z.

| Body | Angle | Result |
|---|---:|---|
| ball ⌀20 at the origin | 0° | circle at z = 0, 62.832 mm long |
| the same | 30° | circle at z = 5 mm, radius 8.660 mm, 54.414 mm long |
| lying cylinder ⌀20, 40 mm long along X | 0° | two lines at z = 0, y = ±10 mm, 40 mm each |
| the same | 30° | two lines at z = 5 mm, y = ±8.660 mm, 40 mm each |
| cone with its axis along Z and walls at 30° to the axis | 30° | no curve, "has this angle everywhere" |

- [ ] The rows give these values within 0.001 mm.
- [ ] The curve lies on the face within 0.001 mm, and the angle along it is right within 0.01°.
- [ ] The curve matches the border that Draft Analysis shows for the same angle and direction.
- [ ] Two faces that meet tangent: the curve continues over the edge without a gap.
- [ ] Changing the ball to ⌀30 moves the 30° circle to z = 7.5 mm.
- [ ] −30° gives the circle at z = −5 mm.

### Where the work goes

- **Kernel:** trace the line on a face where the normal has a fixed angle to a direction. Planes, cylinders, cones and spheres have exact answers. For spline faces it is a fitted curve with a stated deviation.
- **App:** the command, the link and the messages.

### Related

#34067 and #36473 extend the curves that come from faces. #37083 lets Trim use 3D curves. #31177 asked for a parting surface from a pull direction and is closed.
