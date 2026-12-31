# FreeCAD import: the tool bodies of a PartDesign Boolean come in as extra solids

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

In FreeCAD, a PartDesign Boolean joins or cuts a body with other bodies. FreeCAD then shows only the result. SolidCraft imports the result and also every tool body, at the same place.

## Steps
1. Open [pd_cut.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_cut.FCStd). It has a plate with a square hole cut by a second body, and a separate block.
2. Compare the bodies with the picture on the left.
3. Repeat with [pd_fuse.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_fuse.FCStd) (joined instead of cut) and [pd_cut_clone.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_cut_clone.FCStd) (the tool is a clone of another body).

## Expected
The bodies that FreeCAD shows, and no others.

## Actual

| File | FreeCAD shows | SolidCraft shows |
|---|---|---|
| pd_cut | plate 11,000 mm³, block 3,375 mm³ | the same two, and the tool, 2,500 mm³ |
| pd_fuse | joined plate 13,500 mm³, block 3,375 mm³ | the same two, and the tool, 2,500 mm³ |
| pd_cut_clone | plate 11,640 mm³ | the same, and the clone, 720 mm³ |

![pd_cut](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_cut.png)
![pd_fuse](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_fuse.png)
![pd_cut_clone](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-boolean-tools/pd_cut_clone.png)

- With a cut, the tool fills the hole, so the part looks as if it had no hole.
- With a join, the tool lies inside the result and its material is counted twice in the mass.
- The message only says "Boolean: FreeCAD feature (combine) is not rebuilt yet". It does not mention the extra body.
- The colours of the shown bodies are right. The "Import with cadmpeg" option gives the same extra bodies.

A clone on its own, without a Boolean, imports correctly: two bodies of 4,000 mm³ each, with history.

## Cause (from the code and the files)
The file marks the tool bodies as visible. FreeCAD hides them for another reason: the Boolean lists them in its `Group`, and its display mode `Display` is set to the result (0 in the file).

SolidCraft leaves out only what is marked invisible (`invisible_items`, `crates/io/src/native_cad/convert/step_route.rs:29`). Before that, `hide_binders` (`crates/cadmpeg/src/decode.rs:134`) hides reference copies that the file marks visible. Nothing does the same for the tools of a Boolean.

## Done when
- [ ] The three files open with exactly the bodies FreeCAD shows, with the volumes in the table.
- [ ] The same holds with "Import with cadmpeg".
- [ ] A tool body that is itself the result of a Boolean is left out too.
- [ ] A body that no Boolean uses stays, also when it touches the result.
- [ ] A Boolean set to show its tools instead of the result has a decided behaviour and a test. This report did not test that setting.

## Related
- #26600 and PR #40279 are about shapes that the file marks hidden. The PR does not solve this case (its changes were applied to 0.78.0 and built for this check): all three files still show the extra body, with and without "Include hidden shapes" for pd_cut. The file marks the tool bodies as visible, so the PR has nothing to act on.
