# FreeCAD import: hidden links and the contents of a hidden part come in visible

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

In FreeCAD, a link is a placed copy of an object. A hidden link, a hidden array of links and the contents of a hidden part all become visible bodies in SolidCraft.

## Steps
1. Open [links.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/links.FCStd): a blue box, a shown copy, a hidden copy, a shown array of three, a hidden array of two, and a group with two copies.
2. Open [link_one_hidden.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/link_one_hidden.FCStd): a box with one shown and one hidden copy.
3. Open [hidden_part_solids.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/hidden_part_solids.FCStd): two shown solids and a hidden part with a body in it.

## Expected
What FreeCAD hides is hidden in SolidCraft, or left out.

## Actual

| File | FreeCAD shows | SolidCraft shows |
|---|---|---|
| links | 7 boxes | 10 boxes |
| link_one_hidden | 2 boxes | 3 boxes |
| hidden_part_solids | 2 solids | 3 solids |

![links](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/links.png)

The colours are right. With "Import with cadmpeg", hidden_part_solids is right (2 solids), but the two link files still show the hidden copies. No message mentions them.

## Cause (from the code and the files)
On the default way in, the file is first restated as STEP. There, each hidden copy is written as an `INVISIBILITY` entry that points to a `CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM`, which hides one placed copy and not the shared box.

- `invisible_items` (`crates/io/src/native_cad/convert/step_route.rs:29`) collects the number of that entry as if it were a solid. No solid has this number, so nothing is left out.
- The STEP reader resolves `STYLED_ITEM` and `OVER_RIDING_STYLED_ITEM` (`crates/kernel-solidcore/src/step_in/mod.rs:727` and `752`), but not this third kind.

So the visibility of one copy is lost. A STEP file from another program that hides one placed copy in this way would be read the same way; that was not tested.

## Done when
- [ ] The three files show the same number of solids as FreeCAD.
- [ ] A hidden copy never hides the shared original or the other copies.
- [ ] A hidden part hides everything in it, also nested parts and links.
- [ ] The same holds with "Import with cadmpeg".
- [ ] A STEP file with one hidden copy has a test.

## Related
- #26600 and PR #40279 are about shapes that the file marks hidden. The check with that PR is still running.
