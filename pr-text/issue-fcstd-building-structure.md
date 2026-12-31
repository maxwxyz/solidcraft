# FreeCAD import: storeys, groups, object names and materials of a building are lost

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

This is an improvement, separate from the bodies that come in several times (see "every wall of a building comes in two or three times").

## Steps
1. Open [bim.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-building-parts/bim.FCStd).
2. Look at the browser and at the material of a wall.

## Expected
The browser shows the house with its two storeys and the garden group, and the names from FreeCAD, such as "Ground floor wall 1" or "Kitchen window". The layers of a wall have their materials.

## Actual

![Window](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-building-parts/bim_window.png)

| In the FreeCAD file | In SolidCraft |
|---|---|
| House, with "Ground floor" and "Upper floor" | one component, "bim" |
| Group "Garden" | lost |
| "Ground floor wall 1", "Kitchen window", "Front door", "Roof" | "bim", "bim (2)", "bim (3)" and so on |
| One wall with three layers | three separate bodies, with nothing that says they belong together |
| Materials for the layers | every body has the material "Default", 1.29 g/cm³, so the mass is wrong |
| Colours of the layers, see-through glass | kept |

There is no message about the lost materials or groups.

## Cause (from the code)
- Bodies are named after the file. That is #16160.
- `fold_freecad_bodies` (`crates/cadmpeg/src/decode.rs:161`) puts everything that is placed once into one component. It works on PartDesign bodies and parts. No code was found that reads the `Group` of a storey or a folder to build a tree.
- No code was found that reads the material objects of the file. This was a search, not a full reading of the import library.

## Done when
- [ ] Storeys and buildings come in as nested components with their FreeCAD names.
- [ ] A wall with several layers stays one unit in the browser, named after the wall, with its layers in it.
- [ ] A material whose name or density is in the file is set on the body. If not, a message says that materials were not imported.
- [ ] A file without storeys or groups looks the same as today.

## Related
- #16160 and PR #43297: body names from FreeCAD labels.
- #30003: assemblies lose their structure.
