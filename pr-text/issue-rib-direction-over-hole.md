Title: Rib: a wall in a chosen direction fails over a small hole in its support, with Normal it builds

### What happened

A rib from a line over a plate to the next face builds with Direction set to Normal, also when a small hole lies under the line. The same wall with its direction given as a vector is refused:

> the rib direction does not reach a support across `l1`. Flip the direction or choose another one

The direction does reach the plate, and neither advice helps. The hole is 0.6 mm wide under a wall 2 mm wide and 20 mm long. Without the hole both choices build.

| Direction | Plate without a hole | Plate with a 0.6 mm hole under the line |
|---|---|---|
| Normal | builds | builds |
| Vector (0, 0, -1) | builds | refused with the message above |

Expected: both choices give the same wall, as they point the same way. If a wall in a chosen direction can't end over a hole on purpose, the message should name the hole.

### Steps to reproduce

1. Make a box 40 × 40 × 5 mm with a corner at the origin.
2. Cut a cylinder of radius 0.3 mm through it along Z at (20, 20). The place along the line does not matter: at (17.3, 20) it fails too.
3. Sketch on the XY plane at an offset of 15 mm: a line from (10, 20) to (30, 20).
4. Start Rib, pick the line, set Thickness 2 mm and leave Depth empty.
5. With Direction Normal the rib builds. With a vector of (0, 0, -1) it is refused.

### Version

0.77.0, Linux. Seen in a build of the branch for #36671 with the new option off. The code that ends the wall is the same on main at 689d6462bb, where it was compared but not run.
