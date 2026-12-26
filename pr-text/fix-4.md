Title: STEP import: a part that is only a template no longer comes in as an extra body

Fixes #41584

## Change

A STEP file can describe a repeated part once and place copies of it with mapped items. The part itself is then only a template. In a flat file SolidCraft already left the template out. In a file with an assembly it came in as an extra body at the origin.

Now the template is left out there too, when nothing in the file places it and every one of its solids came in with a part the file places, at any level of the assembly.

- A part that nothing places and that no mapped item uses still comes in, so no geometry gets lost without notice.
- If the copies of a template can't be placed, because the placements of the assembly multiply out of range, the template comes in, so the part is not lost.
- With one remaining root part, the import has the same structure as a file that never had the template.
- The rule covers nested and flattened import, Update Links and STEP models placed by a board import.

Existing designs keep their result. The template's body is still read and still has its number, the import only lists it as not built. A design saved with the extra body keeps it when it is opened and after Update Links, because features may use that body. This goes by each template's own body, so deleting another part of the import changes nothing.

The note about a part that could not be imported stays at the component that holds the part, also when a part has the same name as the file's one placed root. The warning of a board import about solids its STEP models lost counts only the parts the file places, and names a lost template on its own.

The stored cache of read STEP files gets a new format number, so files are read once more after the update. This does not touch the design format.

## Validation

Built with the `ci` profile on Linux x86_64 at 4ae19e24ff, which holds the fixes for #41582, #41583 and #41584 together with the change of #41636 on `main` d3f0f86edc. Every test ran in its own process, as in CI.

New tests, all passed:

- `crates/engine/src/tests/import_component.rs`: `a_step_assemblys_template_is_not_a_body`, `a_design_saved_with_a_step_template_keeps_its_body`, `a_saved_step_template_stays_when_the_design_deleted_another_root` and `a_lost_solids_note_finds_its_part_below_one_named_as_the_root`.
- `crates/kernel-solidcore/src/step_in/tests.rs`: `mapped_template_product_of_an_assembly_is_reported`, `a_product_an_assembly_does_not_place_is_no_template` and `a_template_whose_copies_fail_where_the_assembly_places_them_stays`.
- `crates/io/src/kicad_in_tests.rs`: `a_model_counts_what_its_placed_parts_lost_and_only_names_what_a_template_did`.

All tests around the change:

- `solidcraft-engine`, STEP, import, linked components, Update Links, native designs and board import: 1296 passed, 0 failed, 10 ignored.
- `solidcraft-kernel-solidcore`, STEP reading (`step_in`): 349 passed, 0 failed, 6 ignored.
- `solidcraft-io`, STEP, import and board import: 285 passed, 0 failed, 2 ignored.
- `solidcraft-doc`, import defects, component removal, placements, import, STEP and native designs: 170 passed, 0 failed, 4 ignored.
- Clippy with `-D warnings`, all targets, for `solidcraft-kernel-solidcore`, `solidcraft-doc`, `solidcraft-io` and `solidcraft-engine`: no findings.
- `cargo fmt --all --check`, `cargo xtask lists`, `layers`, `app-geometry` and `mesh-decisions`: passed.

These tests fail without the part of the change they cover: `a_saved_step_template_stays_when_the_design_deleted_another_root`, `a_lost_solids_note_finds_its_part_below_one_named_as_the_root`, `a_template_whose_copies_fail_where_the_assembly_places_them_stays` and `a_model_counts_what_its_placed_parts_lost_and_only_names_what_a_template_did`. The other four new tests were not run without it. The example of the issue gives four bodies in release 0.73.0 and three with this change.

Not run: the full test suite and the browser build.

Test change: the test for a damaged cache entry writes the new format number (`SCSTEPI5` instead of `SCSTEPI4`). What it checks is unchanged.

## Screenshots of the behavior

A row of three copies inside an assembly. In release 0.73.0 the template is the fourth cube, at the origin. The question "Did this assembly open the wrong way up?" in the pictures after the change is not new: release 0.73.0 asks it too for a file with only these three cubes. The extra cube changed the outer size, so it was not asked before.

| Before (release 0.73.0) | After |
|---|---|
| `bilder/4-step-template-before-1280x720.png` | `bilder/4-step-template-after-1280x720.png` |
| `bilder/4-step-template-before-960x600.png` | `bilder/4-step-template-after-960x600.png` |

## Integration status

Complete in this pull request. No new command, text or setting, and no change to the design format.

Changes a default: no

🤖 Generated with [Claude Code](https://claude.com/claude-code)
