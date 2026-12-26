I went through all 3D tools and noted for each value of their windows whether it has a handle, needs one or does not need one. The list is in main-issue.md. It does not describe a new handle system. It only collects what each tool needs, so that the later steps here can use it.

In short: 96 tools have at least one value that suits a handle. 14 are complete, 26 have some, 56 have none. Read in the code of `main` at `bbf3c1b300`. The tools of the new issues are also checked in the web app 0.73.0.

**Which case belongs to which list**

| Cases here | Details per field |
|---|---|
| 1, 2, 29 (Lip) | new-plastic-handles.md |
| 3 | new-hole-sizes.md |
| 4 | #41195 |
| 5, 21 (Shell), 29 (Dome, Bounding Solid) | new-shell-dome-emboss.md |
| 17 to 19, 84 | new-extrude-remaining.md, only what #34589 does not cover |
| 20 | new-fillet-chamfer-values.md |
| 24, 76, 77 | new-pattern-angle-count.md |
| 27 | new-sheet-metal-handles.md |
| 28 | new-surface-distances.md |
| 29 (Pipe), 74, 81 (Thread), 82 | new-sweep-pipe-thread.md |
| 68 (gap of Trim/Extend) | new-weldment-handles.md |
| 78 | new-scale-handles.md |

**Tools with a useful value that no case names**

- Often used: Gusset, Mounting Plate, Weld, Surface Fillet, Tangent Plane, Point Along Path, Corner Join, Capture Position, Insert Fastener.
- Less often: End Cap, Parting Draft, Surface Chamfer, Blend Surface, T-spline Surface (its start size), Create Form, Form Pipe, Perforate, Press-in Hardware, Finger Joint, Tab and Slot, Living Hinge, Insert Pulley, Socket Reach.

I do not suggest adding rows to the 85 cases. The list there is a frozen baseline.

**Three questions**

1. #36696 (Rib, Web) and #41203 (base shapes) add straight arrows with the code of today. May other tools do the same for straight arrows and turn handles until the shared presenter from #34576 is in? Each change would only name the place, the direction and the field, so it can be moved over easily.
2. The table says "Keep count discrete" but there is no mark for a quantity. Is a stepped arrow at the last copy fine, or should the number itself be clicked?
3. Today pulling the arrow of a field with a formula replaces the formula by a number. In the web app 0.73.0, `a+2` in Distance of Extrude became `18.00 mm`. The rule here is "Never overwrite the formula by dragging". May that go into the shared arrow function early, in one small pull request?
