# FreeCAD import: names and formulas of dimensions are lost (VarSet, spreadsheet, named constraints)

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

In FreeCAD, the main sizes of a part are often kept in one place, a VarSet or a spreadsheet, and used in many dimensions. After the import, only the numbers are left.

## Steps
1. Open [par_varset.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-parameter-names/par_varset.FCStd): a plate with a square hole. Its sizes come from a VarSet with PlateLength = 40 mm, PlateHeight = 10 mm and HoleSize = 6 mm.
2. Open [par_sheet.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-parameter-names/par_sheet.FCStd): the same part, with the sizes in a spreadsheet.
3. Open [par_plain.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-parameter-names/par_plain.FCStd): a plate with a named dimension, PlateLength.
4. Open the parameter list.

## Expected
The list has PlateLength, PlateHeight and HoleSize, and the dimensions use them. Changing PlateLength changes the part.

## Actual
The history is rebuilt and the volume is right (11,856 mm³). But the list has only d1, d2, d3 and so on, each with a plain number, for example d2 = "40 mm". PlateLength, PlateHeight, HoleSize and the formulas are gone. The name of the dimension in the third file is gone too. There is no message about any of this.

So the part looks editable, but a size that was used in five places must now be changed in five places.

## Cause (from the code, `crates/io/src/native_cad/design.rs`)
- `parameter_values` (line 1115) keeps the number of each parameter and drops its name and its formula.
- A spreadsheet is accepted as a step and then ignored without a message (line 298).
- `try_add` (line 1395) gives every dimension a new automatic name.

## Done when
- [ ] The numbers with a name in a VarSet or spreadsheet come in as user parameters with the same name, value and unit.
- [ ] Dimensions that use them keep the link. For a formula SolidCraft cannot read, the number is kept and a message names it.
- [ ] A name that is not allowed or is used twice in SolidCraft is changed in a predictable way, and the message says so.
- [ ] Named sketch dimensions keep their name.
- [ ] The three files keep their history and volume.

## Related
- A comment in #4553 already says that dimensions from a spreadsheet lose their link. This report adds the VarSet, the named dimensions, the places in the code and example files.
