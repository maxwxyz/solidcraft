# FreeCAD import: linked copies are named "fcstd:native:object#..."

**Tested build:** 0.78.0, built from the tag `v0.78.0` on Linux. The code places below are from main at `e59c2f1`; main itself was read, not run.
**Example files:** made for this report with FreeCAD 26.3, saved with its window open so that colours and visibility are in the file. They contain no third-party geometry.

## Steps
1. Open [links.FCStd](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-hidden-links/links.FCStd).
2. Look at the browser, and at the body names in a list or an export.

## Expected
Each copy has the name it has in FreeCAD, for example "ShownCopy", and the copies of an array are numbered.

## Actual

![Browser](https://raw.githubusercontent.com/maxwxyz/solidcraft/claude/determined-cerf-oue589/pr-pictures/issue-fcstd-link-names/links_window.png)

The components are called `fcstd:native:object#ShownCopy`, `fcstd:native:object#CopyArray`, `fcstd:native:object#CopyArray (2)` and so on. Where a body is listed with its place, the name becomes, for example:

- `PaintedBox (links:1/fcstd:native:object#ShownCopy)`
- `PaintedBox (links:1/fcstd:native:object#CopyGroup/fcstd:native:object#InGroupA)`

This is an internal id of the import library, not a name from the file. In the browser it is so long that the useful part is cut off, so all copies look the same.

With "Import with cadmpeg" the copies are called "PaintedBox:1", "PaintedBox:2" and so on. That is readable, but the names from FreeCAD are lost there too.

## Cause (from the code and the files)
In the STEP text made from the file, the name field of each placed copy (`NEXT_ASSEMBLY_USAGE_OCCURRENCE`) holds the internal id. The STEP reader takes it as the name (`crates/kernel-solidcore/src/step_in/mod.rs:715`). The labels are in the file and can be set before the restatement, in `crates/cadmpeg/src/decode.rs`.

## Done when
- [ ] In links.FCStd, the copies are named after their FreeCAD labels.
- [ ] A label the user changed in FreeCAD is used, not the internal object name.
- [ ] The copies in an array have different, readable names.
- [ ] No name in the browser, in lists or in exported files contains `fcstd:`.
- [ ] The same holds with "Import with cadmpeg".

## Related
- #16160, point 2: bodies are named after the file. PR #43297 gives **bodies** their FreeCAD labels. Its changes do not touch the names of placed copies (read in its diff, not run).
