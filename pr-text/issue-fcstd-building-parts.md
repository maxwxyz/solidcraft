# FreeCAD import: every wall of a building comes in two or three times, and hidden walls become visible

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

A FreeCAD building groups its walls, slabs and windows in storeys, and the storeys in a building. SolidCraft imports the walls, then all of them again for the storey, and again for the building.

## Steps
1. Open [bim.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-building-parts/bim.FCStd): a house with two storeys, layered walls, a window, a door, slabs and a roof. One partition wall and one storey with a crate are hidden. A garden group holds a see-through shed.
2. Look at the number of bodies and at the outside wall next to the shed.

## Expected
34 bodies, as FreeCAD shows. The partition wall on the ground floor and the crate stay hidden or are left out.

## Actual

| | FreeCAD shows | SolidCraft shows |
|---|---|---|
| Solids | 34 | 102 |
| Volume | 48.75 m³ | 135.18 m³ |
| Hidden partition wall and crate | hidden | visible |

![bim](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-building-parts/bim.png)

The grey cube at the outside wall is the crate from the hidden storey.

The 102 bodies are the 34 real ones, 19 from "Ground floor", 14 from "Upper floor" and 35 from "House". Each copy lies exactly on its original: the 102 bodies have only 36 different places and sizes (the 34, the partition wall and the crate). So:

- the mass and the volume are almost three times too large,
- hiding or deleting a wall seems to do nothing, because its copy is still there,
- the hidden wall and the crate come back through the copies,
- the file has three times as much geometry to load.

The colours of the wall layers, the window glass and the shed are right, and so is their transparency. No message says that anything is there twice.

![Window](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-building-parts/bim_window.png)

## Cause (from the code and the files)
A storey or building (`App::GeometryPython`, with its members in `Group`) stores a shape of its own: all the shapes of its members together. FreeCAD marks the storey as visible, and the member shapes too, so both are imported.

SolidCraft leaves out only what is marked invisible (`invisible_items`, `crates/io/src/native_cad/convert/step_route.rs:29`). Nothing checks whether a shape only repeats the members of its own object (`crates/cadmpeg/src/decode.rs`, where `hide_binders` at line 134 already corrects a similar case).

## Done when
- [ ] bim.FCStd opens with 34 visible bodies and 48,745,739,074 mm³.
- [ ] The hidden partition wall and the crate are not visible.
- [ ] The colours and transparency of the layers stay as they are now.
- [ ] A storey whose members are not in the file, or whose own shape differs from them, still comes in once.
- [ ] The same holds with "Import with cadmpeg", which gives 102 bodies too.

## Related
- #26600 and PR #40279 are about shapes that the file marks hidden. The PR does not solve this case (its changes were applied to 0.78.0 and built for this check): still 102 bodies, and the crate is still visible. It leaves out the hidden originals, but not the copies of them in the storey and the house.
