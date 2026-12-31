Title: An assembly whose sketch has a helix or an isoparametric curve on a second placement of a part can't be pasted into another design

## What happens

A helix or an isoparametric curve on the second placement of a component keeps the name of the placed body, such as `Block (Asm:1/Part:2)`. When the assembly is pasted into another design, its bodies are compared by their own names, `Block`. So the curve's body counts as one from outside, and the paste is refused, although the part and both of its placements are inside the assembly.

The same curve on the first placement can be pasted. Include 3D Geometry of the same face can be pasted from both placements: its link has the body's own name.

## Steps

1. Make a component `Asm` in the root and, inside it, a component `Part` with a cylinder `Block`, radius 10 mm, height 40 mm, on the origin.
2. Copy the placement of `Part` and move the copy by (100, 0, 0).
3. Activate `Asm`, sketch on XY and add a helix with 3 turns on the wall of the copy, picked at (110, 0, 5). As a command: `sketch.helix {"face": [110, 0, 5], "body": "Block (Asm:1/Part:2)", "turns": 3}`.
4. Copy `Asm` and paste it into a new design.

## What is expected

The assembly is pasted, with the helix on the second placement of the pasted part.

## What happens instead

The paste is refused:

> Asm uses what isn't in it, so it can't be pasted into another design: Lines uses linked body Block (Asm:1/Part:2)

With `sketch.isoparametric_curve` in step 3 the result is the same. Paste New within the same design goes through, but with the notice "Lines retains external linked body Block (Asm:1/Part:2)": the copy's sketch still names the body of the original assembly.

## Where it shows

The check of linked sources in `crates/engine/src/cmd/component_clone.rs` ("retains external linked body") looks the stored name up among the copied bodies as it is. Edge, Face, Body, Vertex, Iso, Helix and Spun links share these lines, and Offset Curve (`FaceOffset`) has the same check; tried were a helix and an isoparametric curve. Draft Angle Curve (pull request 44805) shares them too and is refused in the same way.

Taking the placed name back to the copied body and its placement would have to be done twice: before this check, and where the links are rewritten to the copied bodies, so that the pasted curve ends up on the pasted placement.

Seen in 0.77.0, source at 41a229ce7d (branch of pull request 44805, on `main` at 838ec51f49), which adds only its own kind of link to these lines.
