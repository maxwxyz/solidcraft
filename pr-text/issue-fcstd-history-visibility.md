# FreeCAD import: the history rebuild does not know what is hidden

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

When a FreeCAD file comes in with its editable steps, SolidCraft does not look at which objects are hidden. Depending on the file, this has one of two results: hidden objects become visible, or the whole file loses its history.

## Steps
1. Open [hidden_body.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-visibility/hidden_body.FCStd): a shown body with one pad, a hidden body with one pad, and a hidden box.
2. Open [hidden_part.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-visibility/hidden_part.FCStd): a box, a shown part with a box in it, and a hidden part with a box in it.
3. Open [hidden_group.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-visibility/hidden_group.FCStd): a box, and a hidden group with a box in it.

## Expected
- hidden_body: one visible body with an editable sketch and pad. The hidden ones are there but hidden, or are left out with a message.
- hidden_part: the box in the hidden part is hidden.
- hidden_group: see the open question below.

## Actual

| File | FreeCAD shows | SolidCraft shows | History |
|---|---|---|---|
| hidden_body | 1 solid | 1 solid | lost |
| hidden_part | 2 solids | 3 solids | rebuilt |

![hidden_body](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-visibility/hidden_body.png)
![hidden_part](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-visibility/hidden_part.png)

For hidden_body the message is "the feature history was not rebuilt, so the file's solids were imported instead: it rebuilds 3 solids where the file has 1". Every step in this file is one that SolidCraft can rebuild. The file has three solids. Two are hidden, and the message does not say so.

**Open question, hidden_group:** a plain group is only a folder. When it was hidden from a script, FreeCAD still drew the box in it (2 solids), and SolidCraft shows the same 2 solids. That is right as it is, and should stay so.

## Cause (from the code)
- `rebuild` (`crates/io/src/native_cad/design.rs:238`) builds every object. It asks whether an object is hidden in one case only, for an object that a body starts from (line 284).
- The solids it is compared with were read without the hidden ones. `check_against` (line 1599) then finds a different number and gives up.
- When the number happens to match, because the hidden mark is on the part and not on the box, the box comes in visible.

## Done when
- [ ] hidden_body opens with an editable sketch and pad, and shows one solid.
- [ ] hidden_part shows two solids, with its history.
- [ ] A hidden object that a shown one is built from still works as a base.
- [ ] hidden_group shows two solids, as in FreeCAD.
- [ ] If hidden objects are left out, a message says how many.

## Related
- #45395: one step that cannot be rebuilt costs the history. Here every step can be rebuilt, so that change alone does not solve this.
- #45394: hidden sketches come in visible. That is about files that did not get their history.
- #26600 and PR #40279 correct hidden shapes for files that come in as solids. The PR does not change this case (its changes were applied to 0.78.0 and built for this check): hidden_part still shows three solids, and hidden_body still loses its history. It does add a message that two hidden shapes were left out.
