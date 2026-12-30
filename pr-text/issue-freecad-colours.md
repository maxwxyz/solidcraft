Title: FreeCAD import with the cadmpeg reader loses all colours without a warning

**What happens:** A FreeCAD file with coloured faces comes in all grey when it is read with "Import with cadmpeg" (Preferences › General, off by default, or `reader: "cadmpeg"`). No warning says so. With the default reader the same file has its colours.

**Steps**

1. Switch on Import with cadmpeg.
2. Insert `crates/io/src/native_cad/fixtures/painted_box.FCStd` (added for #42580) as solids: a 30 × 20 × 10 mm box with its top orange (255, 51, 0), its x = 30 face black, the other four faces blue (0, 102, 204), and two instances of it.

**Expected:** 3 orange, 3 black and 12 blue faces, as with the default reader.

**Actual:** All 18 faces have no colour, and the list of warnings is empty. The shapes and their places are right.

**Cause, from reading the code:** `crates/cadmpeg/src/lib.rs:435` passes colours on for IGES, OpenUSD and Creo only. The comment there gives a reason for Rhino (an object's colour is often its layer's black) and none for FreeCAD.

**Checked on:** `main` at f7762d8760 (test) and da4f312093 (picture), on Linux. The test `a_freecad_parts_colours_come_in_without_step` shows it and is listed in `tests/KNOWN_FAILING_TESTS`.

![Left the default reader, right the cadmpeg reader](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-text/42580/colours.png)
