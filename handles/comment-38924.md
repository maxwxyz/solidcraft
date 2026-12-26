For the wish that the size should apply to every tool: the arrows are only one kind of handle. The others have their own fixed sizes. From the code of `main` (`bbf3c1b300`), in points:

| Handle | Used in | Area that takes the pointer |
|---|---|---|
| Head of an arrow | Extrude, Fillet, Chamfer, Shell, Hole depth, patterns | 20 × 20 |
| Line of an arrow | the same | 6 to each side |
| Grip on an arc | Revolve, Plane at Angle, Move, Rotate Member | 20 × 20 |
| Point on a path | Plane Along Path | 20 × 20 |
| Taper | Extrude | 16 × 16 |
| Radius of a spline fillet | Fillet | 16 × 16 |
| Move/Copy arrows, rings and centre | Move/Copy, Transform Face, Forms | 9 around the drawn line |
| Position marker | base shapes, Emboss, plastic tools | 18 around the marker |

(`canvas.rs:2751`, `2828`, `3873`, `4380`, `4900`, `5026`, `gizmo.rs:129`, `place_gizmo.rs:296`)

Two things follow:

- A larger area can come without larger arrows. For a mouse 24 × 24 is a common lower limit, it is also the minimum in the [web accessibility rules](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html). The taper handle and the spline grips are the smallest and gain the most.
- It is best done once in the shared handles of #34576 instead of at eight places. More tools will get handles (main-issue.md), and Hole or Snap Fit will show four or five close together. So the areas must not overlap: the grip under the pointer should win, not the one that was drawn last.
