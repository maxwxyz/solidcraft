Title: Rib: along Normal a wall runs through a small hole to the body behind, depending on where the hole is

### What happened

A rib with Direction set to Normal and Depth left empty grows until it meets a body. If a small hole lies under the line and a second body lies behind the plate, the whole wall runs through the plate to that second body. It becomes 25 mm longer and joins the two bodies. This happens only when the hole is at certain places along the line. Moved by a few millimetres, the same hole changes nothing.

The hole is 0.6 mm wide under a wall 2 mm wide and 20 mm long.

| Hole at | Result |
|---|---|
| x = 17.3 | the wall ends on the plate, two bodies: 8398.869 mm³ and 8000 mm³ |
| x = 20 | the wall runs down to the lower plate, one body of 16800 mm³ |

Expected: the wall ends on the plate in both cases, as the plate lies under nearly all of it.

### Steps to reproduce

1. Make a box 40 × 40 × 5 mm with a corner at the origin.
2. Cut a cylinder of radius 0.3 mm through it along Z at (20, 20).
3. Make a second box 40 × 40 × 5 mm as a new body with a corner at (0, 0, -15).
4. Sketch on the XY plane at an offset of 15 mm: a line from (10, 20) to (30, 20).
5. Start Rib, pick the line, set Direction to Normal and Thickness to 2 mm and leave Depth empty.
6. The wall reaches the lower box. With the cylinder at (17.3, 20) instead it ends on the upper one.

### Likely cause

The extent along the normal comes from rays at evenly spaced points of the line, and the farthest first contact counts (`rib_tool_normal` in `crates/doc/src/eval_more.rs`). A ray through the hole reaches the lower body.

### Version

0.77.0, command line build from main of 30 December 2026, Linux. The same with the changes for #44749 and #44750.
