An update on the list above, read on `main` at `0b976da3bc`. I didn't run anything for it.

| Item | State |
|---|---|
| #757 Extrude, Revolve, Sweep, Loft | all four commands are there and take open and closed curves. The issue is still open |
| #758, #760, #761, #762, #763, #764, #765, #766, #768, #769 | closed, with commands on `main` |
| #759 Patch | Tangent and Curvature per edge and points inside are there. Curves inside are missing |
| #767 Trim | done as far as listed. 3D curves as the cutting line are left, see #37083 |
| #771 Sweep options | rails, orientation, twist and scale are there |
| #770 Continuity Analysis | done for one body. Two separate bodies are left, see NEW-01 |

So the question has moved from "which tools are missing" to "do they work together". Three things decide that, in my view:

1. **See a seam before stitching.** Every tool sets a continuity, but between two bodies nobody can read what came out (NEW-01).
2. **Curvature on all sides.** Boundary Surface refuses Curvature on curves of both directions (NEW-03). That is the usual case for a hole in the middle of a surface.
3. **Change something early.** If a surface is replaced, each later step has to be picked again (NEW-04).

I sorted all open surface, 3D sketch and Forms issues along one path, from the first curve to the finished solid, in OVERVIEW. This list stays the place for the surface tools.
