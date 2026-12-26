The first reply here left open which angles already have a turning handle. I looked it up in the code of `main` (`bbf3c1b300`):

| Angle | Today |
|---|---|
| Revolve, both sides | Grip on an arc (`canvas.rs:4462`) |
| Plane at Angle, from an edge or axis | Grip on an arc (`canvas.rs:4729`) |
| Move/Copy, Rotate Member | Ring with a grip (`canvas.rs:1048`) |
| Section Analysis | Two rings |
| Extrude taper | A point on a straight dashed line. It looks like a second length (`canvas.rs:4364`) |
| Sweep twist | No handle |
| Draft, Parting Draft | A box for the number, nothing to turn |
| Chamfer angle | No handle |
| Circular Pattern, Surface Revolve, Fold | A box for the number, nothing to turn |
| Flange angle, Jog angle, Tangent Plane | No handle |

So the arc you ask for exists. It is missing in the tools of the last five rows. The straight taper handle is the only one that really mixes up length and angle. #34589 replaces it by the shared turn handle.

The missing ones are planned here: Draft, Parting Draft and Tangent Plane in #20225, Chamfer in new-fillet-chamfer-values.md, Sweep in new-sweep-pipe-thread.md, Circular Pattern in new-pattern-angle-count.md, Surface Revolve in new-surface-distances.md, Fold, Flange and Jog in new-sheet-metal-handles.md.

All of them would use the same grip on an arc, in 5° steps, and free with Ctrl/Cmd or Alt. That is what Revolve does today.
