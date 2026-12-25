One case that belongs to the same work, but isn't in the follow-ups #34995, #34996 and #34997: **several curves into one**.

Traced, imported and projected edges often arrive as a chain of short pieces. Each piece can be thinned with Rebuild Spline, but a surface built on the chain still gets one face per piece, with a seam at each join.

Proposal, once PR #34994 is in:

- `sketch.spline.rebuild` takes a chain of curves that meet end to end, as well as a single curve.
- The result is one spline within the tolerance. The two outer ends and their directions stay.
- A real corner isn't smoothed away. Above an angle that can be set, 1° by default, the chain is refused, and the message names the corner.
- The original curves become construction curves, or are replaced. That choice is the same as for a single curve.

A check: a line of 30 mm, then a tangent arc with radius 10 mm over 90°. Together 30 + 15.708 = 45.708 mm.

- [ ] Tolerance 0.01 mm: one spline, and its certified distance to the chain is at most 0.01 mm.
- [ ] Its curvature has no jump. The chain itself jumps by 0.1 1/mm at the join.
- [ ] An extrusion of the spline has one face, that of the chain has two.
- [ ] A line and an arc that meet at 5° are refused.

If you'd rather keep #34994 as it is, I can open this as its own issue.
