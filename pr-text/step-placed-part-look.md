Title: STEP import: say when a single placement of a part has its own colour or is hidden

## Change

Someone colours one of twenty equal screws red, because it needs thread lock, and sends the assembly as a STEP file. In SolidCraft all twenty screws come in grey, and nothing says that the file had a red one. The same happens to a part that the file hides at one place: it is visible there.

SolidCraft now says so after the import. Two more kinds are in the list of what the import did not use: "colors of single placements" and "visibility of single placements", each with its count. The list is in the message after opening or inserting and in Messages, in the reply of `file.insert_step` and `doc.open` as `not_used`, and in the note of the command line. How the parts come in is unchanged: a placement still has the colour of its part, and is shown or hidden as the part is.

This is step 3 of [STEP: keep the colour of one placed part, and export hidden bodies as hidden](https://github.com/tangency-labs/solidcraft/issues/40822). Saving such a look in the design, and reading and writing it, are steps 4 and 5 and not in it.

Part of #40822

What is counted:

- A colour or transparency that the file gives a single placement (`CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM`).
- A single placement that is hidden while the part is shown (`INVISIBILITY` or `CONTEXT_DEPENDENT_INVISIBILITY` on such a style), and one that is shown while the part is hidden.
- Each placement counts once for its colour and once for its visibility, also when the body and several of its faces have a style there. In a nested assembly a placement is the whole way from the top down to the part, so the same part in two copies of a sub-assembly is two placements.

What is not counted: a style that repeats the look it replaces, one that only colours lines, one for a saved view, and one that names a placement the file does not have. The last is left out without a message, as there is no part it could be about.

Changes a default: no

## Validation

The last commit with code is `a8dc0ecb25`. `81849682b3` after it brings in the newest commit of #40678 and adds rows to the attribution list, nothing else. Everything ran on Linux.

Small files with two equal plates and different looks for one of them, opened with `doc.open` on the command line. "Before" is a build without this change and without the list of #40678.

| In the file | Before | After, `not_used` |
|---|---|---|
| One placement is red | nothing | colours of single placements: 1 |
| One placement is hidden | nothing | visibility of single placements: 1 |
| One placement is red and hidden | nothing | colours: 1, visibility: 1 |
| One placement is red, with one of its faces in another colour | nothing | colours: 1 |
| One placement has a style of its own in the colour the part has already | nothing | nothing |
| The style names a placement that is not in the file | nothing | nothing |
| The assembly is there twice, and one of the four plates is red | nothing | colours: 1 |
| The assembly is there twice, and two of the four plates are red | nothing | colours: 2 |
| A plate with four equal screws, one red and one hidden | nothing | colours: 1, visibility: 1 |

No file gives a warning, and each opens with the same number of bodies before and after. The note of the command line for the first one: `note: not used from the file: colours of single placements (1)`.

All 119 STEP files in the repository open as well, and none of them gets one of the two new kinds.

New tests:

- `solidcraft-kernel-solidcore`: a colour counts once for each placement in a nested assembly, with several styles, with a face's own style and for a placement by `MAPPED_ITEM`. A repeated colour, a line style, an empty style and a saved view do not count. A placement hidden for good, hidden in a view, and shown while the part is hidden count once. Styles that name no placement, nothing, themselves or each other are left out or counted once, and nothing crashes.
- `solidcraft-engine`: a design with a plate placed twice is exported, one placement gets a colour and the other is hidden in the file, and `file.insert_step` and `doc.open` name both. The bodies come in as from the file without these styles.

The test in `solidcraft-ui-egui` that lists every kind in the message has two kinds more.

What ran:

- `solidcraft-kernel-solidcore --lib`, the tests of the STEP and IGES readers and of placements: 482 passed. `solidcraft-kernel-api --lib`: 45 passed.
- `solidcraft-engine --lib`, the tests with step, import or export in the name: 1030 passed, 1 failed. The one is `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`. It waits for a check in the background, and passes when it runs alone (3 of 3).
- `solidcraft-ui-egui --lib`, the toolbar, opening files and the translations: 388 passed. `solidcraft-mcp --lib`, step and schema: 27 passed.
- `solidcraft-cli --test integration`, the tests with step, insert or schema in the name and the strict check of `run`: 22 passed.
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-engine`, `solidcraft-ui-egui` and `solidcraft-mcp`: clean. `cargo check -p solidcraft-kernel --no-default-features`: passed.
- `cargo fmt --all --check` and `cargo xtask` `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `ui-containers`, `ui-modules`, `ui-text-ids`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `i18n --check`, `wasm` and `kernel-cases --coverage`: passed.

The `solidcraft-engine` and `solidcraft-ui-egui` tests ran without optimisation to fit the memory of the machine.

## Screenshots of the behavior

A plate with four equal screws. The file colours one of them red and hides another. Before, four equal screws come in, and the message only says that the file was opened:

![Before: four equal screws, and the message says Opened Screws](step-placed-part-look-before.png)

After, the screws come in as before, and the message says what was not used:

![After: the message names the colour and the visibility of single placements](step-placed-part-look-after.png)

## Integration status

Builds on #40830 and #40678, and both are merged into this branch: #40830 at `35397def39`, #40678 at `5c0556a2d9`. This change alone is `a8dc0ecb25`, in 11 files, and one attribution row.

- The list of STEP record types, [#40831](https://github.com/tangency-labs/solidcraft/pull/40831): two lines of `xtask/step-records.txt` change from `silent` to `named`, `context_dependent_over_riding_styled_item` and `context_dependent_invisibility`. `crates/kernel-solidcore/src/step_in/placement_looks.rs` also needs an entry in `MENTIONS` in `xtask/src/step_records.rs`, because it names the records without bringing them in. With both, in a trial merge, `cargo xtask step-records` has nothing more to say about this change. Whichever lands second makes the edit. The records that #40678 names need the same there.
- The work on [solids that a file gives by how they are made](https://github.com/tangency-labs/solidcraft/issues/40824) adds a kind to the same list. It conflicts in `crates/kernel-api/src/import.rs`, `crates/kernel-solidcore/src/step_in/not_used.rs`, `crates/engine/src/cmd/file.rs`, `crates/engine/src/schema/insert_step.rs`, `crates/ui-egui/src/toolbar.rs` and `docs/step-import.md`. The lines stand next to each other, and both sides are kept. The two numbers in the toolbar's test add up: 15 further kinds and 19 in the details.
- The other open STEP and import changes merge with this one as they do with #40830 and #40678 alone.

Still open in #40822: a design has no place yet for the look of a single placement (step 4), and reading and writing it (step 5) come after that. Older files name the placement by its product structure (`NEXT_ASSEMBLY_USAGE_OCCURRENCE`) instead of its geometry. Those looks are still not mentioned.
