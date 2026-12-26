Title: `STEP import: assemblies with quantities, documents or deeper names keep the file's parts and places`

---

## Change

Three kinds of assembly records in STEP files gave a wrong model on import, two of them without a message:

- A file can name one placement deeper in the assembly, seen from the top (`SPECIFIED_HIGHER_USAGE_OCCURRENCE`). SolidCraft added one more part for each such name.
- A file can write a component with a quantity as one record of several types (`QUANTIFIED_ASSEMBLY_COMPONENT_USAGE`). SolidCraft did not see it, so the part lost its assembly and its position.
- A top assembly can list its documents (`PRODUCT_DEFINITION_WITH_ASSOCIATED_DOCUMENTS`). SolidCraft did not take it for a top part, so the assembly was lost and each part came in once, at the origin.

Now the number of parts, the assembly and the positions are those of the file. What SolidCraft cannot keep is said in a warning:

- a quantity: `1 component(s) state a quantity, and each is placed once: the file gives 4 pieces of "Screw" (#189)`. A dozen is named as `1 dozen`, and an amount whose unit can't be read is given as that, not as pieces.
- a position or colour given for one deeper placement only, or one that is hidden there only (`INVISIBILITY`, a hidden layer or `CONTEXT_DEPENDENT_INVISIBILITY`). A position is used instead where the file gives it only there: neither usage on the way has one, and the sub-assembly is used once. Which record comes first in the file makes no difference.
- a part whose own assembly is missing from the file, also when a deeper name mentions it: its solids come in without the assembly, and the warning names the part

| File (one plate or screw is 10 × 20 × 5 mm) | Before | Now |
|---|---|---|
| Top > Sub (z = 100 mm) > Plate (x = 50 mm), plus one record that names this plate | 2 plates: (50, 0, 100) and (0, 0, 0), no message | 1 plate at (50, 0, 100), no message |
| Assembly > 4 screws as one usage with a quantity, at x = 50 mm | 1 screw at (0, 0, 0), no assembly, no message | Assembly > Screw at (50, 0, 0), message with 4 pieces |
| Assembly with a document > 2 plates at x = 0 and 50 mm | 1 plate at (0, 0, 0) in a node "Import", 1 warning | Assembly > 2 plates at (0, 0, 0) and (50, 0, 0), no message |

### Designs saved before this change

An Import feature keeps the text of its STEP file and stores names, components and positions by body number. This change numbers the bodies of such a file differently. Without the new matching, parts of such a design would be missing when it is opened.

- **Opening the design:** each stored name, component and position now follows its own solid. Components, placements and bodies stay as saved, also an extra placement from the old reading. One exception: in an import made with `flatten: true`, the extra body of a deeper name goes, because the file has no such body. A Remove step that names it loses the name, and is suppressed when it removed nothing else. A placement the old reading missed is not added on opening.
- **Names:** the parts that stay keep the names they had, also when the design stored none of them and the extra body was counted between them. A later body that got the name of the dropped one can still be removed by a later Remove step.
- **A solid that can't be read on opening:** its body keeps its name and place in the design, and no other body takes the name. It comes back when the solid reads again.
- **A suppressed import:** it is matched on opening too when its file has one of the three kinds of records. So it has its parts in place when it is brought back.
- **Position:** where the file has a part elsewhere than the design does, the import builds it where the design has it. It works this out from the product tree it already stores, so it holds for this import's own bodies only. A later body of the same name is not moved, and a part that was moved in the design stays where it was moved to. The places are compared also when both trees have the same product names: the extra part and a missed part can be the same plate, and then one took the place of the other.
- **One body of a file (`body_index`):** the import keeps the body it was made with, and its index becomes the one that body has now.
- **With the model saved in the file:** a design from another version is compared with that model after opening. The parts are where that model has them, so none counts as changed because of its position in the file. A part that differs for another reason is kept as saved, in its place.
- **Undo and Redo:** steps taken before that comparison ends have the parts in place too.
- **Update Links, file unchanged:** nothing changes. The reply lists the link under `unchanged` and repeats the new warning.
- **Update Links, file changed:** the design gets the bodies of a new insert, in number and place. If the import had components, they follow the file, and the reply names what goes, for example `rig: the linked file no longer has these placements, so they were removed: Pin-3`. If it had none, it still has none: all bodies sit in the import's own component. This is so for the documents file above and for an assembly with a single part and a quantity.
- To get the right structure from an unchanged file, insert it again.

