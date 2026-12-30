Title: FreeCAD import can put holes in the wrong place without saying so

Probably part of #4553, where this comparison is discussed.

**What happens:** By default SolidCraft rebuilds a FreeCAD file's features and compares the result with the solid saved in the file. The comparison looks only at volume, extent and centroid. If the rebuilt holes are elsewhere but these three agree, the wrong part is accepted without a warning.

**How a user gets there:** Change a sketch in FreeCAD and save before the model is recomputed. The file then shows the old solid, and its history already describes the new one.

**Steps**

1. Insert `crates/io/src/native_cad/fixtures/stale_holes.FCStd` (added for #42580) with the default settings: a 60 × 40 × 10 mm plate with two 4 mm holes.

**Expected:** Holes at (−12, 0) and (12, 0) mm, where the file's solid has them, or a clear message that the history and the solid differ.

**Actual:** Holes at (0, −12) and (0, 12) mm, with no warning. Both plates have the volume 24,000 − 80π mm³ (23,748.67), the same area, extent and centroid. Read as solids, the file comes in right.

**Cause:** `check_against` in `crates/io/src/native_cad/design.rs`.

**Checked on:** `main` at f7762d8760 (test) and da4f312093 (picture), on Linux. The test `a_rebuilt_history_with_the_holes_elsewhere_is_refused` shows it and is listed in `tests/KNOWN_FAILING_TESTS`.

![Left the file's solid, right the rebuilt history](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-text/42580/holes.png)
