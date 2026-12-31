# FreeCAD import: an extrusion from the Part workbench is rebuilt or not, depending on its name

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

An extrusion made in FreeCAD's Part workbench is only rebuilt when its internal name comes after the name of its sketch in the alphabet. The names in the first example, "Sketch" and "Extrude", are the wrong way round.

## Steps
Open these three files. Each has the same sketch (20 x 10 mm) and the same extrusion (15 mm). Only the internal names differ.

| File | Sketch | Extrusion | History |
|---|---|---|---|
| [ext_name_before.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-order/ext_name_before.FCStd) | Sketch | Extrude | **lost** |
| [ext_name_after.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-order/ext_name_after.FCStd) | Sketch | Tall | rebuilt |
| [ext_label.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-history-order/ext_label.FCStd) | Base | Extrude | rebuilt |

## Expected
All three come in as an editable sketch and extrusion.

## Actual
The first file comes in as a plain solid with the sketch beside it. The message is "the feature history was not rebuilt, so the file's solids were imported instead: Extrude: its sketch was not rebuilt". But the sketch is imported without a problem.

The volume is right in all three files (3,000 mm³).

## Cause (from the code and the three files)
`in_history_order` (`crates/cadmpeg/src/freecad_history.rs:159`) puts the steps in order by body and group. Steps outside of any body or group are added at the end in the order in which they are stored (line 201). The three files show that this order follows the names. So "Extrude" is made before "Sketch", and its sketch does not exist yet.

## Done when
- [ ] All three files come in with an editable sketch and extrusion.
- [ ] Steps outside a body are ordered by what they are made from, not by name.
- [ ] A file whose steps refer to each other in a circle gives a message and does not hang or crash.

## Related
- #4553 lists other steps that are not rebuilt.
- #45395 would limit the damage to one object, but this object would still lose its history.
