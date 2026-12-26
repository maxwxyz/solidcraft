Title: STEP import: a part that is only a template no longer comes in as an extra body

Fixes #41584

## Change

A STEP file can describe a repeated part once and place copies of it with mapped items. The part itself is then only a template. In a flat file SolidCraft already left the template out. In a file with an assembly it came in as an extra body at the origin.

Now the template is left out there too, when nothing in the file places it and every one of its shapes is used by a part that does come in, at any level of the assembly.

- A part that nothing places and that no mapped item uses still comes in, so no geometry gets lost without notice.
- If leaving templates out would leave nothing at all, everything comes in.
- With one remaining root part, the import has the same structure as a file that never had the template.
- The rule covers nested and flattened import, Update Links and STEP models placed by a board import.

Existing designs keep their result. The template's body is still read and still has its number, the import only lists it as not built. A design saved with the extra body keeps it when it is opened and after Update Links, because features may use that body.

The stored cache of read STEP files gets a new format number, so files are read once more after the update. This does not touch the design format.

## Validation

Not finished yet, please keep this as a draft: the engine with this change has not been compiled or tested so far.

Commit 31df60f0e5, `solidcraft-kernel-solidcore`, all tests with `step_in` in their name: 348 passed, 0 failed, 6 ignored. This includes the two new ones, `mapped_template_product_of_an_assembly_is_reported` and `a_product_an_assembly_does_not_place_is_no_template`.

Test change: the test for a damaged cache entry writes the new format number (`SCSTEPI5` instead of `SCSTEPI4`). What it checks is unchanged.

## Screenshots of the behavior

A row of three copies inside an assembly. In release 0.73.0 the template is the fourth cube, at the origin.

| Before (release 0.73.0) | After |
|---|---|
| `bilder/4-step-template-before-1280x720.png` | `bilder/4-step-template-after-1280x720.png` |
| `bilder/4-step-template-before-960x600.png` | `bilder/4-step-template-after-960x600.png` |

## Integration status

Complete in this pull request. No new command, text or setting, and no change to the design format.

Changes a default: no

🤖 Generated with [Claude Code](https://claude.com/claude-code)
