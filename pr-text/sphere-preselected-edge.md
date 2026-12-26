<!-- Branch: claude/sphere-preselected-edge -->
<!-- Title: Box, Sphere, Torus and Wedge go to an edge selected before the tool starts -->

## Change

Box, Sphere, Torus and Wedge have a Point field that says where the new body goes. With the tool open, a click on an edge fills the field and moves the body there. With the edge selected first and the tool started after, the field showed the edge, but X, Y and Z stayed at 0 and the body was made at the origin.

Now an edge selected first places the body as a click on it does: a round edge at the centre of its circle, a straight one at its middle.

The tool read its starting place from a selected face, corner or sketch point only. An edge in the Point field now goes through the function a click uses (`primitive_placement::picked`). When several things are selected, the one the field shows decides.

Fixes #40243. Part of #39319. Builds on #40135, which makes a click on a round edge its centre, and through it on #39692 and #39683.

Changes a default: no
