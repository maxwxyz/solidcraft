Title: Rib: a symmetric wall rises half its thickness past its line when the line touches a side face

### What happened

A symmetric rib across its sketch (Direction: Normal, Symmetric on, no Depth) should get no wall on a side that meets no part. The guide says so: "A side that meets no part gets no rib."

If the line starts exactly on a side face of the part, the wall still rises on the free side, by half its thickness. A gap of 0.5 mm between the line and that face makes the wall right.

| Line starts at | Top of the wall, expected | Top of the wall, got | Volume, expected | Volume, got |
|---|---|---|---|---|
| x = 5, on the face of the post | z = 15 | z = 17 | 1600 mm³ | 1920 mm³ |
| x = 5.5, clear of the post | z = 15 | z = 15 | 1580 mm³ | 1580 mm³ |
| x = 5, no post | z = 15 | z = 15 | 1600 mm³ | 1600 mm³ |

Expected volume: length × 4 mm × 10 mm, from the plate at z = 5 to the line at z = 15.

### Steps to reproduce

1. Make a box 60 × 40 × 5 mm with a corner at the origin.
2. Join a post to it: a box 5 × 40 × 25 mm with its corner at (0, 0, 5).
3. Sketch on the XY plane at an offset of 15 mm: a line from (5, 20) to (45, 20).
4. Start Rib, pick the line and set Thickness 4 mm, Direction Normal, Symmetric on and Operation New Body. Leave Depth empty.
5. The new body reaches from z = 5 to z = 17 instead of z = 15.

### Version

0.77.0, Linux. Seen in a build of the branch for #36671 with the new option off. The code that sets the height of the wall is the same on main at 689d6462bb, where it was compared but not run.
