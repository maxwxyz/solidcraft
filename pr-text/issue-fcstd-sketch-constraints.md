# FreeCAD import: a sketch dimension to a model edge loses its link, and the message does not say which constraints were lost

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

FreeCAD sketches can be tied to edges of the model. After the import, such a dimension is still shown, but it no longer follows the edge. When the part is changed later, the geometry ends up in the wrong place. The message only gives a number, such as "Cut: 7 of its 8 constraints came over".

## Steps
1. Open [sk_external.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_external.FCStd): a plate 40 mm long, with a slot whose sketch holds it 2 mm from the right edge of the plate.
2. Change the length of the plate (parameter d2) from 40 to 50 mm.
3. Do the same in FreeCAD.

## Expected
The slot stays 2 mm from the edge. If the link cannot be kept, a message says which dimension lost it.

## Actual

![After the change to 50 mm](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_external_wide.png)

In FreeCAD, the slot moves with the edge (x = 40 to 48 mm). In SolidCraft it stays where it was (x = 30 to 38 mm), 12 mm from the edge.

The 2 mm dimension did come over, but it now goes to a free point at the old place of the edge. It counts as one of the 7 that came over, so the message points to the wrong problem.

What was lost in the other examples:

| File | Message | What really happened |
|---|---|---|
| sk_external | "7 of its 8" | "parallel to the plate edge" was lost. The 2 mm dimension lost its link to the edge, which the message does not say |
| [sk_kinds](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_kinds.FCStd) | "16 of its 17" | "Block" on a circle was lost |
| [sk_equivalent](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_equivalent.FCStd) | none | the reference dimension "HeightRef" was lost |
| [sk_redundant](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_redundant.FCStd) | "8 of its 10" | two constraints that only repeat others were left out. This does no harm, and FreeCAD itself reports them as redundant |
| [sk_plain](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-sketch-constraints/sk_plain.FCStd) | none | nothing was lost |

So the same message covers a harmless case (sk_redundant) and a harmful one (sk_external).

## Cause (from the code, `crates/io/src/native_cad/design.rs`)
- Line 1031 has only two numbers for its message. `build_sketch` counts what it kept and does not record which ones were left out.
- `try_add` knows the reason: the sketch cannot be solved, the constraint adds nothing new, or a point would move. It returns the same empty answer for all of them.
- A reference dimension is skipped before it is counted (line 1355).
- "Block" on a circle has no match in `candidates`, so it is dropped.
- The edge outside the sketch becomes an ordinary free point.

## Done when
- [ ] In sk_external, the slot follows the edge after the length is changed, or a message names the 2 mm dimension and says that its link was lost.
- [ ] The message names each lost constraint by its kind, its name in FreeCAD if it has one, and a reason in plain words.
- [ ] Constraints that only repeat others are listed separately, as harmless.
- [ ] Reference dimensions come in as reference dimensions, or are named in the message.
- [ ] "Block" on a circle keeps its centre and radius fixed.

## Related
- #45396 lists "which constraints of a sketch are left out" as a case to be checked.
