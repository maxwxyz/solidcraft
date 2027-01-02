# Delete Face refuses a grid of webs that it takes off as a cross

**Version:** 0.79.0

Two webs that cross in an open box can be deleted by their faces. With a third web, so that a part of the floor lies between three webs and one wall, the same deletion is refused.

## Steps

1. Solid > Box, 80 × 50 × 25 mm. Shell it with 2.5 mm and the top face open. The body has 24,062.5 mm³.
2. Draw a sketch on a plane at 15 mm with a line across the box at x = 40 mm and one along it at y = 25 mm. Make a Web of 2 mm from both, direction Normal. The body has 27,012.5 mm³.
3. Delete Face with the nine faces of the web. The box is back, with 24,062.5 mm³.
4. Do the same with two lines across, at x = 30 mm and x = 50 mm, and the one along the box. The body has 28,087.5 mm³.
5. Delete Face with the fifteen faces of that web.

## Expected

The box is back, as in step 3: every face beside the web is flat, the floor is one plane and the walls are four.

## What happens

Delete Face is refused. It names a part of the floor and says that every face around it is deleted. That is not so: that part also borders two walls of the box, which were not picked.

> Delete Face: the flat face facing +Z (up) at (17.075, 4.383, 2.5) would be left with no edges, because every face around it is deleted and it is not. Add that face to the selection, keep a face next to it, or delete the whole body instead
