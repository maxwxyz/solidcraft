3D curves, surfaces and Forms in one workflow: what works, what is in progress, what is missing

## Goal

One design should go from a curve in space to surfaces, to a solid, and back to the curve, without leaving the program and without rebuilding later steps by hand. Most of the commands exist by now. This issue sorts the open issues and pull requests along that path and adds the pieces that had no issue yet.

It covers what lies between the existing overviews and replaces none of them:

| Overview | Covers |
|---|---|
| #772 | the original list of surface tools |
| #40083 | options that the surface windows don't show yet |
| #36297 | shared rules for the surface commands |
| #7577, #446 | Forms, and the T-spline Surface |
| #25977, #10608 | constraints and dimensions in a 3D sketch |

Checked by reading `main` at `0b976da3bc`. Nothing was run for this overview.

## The path, step by step

| Step | On `main` today | In progress or open | New |
|---|---|---|---|
| 1. Draw in space | 3D line, arc, fit-point and control-point spline, blend curve up to G4, helix on a cylinder or cone | #19426, #17140, #11935, #24500, #29544, #29823, #38223, #20690 | |
| 2. Hold and measure curves | constraints along an axis and on a plane, distance, angle, radius, diameter, arc length, tangent | #25977 (PR #26013), #32686 (PR #39555), #32687, #32688, #32689, #32690, #33840 | |
| 3. Get curves from the model | include, project to one face, intersection, isoparametric curve, offset curve on a face | #34067, #36473, #34046, #34047, #35318, #37082 | NEW-02, NEW-10 |
| 4. Change and smooth curves | rebuild for 2D splines is in review; trim and extend for 3D lines and arcs | PR #34994, #34065, #34995, #34996, #34997, #25678, #7664 | NEW-06 |
| 5. Make surfaces | extrude, revolve, sweep, loft, boundary, patch, ruled, blend, offset, midsurface | #37110, #38415, PR #34436, PR #36096, #35148, #35149, #759, #34044, #35564, #38491, #14313 | NEW-03, NEW-07, NEW-09, NEW-11 |
| 6. Edit surfaces | trim, extend, untrim, stitch, unstitch, match, morph, fair, rebuild, edit face | #37083 (PR #37571), #34058, #36287 (PR #36298), PR #34892, #34063, #37423, PR #33044 | |
| 7. Shape freely | Forms, T-spline Surface, Convert to Freeform | #23996, #27963 (PR #36897, PR #38902), PR #40182 | |
| 8. Check | continuity within a body, combs, zebra, draft, curvature, thickness, compare | #39290, #39291, #770 | NEW-01, NEW-06, NEW-12 |
| 9. Close to a solid | stitch, thicken, boundary fill with closed tools | #39213 | |
| 10. Change it later | edit feature, replace sketch, repair link, feature folders | #37231, #37242, #27442 | NEW-04, NEW-08 |
| 11. Exchange | solids and open or closed shells in STEP and IGES | #35301, #34069, #39396 (PR #39846) | NEW-05 |

## New issues, by importance

1. NEW-01: measure the seam between two surface bodies before Stitch
2. NEW-02: one curve from two views, for whole outlines
3. NEW-03: Boundary Surface with Curvature on all four sides
4. NEW-04: replace the surface or sketch that later steps use
5. NEW-05: write 3D sketch curves to STEP and IGES
6. NEW-06: curvature comb and smallest radius for 3D sketch curves
7. NEW-07: surface edges that continue smoothly across a mirror plane
8. NEW-08: named edges and faces as the input of a feature
9. NEW-09: sweep that keeps its angle to a surface
10. NEW-10: a curve where a face reaches a given draft angle
11. NEW-11: offset a surface by a distance that changes along it
12. NEW-12: show the distance between two surfaces as colours

## What can start at the same time

- **No dependency:** NEW-01, NEW-05, NEW-06, NEW-10, NEW-12.
- **After a decision on how picks are saved:** NEW-08, then NEW-04 can reuse it for lists of edges and faces.
- **Kernel first, then a small change in the command:** NEW-03, NEW-07, NEW-09, NEW-11.
- **Together:** NEW-05 writes the curves that #35301 reads. One test file can serve both.

## Shared rules for all of these

- No new workspace and no new title-bar item. Each piece is an option of an existing tool, or a command in the group where its neighbours are.
- The same pick fields, continuity names and preview as the tools that exist. #36297 has the rules.
- A result that is fitted says how far it is off. A result that is exact stays exact.
- New options keep today's result when they are left out, so saved designs don't change.
- Everything works the same from the window, a script and an agent.

## How to know it is done

One example design runs the whole path without a manual repair:

- [ ] Draw a side view and a top view of one edge line and get one curve from them.
- [ ] Build three surfaces on it, with Tangent on one seam and Curvature on another.
- [ ] Read gap, angle and curvature difference of both seams before Stitch.
- [ ] Stitch, thicken by 2 mm, and get one closed solid.
- [ ] Move one point of the top view. Every later step rebuilds without a new pick.
- [ ] Replace one of the surfaces by another. The steps after it rebuild, or name the exact pick they need.
- [ ] Save, reopen, export to STEP. The surfaces and the edge line are in the file.