The new matching runs only when the stored product tree differs from the one read now and the existing matching (#13382) gives up, because the products differ or because it would give a body the place of another one.

Changes a default: no

## Validation

The tests and the `xtask` checks ran on this branch, with `main` at `f679db3076` merged, together with the follow-up for #36637, which adds six reader tests and four engine tests to the numbers below. The values from the CLI, the pictures and the check of components after Update Links are from `d3015117a9`; the commits since then do not change what these files give. I did not run the full `cargo xtask ci` or build `main` for comparison. The "Before" values are from the issue, measured with the reader at `47d91ba1d8`.

- **Values from the CLI** (`solidcraft-cli run` with `inspect.measure` on the three new files, volume 1000 mm³ for each body):

  | File in `tests/step-regressions/` | Expected | Measured |
  |---|---|---|
  | `assembly_deeper_placement_name.step` | 1 body from (50, 0, 100) to (60, 20, 105) mm | the same, no message |
  | `assembly_usage_with_quantity.step` | 1 body from (50, 0, 0) to (60, 20, 5) mm | the same, message with 4 pieces |
  | `assembly_top_part_with_documents.step` | 2 bodies at x = 0 and x = 50 mm | the same, no message |

- **Reader:** `step_in` tests of `solidcraft-kernel-solidcore`: 362 passed, 0 failed, 6 ignored. Eleven are new in this PR. One is a car with two equal axles and four named wheels: it has four wheels, the same result as the car without the names. Two are about a deeper name that has the only position, and one whose assembly is missing. One has two such positions on one path and gives the same result whichever record comes first.
  Another reads one part with 10,000 usages and a name of 1 MiB; it passes with the memory limited to 6 GB (`ulimit -v`).
- **Older designs:** sixteen new tests in `import_component.rs` cover six misread files and three more cases, all pass:
  - opening the design and opening it again, nested and flattened
  - a suppressed import, removed bodies or boxes with the same names before the import, and all, one or none of its names stored
  - Undo and Redo while the design is still rebuilt beside the window
  - each single body of the file (`body_index`)
  - a pocket and a round made on the parts
  - the model saved in the file, with a part that matches it and one that does not
  - Update Links with the file unchanged and changed
  - a part of the same name from a later file, and the file inserted again after the first import was deleted
  - a part moved in the design before it is opened again (numbers in the table)
  - an extra plate with the name of a missed one: it stays at x = 250 mm
  - a solid that can't be read on opening and can later, with its body renamed in the design
  - a suppressed import that is brought back after opening
  - names that were numbered after the dropped body, and a later body with its name that is removed
  - one solid placed 100,000 times: paired in less than 5 s. The code before did not finish in 21 minutes.
- **Positions of the screw** (10 × 20 × 5 mm, the design from the old reading has it at the origin, the file at x = 50 mm), lower corner in mm:

  | Case | In the saved design | Opened now |
  |---|---|---|
  | not moved | (0, 0, 0) | (0, 0, 0) |
  | its stored place moved by 30 in y | (0, 30, 0) | (0, 30, 0) |
  | its component moved by 40 in z | (0, 0, 40) | (0, 0, 40) |
  | a Move step by 7 in x | (7, 0, 0) | (7, 0, 0) |
  | removed, then a `Screw` from another file at the origin | (0, 0, 0) | (0, 0, 0) |
  | import deleted, file inserted again | | (50, 0, 0), as in the file |

  The first five are the same when the design is opened a second time.
- **Counter-check:** with the new matching switched off, the tests for opening and Update Links fail. The first design they open then shows 4 bodies instead of 6: two of the three pins are missing. With the code from before `d685f8949b`, a `body_index` import fails (`STEP body_index 5 is out of range`), `Base` comes back as `Base (2)` after a suppressed import, and Undo moves the screw of the quantity file by 50 mm. With the code from before `9d8f9a448f`, the later `Screw` in the table opens at x = -50 mm instead of 0, and the screw moved by 30 mm in y opens at x = 50 mm instead of 0. Of the six tests added last, five fail with their own fix switched off, and the one with 100,000 places did not finish.
- **Components after Update Links:** checked with the CLI. I inserted a variant of the documents file and of the quantity file that this reader reads as the old one read the real file, saved, put the real file in its place and ran `component.update_links` and `component.list`. Result: both plates, or the screw, in the import's own component, no components below it.
- **Document model:** tests matching `import` in `solidcraft-doc`: 72 passed, 0 failed, 1 ignored.
- **Engine:** the tests matching `import_component`, `component_link`, `file_import`, `open_saved_model`, `realign`, `step_`, `open_kept`, `kept_body`, `piece_names`, `join_copies_saved` and `features_more`: 1384 passed, 1 failed, 12 ignored. The one is `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`. It passes alone (3 of 3 runs). I ran the test binary directly, with all tests in one process, and a test beside them holds all import checks open for the whole process (`hold_open_for_tests`).
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc` and `solidcraft-engine`, at `ba99c62cf2` alone, without the follow-up: no warnings. `rustfmt --check` for the changed files: clean.
- `cargo xtask` `lists`, `assets`, `licences --check`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `raw-files`, `ui-text-ids`, `skills`, and `scripts/test-result-versions-pending.sh`: pass.

## Screenshots of the behavior (when observable)

Drawn with `solidcraft-cli snapshot` from the three new files, same camera, origin axes shown.

| Now | |
|---|---|
| Deeper name: one plate, 100 mm up and 50 mm to the side | `now_deeper_placement_name.png` |
| Quantity: the screw at x = 50 mm in its assembly | `now_usage_with_quantity.png` |
| Documents: two plates in their assembly | `now_top_part_with_documents.png` |

## Integration status

Based on `main` at `f679db3076`, which is merged. No saved format is changed: what keeps an older design's parts in place is worked out from the product tree the import already stores. The result number of the `exchange` family goes up by one file in `crates/kernel/src/result_versions/pending/`.

Fixes #40820
