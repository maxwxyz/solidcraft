# FreeCAD import: drawn lines and loose edges disappear without a message

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

An object made only of lines, such as a Draft line, a 2D symbol or an outline, is not imported. Nothing tells the user. At the same time, normal parts with sketches show a message about curves that are not missing at all.

## Steps
1. Open [loose_edges.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-loose-edges-silent/loose_edges.FCStd): a table top, and an outline made of a line and a circle.
2. Open [draft_block.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-loose-edges-silent/draft_block.FCStd): a table and a 2D symbol of loose edges, used twice.
3. Open [pd_fuse.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_fuse.FCStd), which has no loose curves, and read the messages.

## Expected
The lines come in as sketch curves. If that is not possible, a message says which objects are missing. A file that lost nothing shows no such message.

## Actual

![loose_edges](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-loose-edges-silent/loose_edges.png)

- **loose_edges:** only the table top comes in. The one message about the outline is "Outline: FreeCAD feature (stored) is not rebuilt yet". That is about the history. It does not say that the outline is missing.
- **draft_block:** only the table comes in. The symbol is missing in both places. Again there is only a history message, "Chair symbol: FreeCAD feature (stored) is not rebuilt yet".
- **pd_fuse:** nothing is missing, but the message says "16 free curve(s) not imported". These are the curves of the sketches, which did come in as sketches.

## Cause (from the code and the files)
The STEP text made from the file holds loose edges as `EDGE_BASED_WIREFRAME_MODEL` (9 of them in draft_block). The STEP reader has no code for this kind of entry. The message about free curves counts only curves in `GEOMETRIC_SET` and `GEOMETRIC_CURVE_SET` (`crates/kernel-solidcore/src/step_in/free_curves.rs:67`), so loose edges are passed over. The curves of the imported sketches are in such sets, so they are counted by mistake.

## Done when
- [ ] The outline and the symbol come in as curves, or a message names each object that was left out.
- [ ] pd_fuse opens without the message about free curves.
- [ ] A STEP file with an `EDGE_BASED_WIREFRAME_MODEL` gets the same message, not silence.

## Related
- #45393: loose edges with a line colour make the whole file fail to open. This report is about files that do open.
