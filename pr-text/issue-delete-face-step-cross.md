# Delete Face takes two crossing webs off a housing, but not once it was read from a STEP file

**Version:** 0.79.0

In a housing with a rounded bottom edge, two webs that cross can be deleted by their faces. The same body exported to STEP and read again refuses the same deletion.

## Steps

1. Solid > Box, 100 × 60 × 30 mm with a corner at the origin. Fillet the four upright edges with 8 mm.
2. Draft the eight side faces by 1°, neutral plane at the bottom, pull direction up. Fillet the bottom edge with 3 mm.
3. Shell with 2 mm and the top face open.
4. Draw a sketch on a plane at 12 mm with a line across at x = 50 mm and one along the housing at y = 30 mm. Make a Web of 1.5 mm from both, direction Normal. The body has 30,289.523 mm³.
5. Delete Face with the nine faces of the web: it goes, and the body has 28,040.714 mm³.
6. Undo, export the body to STEP and insert the file in a new design. The volume is the same, 30,289.523 mm³.
7. Delete Face with the same nine faces.

## Expected

The same as in step 5.

## What happens

> Delete Face: face 47 (a plane), borders face 19, a cylinder: healing this selection requires planar neighbours to close the gap. If a feature created the selected face, edit that feature in the timeline

## What differs

The round along the inside of the floor is cut in two by each web. In the body made here both pieces lie on one cylinder. In the file each has a cylinder of its own, with the same axis and radius but another origin on the axis. A smaller housing, 80 × 50 × 25 mm with a draft of 2° and a wall of 2.5 mm, does not show it: there the cross comes off after STEP too.
