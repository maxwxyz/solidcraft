# STEP export: do the three pull requests work together?

Checked: #44985 (PMI as data and as drawings, `e79c79d4da`), #44957 (packed files, `5efc33dd84`) and #44562 (Edition 2 and uncertainty checks, `894481d7a9`), merged locally with the upstream `main` of 31 December (`aebc7b8a6f`). `main` below always means that commit; the `main` of the fork is older. The merge was not pushed. Every export below was made with a `solidcraft-cli` built from it, on Linux.

**Result: everything works together except Edition 2 with drawings.** #44562 refuses the drawings that #44985 writes, and `both` is the default form. So `pmi: true` with `ap242_edition: 2` writes no file. Two smaller findings are below.

## The designs

- **Part**: a plate of 60 x 40 x 10 mm with a ⌀10 through hole. Datums A, B and C, flatness 0.05 on the top, the hole's size ⌀10 +0.1/0, and its position ⌀0.1 to A, B and C. That is 6 annotations.
- **Assembly**: the same part placed twice, the second moved by (100, 20, 30) mm.

360 exports: 2 designs, 4 editions, 5 file endings (`.step`, `.stpZ`, `.stepZ`, `.step.gz`, `.stp.gz`). With `file.export_step`: `pmi_form` `both`, `data` and `drawings`, and no PMI, each with and without `check_uncertainty`. With `file.export`: `pmi: true` once for each file ending. 320 wrote a file, 40 were refused. All 40 are the Edition 2 error.

## `file.export_step`

Each cell stands for 20 exports: both designs, all 5 endings, with and without `check_uncertainty`.

| Edition | In the header | `both` | `data` | `drawings` | no PMI |
|---|---|---|---|---|---|
| 1 | `442 1 1 4`, 2014 | ok | ok | ok | ok |
| 2 | `442 3 1 4`, 2020 | **refused** | ok | **refused** | ok |
| 3 | `442 4 1 4`, 2022 | ok | ok | ok | ok |
| 4 | `442 7 1 4`, 2025 | ok | ok | ok | ok |

What "ok" means, read from the file itself and not only from the reply:

| | `both` | `data` | `drawings` |
|---|---|---|---|
| Datums / tolerances / sizes as data | 3 / 2 / 1 | 3 / 2 / 1 | 0 / 0 / 0 |
| Drawn annotations | 6 | 0 | 6 |
| Drawings linked to their data | 6 of 6 | none to link | none to link; all 6 point at their faces |
| Records that point at a missing record | 0 | 0 | 0 |

## File endings

| Ending | What is written | Files inside | Example, part, Edition 1, `both` |
|---|---|---|---|
| `.step` | plain text | | 31,159 bytes |
| `.stpZ` | ZIP, compressed | 1, `<name>.stp` | 8,121 bytes |
| `.stepZ` | ZIP, compressed | 1, `<name>.step` | 8,123 bytes |
| `.step.gz`, `.stp.gz` | gzip | 1 | 8,001 bytes |

- The unpacked text is the same for all five endings, apart from the time stamp.
- `.stpz`, `.STPZ` and `.STEP.GZ` are packed too.
- `.stpx`, `.stpxZ` and `.stpA` are refused by `file.export_step`, and by `file.export` with `format: "step"`. No file is written, and a file that is already there stays as it was. `file.export` without `format` refuses them as an unsupported format.

## Opened again

All 320 files were inserted into a new design with `file.insert_step`.

| | Volume | Placement |
|---|---|---|
| Part | 23,214.601837 mm³, as before | as before |
| Assembly | 23,214.601837 mm³ for each of the 2 bodies, as before | both as before, the second at (100, 20, 30) |

Volume and bounding box agree to 6 decimal places, and every body is closed. SolidCraft reads back the 3 datums and the flatness. It lists the size and the position as not read. That is a limit of the reader: both are in the file.

## Assembly with PMI

- PMI needs `bodies` (or `visible_only`) for an assembly, and the file is then flat: two solids, no component tree. Without them the export is refused with a message that says so.
- The PMI is written once, on the first plate. The second plate has none. If only the second plate is exported, the reply lists all 6 annotations under `not_written`.
- Without PMI the file keeps the component tree, with one shape used twice.

## `file.export`

All 40 exports wrote a sound file, packed correctly. But `file.export` has no `pmi` and no `ap242_edition`: it wrote Edition 1 without PMI every time, and did not say so. See finding 2.

## Findings

1. **Edition 2 refuses drawn PMI** (#44985 with #44562): `issue-step-edition-two-drawings.md`. Whichever of the two is merged second turns an existing test red.
2. **`file.export` ignores `pmi` and `ap242_edition` without a word** (already so on `main`): `issue-file-export-ignores-pmi.md`.
3. **#44957 does not compile with `main`**, although git reports no conflict there. See the next section.

## Conflicts

| Merge | Conflicts | Where they come from |
|---|---|---|
| #44985 + #44957 | none | |
| #44985 + #44562 | `crates/engine/src/cmd/file.rs`, `crates/ui-egui/src/toolbar.rs` | the newer `main` that #44562 contains. #44985 has the same two with `main` |
| #44957 + #44562 | `crates/engine/src/cmd/file.rs`, `solidcore/crates/solidcore-record/src/step/p21.rs` | #44957 has both with `main`. The only one between the two pull requests is in `p21.rs`: the lines `pub mod links;` and `mod edition_two;` stand side by side, keep both |

To solve when #44957 takes in `main`:

- `file.rs`: keep `dry_run` from `main` and the refusal of `.stpx`, `.stpxZ` and `.stpA`. Name the product with `export_name`, not `file_stem`.
- `p21.rs`: keep the check for a cut file from `main` and the collected references.
- `solidcore/crates/solidcore-record/src/step/p21/links.rs`, function `lexer`: **git does not show this one.** `main` gave `Lexer` the fields `mode` and `pending`, so the build stops with E0063. The test merge used `mode: super::Mode::Strict` and `pending: None`.

## Tests on the merge

| Tests | Result |
|---|---|
| `solidcraft-engine`, unit tests of the files about STEP, PMI and file commands | 307 passed, **1 failed**, 4 ignored (benchmarks) |
| `solidcraft-engine`, `step_export_regressions` | 14 passed |
| `solidcore-record`, all unit tests | 135 passed |
| `solidcore-step`, the writer's tests (`write::`) | 41 passed |

The failed test is `step_export_declares_the_edition_asked_for_and_changes_nothing_else`. It is finding 1.

Not run: the engine's other 20,782 unit tests (the test program with all of them needs more memory than this machine has), the rest of `solidcore-step`, the user interface, and any other program that reads STEP.
