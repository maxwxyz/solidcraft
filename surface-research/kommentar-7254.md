This thread says that the request is only recorded, because kernel work was paused. Much of it has been built since. State at `0b976da3bc`, read and not run:

| Need | On `main` | Still open |
|---|---|---|
| 1. Exact interpolation of points | splines through given points in 2D and 3D, lofts through exact sections | light surfaces from dense points: #35142, PR #34994 |
| 2. Sweeps that don't twist | the default frame turns as little as possible, one or two guide rails can control it | a profile that stays square to a surface: NEW-09 |
| 3. Move control points of a finished surface | [`surface.edit_face`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/edit_face.rs#L36) keeps the moves in the timeline and applies them again after changes | inserting knots as a step of its own, mentioned in #40083. Trimmed faces are refused |
| 4. G2 and G3 to a neighbour | Match and Loft up to G3, Blend up to G3, Patch up to G4 per edge | Boundary Surface with Curvature on all sides: NEW-03. Measuring before Stitch: NEW-01 |

@ the author of this issue: a wing-to-fuselage fairing would be a very good test for all four at once. If you can share one with made-up dimensions, it would show where the chain still breaks. The most useful parts are two profiles, the two bodies and the wanted continuity on each side.
