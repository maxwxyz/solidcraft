Title: A helix or an isoparametric curve can move to another face when the body changes size

## What happens

A linked 3D curve on a face keeps the point where the face was picked, not which face it was. When the body changes, the face nearest to that point is taken. If the change is large, that is another face:

- A helix is lost: the sketch says that its link no longer exists, and the old helix stays at the old size.
- An isoparametric curve jumps to the other face without a word.

Include 3D Geometry of the same face, picked at the same point, keeps to it: its link has the face's name beside the point.

## Steps

1. Add a parameter `r` = 10 mm.
2. Make a cylinder along X from the origin, 40 mm long, with the radius `r`.
3. Sketch on XY. Make a helix on the wall, picked at (20, 0, 10), with 3 turns. In a second sketch make an isoparametric curve on the wall, picked at the same point, direction u.
4. Change `r` to 40 mm. The picked point is now 30 mm from the wall and 20 mm from each flat end.

The same as commands: `sketch.helix {"face": [20, 0, 10], "turns": 3}`, `sketch.isoparametric_curve {"face": [20, 0, 10], "direction": "u"}`, `parameters.change {"name": "r", "expression": "40 mm"}`.

## What is expected

Both curves are on the wall of the larger cylinder, 40 mm from its axis.

## What happens instead

- Helix: its link is marked lost and the curve stays 10 mm from the axis.
- Isoparametric curve: its link is not lost, but its stored point has moved to (40, 0, 10), which is on the flat end.

## Where it shows

The face is looked up in `crates/doc/src/project.rs` with `nearest_face` of the stored point. `Link::face_name` is there for `LinkSource::Face` only. Draft Angle Curve (pull request 44805) has the same rule and loses its link in the same way. A name for each face, looked up first, with the point only to find it again, would serve all three.

Seen in 0.77.0, source at 41a229ce7d (branch of pull request 44805, on `main` at 838ec51f49), which does not touch the lookup of the helix and of the isoparametric curve.
