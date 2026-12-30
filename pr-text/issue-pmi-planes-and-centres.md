<!-- Title: PMI: put a 3D tolerance on a slot's middle plane or a sphere's centre -->

## What are you trying to do

On the 3D model a position or coaxiality tolerance can be put on the axis of one whole round hole or boss, by hand or from a STEP file (#36549). Other features have no axis but still a place: a slot has a middle plane, and a ball has a centre. A tolerance on those can't be put on the model yet, and one in a STEP file is listed as not read.

This is what #36549 names as later work, each with its own proposal, and what neither #36549 nor #36552 (several holes or faces as one target) covers.

## How you imagine it working

1. **Middle plane.** Pick one of two flat, parallel, facing walls of a slot or a rib. Position and symmetry then control the plane in the middle. If the exact geometry gives no single opposite wall, the pick is refused with the reason.
2. **Centre of a sphere.** Pick a ball's surface. A position with a spherical zone (S⌀) controls its centre.
3. **Helper geometry linked to the model.** Centre marks, centre lines and virtual intersections that follow an edit and are never part of the solid, its mass or its manufacturing output.

The saved form of #36549 can hold the first two as further values of `of`, beside `axis` and `surface`.

## Acceptance tests

- [ ] A position on either wall of a slot controls the same middle plane. A flatness on that wall stays on the surface.
- [ ] A wall with no opposite wall, or with two, is refused with the reason.
- [ ] A position on a ball controls its centre, and STEP export and import keep it.
- [ ] A linked virtual intersection follows an edit. Turning helpers off changes neither dimensions nor volume.
