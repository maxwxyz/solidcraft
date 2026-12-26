Title: STEP: check a file again and get a report on what matches and what was not checked

## Change

You were sent a STEP file, or exported one to keep, and want to know whether its shapes can still be checked against what the writing program measured. Until now you had to import the file into a design and read the import's reply, and nothing told you what had not been looked at.

`file.check_step {path}` reads a STEP file again and returns a report. The open design is neither read nor changed, and the file is never taken from an earlier read. It is meant for scripts, `solidcraft-cli` and agents, and has no button yet.

Every report has the same nine rows:

| Row | What it says |
|---|---|
| `readable` | whether the file reads and every body in it came in whole |
| `edition` | which application protocol and edition the file declares, and whether SolidCraft knows it |
| `volume`, `surface_area`, `centre` | how many parts have a check value, how many values match, differ or were not checked, the limit and the largest deviation with its part |
| `records`, `assemblies`, `tolerances`, `design` | always `not_checked_yet` |

`result` sums them up:

| `result` | Meaning |
|---|---|
| `can_be_checked_again` | every row that is checked passed |
| `incomplete` | nothing is wrong, but something could not be checked, such as a part without values, a value that could not be read, or the volume of a file without a solid |
| `no_check_values` | the file states no volume, surface area or centre for its parts; this is never a match |
| `failed` | the file or a body in it did not read whole, a body it lists is missing, or a value differs |

The text of each result names what was not checked yet. It also says that an error the reader shares with the writing program needs a second program to be found. The report makes no statement about an archive standard.

A STEP file too damaged to read gets a report with `failed`. A path that can't be opened and a file that is no STEP file are refused with an error.

The values and their comparison come from [every check value in a STEP file is listed as matching, differing or not checked](https://github.com/tangency-labs/solidcraft/pull/40769). This PR is built on top of it, so that one goes first. SolidCraft doesn't write check values into its own exports yet, so a plain export is `no_check_values`.

Two side effects:

- `file.verify_export` now also recognises a STEP file that starts with a byte order mark, blanks or a comment, or has a blank before its first semicolon. Both commands now ask the reader whether a file is STEP.
- Every STEP import now warns about a body that a part's shape lists and the file doesn't hold, or gives in a form the reader doesn't take, such as a CSG solid. Until now such a body was left out without a word. The import still opens as before.

### Questions for the maintainers

1. **A new command, or more rows in `file.verify_export`?** This PR adds a new command. `file.verify_export` answers another question: whether an export's stamp fits a design. It works for files SolidCraft stamped, while this check is for any STEP file, whoever wrote it.
2. **Should a failed check delete the file?** Here it doesn't. The command only reads, and the file may be the only copy.

### Decisions

- A body that came in open or not at all makes the value rows `failed`, not `incomplete`: the part is not what the values were measured on. An annotation the reader doesn't take is no missing body. It only makes `readable` `incomplete`.
- A body that a part's shape lists but the file doesn't hold, or gives in a form the reader doesn't take (CSG trees, extruded, revolved and swept solids, copies of a solid, faces without a shell), counts as missing, so `readable` is `failed`. The part counts as one without values if none are stated for it.
- A value that could not be read, and says nothing about its kind, may be a volume, a surface area or a centre. All three rows are then `incomplete`, and never say that the file states none.
- A value that belongs to an assembly or a single placement is not counted for a part. The `assemblies` row says how many there are.
- A part placed several times counts once. The `volume` row only counts parts with a solid.
- AP203 and AP214 pass the `edition` row, and its text says that SolidCraft doesn't tell their editions apart. AP242 without a known edition, and an unknown schema, are `incomplete`.
- The counts behind the rows are only made in a fresh read and not saved with a design, so this PR adds nothing to the design format.

Not part of this PR: a button in the export window, a saved report, the comparison with the open design.

Part of #40826.

Changes a default: no

Test change: no expected result of an existing test on `main` was wrong for this command. The changed lines come from new fields and from the PR this one builds on. The tests in `insert_step_tests.rs`, `timeline.rs` and `eval_cost_tests.rs` fill new report fields through their defaults. The import cache test now expects the counts to be left out of a kept import, because only a fresh read is asked for them. From that PR: an assembly's total volume and a hidden part's values expect "not checked" instead of no warning, and the `solidcore-step` tests expect rows instead of bare figures, with the same numbers.

## Validation

The tests ran on Linux with the `ci` profile.

**After the review comments**, on commit `e020805820`:

- `solidcraft-engine`: the 13 tests of `file.check_step` pass, 5 of them new. Four of the new ones were run on the old code and fail there. For the fifth, a file without a solid, the old program was run on the test's file and gave the wrong `can_be_checked_again`. The tests for schemas, file commands and imports: 1173 passed. The tests for STEP, export stamps, the command list and hostile parameters: 457 passed, some of them in both runs.
- `solidcore-step`: 460 passed, 2 ignored. `solidcraft-kernel-solidcore`, `step_in`: 343 passed, 6 ignored. `solidcraft-io`, tests for STEP files: 28 passed, 1 ignored, and for export stamps: 6 passed. `solidcraft-doc`, tests for the design format, imports and healing: 342 passed, 2 ignored.
- Clippy with `-D warnings` is clean for `solidcore-record`, `solidcore-step`, `kernel-api`, `kernel-solidcore`, `io` and `engine`, tests included. `cargo fmt --all --check` passes in both workspaces, and so does the wasm check of `solidcraft-web`.
- The 33 NIST files give the same rows, texts and warnings as before, so none of them gets one of the new import warnings.

**Before that**, the code was that of commit `ca573487ea`. Some of the checks ran on commits shortly before it, the oldest on `f60535e79a`. The commits in between only change lines in tests, and each changed test was run and linted again.

**Hand-calculated file.** `frame.step` is SolidCraft's own export of a plate of 40 × 30 × 12 mm with two 6 mm bores and a block of 10 × 10 × 10 mm. The values were added to the file afterwards, calculated by hand and rounded to seven figures:

| Part | Value | Stated | Measured |
|---|---|---|---|
| Plate | volume, 14400 − 216π | 13721.42 mm³ | 13721.415987 mm³ |
| Plate | surface area, 4080 + 108π | 4419.292 mm² | 4419.292007 mm² |
| Plate | centre | (20, 15, 6) mm | (20, 15, 6) mm |
| Block | volume | 1000 mm³ | 1000 mm³ |
| Block | surface area | 600 mm² | 600 mm² |
| Block | centre | (5, 5, 25) mm | (5, 5, 25) mm |

| File | `result` |
|---|---|
| with the values | `can_be_checked_again` |
| the same, one face taken out of the plate | `failed`: `readable` and all three value rows |
| the same, plate's volume stated 2 % too large | `failed`: `volume`, largest deviation 1.9608 % |
| without values | `no_check_values` |

**Tests**

- `solidcraft-engine`: the first 8 tests of `file.check_step` pass. They cover the four cases above, a file with values for some parts only, a damaged and a cut-off file, unknown parameters, and a design that stays as it is, with its undo list and its mark for unsaved changes. With the tests for schemas, file commands, imports, the command list and hostile parameters, 1416 tests passed and none failed.
- `solidcore-step`: 460 passed, 2 ignored.
- `solidcraft-kernel-solidcore`, `step_in`: 342 passed, 6 ignored.
- `solidcraft-io`, tests for STEP files and export stamps: 32 passed, 1 ignored.
- `solidcraft-doc`, tests for the design format, imports, healing and the import cache: 340 passed, 1 ignored.
- `solidcraft-ui-egui`, tests for the agent chat's list of allowed commands, background reads, the timeline, command search, imports and message catalogs: 722 passed, 5 ignored.

`cargo fmt --all --check` passes in both workspaces. Clippy with `-D warnings` is clean for `solidcore-step`, `kernel-api`, `kernel-solidcore`, `kernel`, `io`, `doc`, `engine` and `ui-egui`, tests included. `cargo xtask lists`, `skills`, `layers`, `app-geometry`, `mesh-decisions`, `ui-text-ids`, `ui-containers`, `maths-copies`, `raw-files`, `package-includes`, `i18n --check` and `kernel-cases --coverage` pass. `cargo check --target wasm32-unknown-unknown --profile ci -p solidcraft-web` passes.

**Published test files.** `file.check_step` read all 33 NIST PMI test files:

| `result` | Files | Why |
|---|---|---|
| `no_check_values` | 18 | they state no volume, surface area or centre |
| `incomplete` | 13 | in 12, free curves were left out, and values for a single solid are not compared yet; in 1, a property without a name was left out |
| `failed` | 2 | the surface area differs by 0.178 % (`nist_ctc_02_asme1_rc.stp`) and 0.187 % (`nist_ctc_05_asme1_rd.stp`) |

The two that fail are the ones [#40769](https://github.com/tangency-labs/solidcraft/pull/40769) describes: they state loose surfaces of about the size of the difference. No NIST file is `can_be_checked_again`. That is what the report should say as long as free curves are left out and the values of single solids are not compared.

**Broken input.** Eleven copies of the plate's file with damaged values (a unit defined by itself, an exponent of 1e300, a value of 1e999, text instead of a number, missing entries, a property without a part, …) each got a report without a crash: 8 `incomplete`, 2 `no_check_values`, 1 `failed`, none `can_be_checked_again`.

**Time.** Two files made to be slow, read with `solidcraft-cli`, before and after the latest fixes in [#40769](https://github.com/tangency-labs/solidcraft/pull/40769):

| File | Before | Now |
|---|---|---|
| 7.9 MB, 60,000 properties that share 60,000 empty entries | 5.1 s | 0.38 s |
| 9.7 MB, a part name of 8 MiB with 20,000 stated centres | not finished after 110 s | 0.55 s |

## Screenshots of the behavior (when observable)

The command has no window of its own, so these are its replies, one table for each file. Each reply also has `checks`, with one entry for every value in the file, as `file.insert_step` returns it.

**A good file:** `frame-with-values.step`

`result`: `can_be_checked_again`

> The volume, surface area and centre of every part can be checked again, and match. Different shapes can have the same values. Not checked yet: records, assemblies, tolerances, comparison with the open design. Only SolidCraft read the file: an error its reader shares with the program that wrote the file shows only in a second program.

| Row | Status | Text |
|---|---|---|
| `readable` | `passed` | The file was read again, and 2 bodies came in whole. |
| `edition` | `passed` | The file declares AP242 edition 1. |
| `volume` | `passed` | The file states the volume of 2 of 2 parts: 2 values match within 0.1 %. The largest deviation is less than 0.0001 % (frame / Plate). |
| `surface_area` | `passed` | The file states the surface area of 2 of 2 parts: 2 values match within 0.1 %. The largest deviation is less than 0.0001 % (frame / Plate). |
| `centre` | `passed` | The file states the centre of 2 of 2 parts: 2 values match within 0.1 %. The largest deviation is less than 0.0001 % (frame / Block). |
| `records` | `not_checked_yet` | Not checked yet: whether every record is valid for the edition. |
| `assemblies` | `not_checked_yet` | Not checked yet: which parts the file's assemblies place, and where. |
| `tolerances` | `not_checked_yet` | Not checked yet: the file's dimensions and tolerances. |
| `design` | `not_checked_yet` | Not checked yet: how the file compares with the open design. |

**A changed file:** `frame-face-removed.step`, the same file with one face taken out of the plate

`result`: `failed`

> The check failed: reading the file, volume, surface area, centre. Not checked yet: records, assemblies, tolerances, comparison with the open design. Only SolidCraft read the file: an error its reader shares with the program that wrote the file shows only in a second program.

| Row | Status | Text |
|---|---|---|
| `readable` | `failed` | The file was read, but not everything in it came in whole: solid 'Plate': imported as surfaces: the outer shell is not closed. |
| `edition` | `passed` | The file declares AP242 edition 1. |
| `volume` | `failed` | The file states the volume of 2 of 2 parts: 1 value matches within 0.1 %, 1 value was not checked. The largest deviation is 0 %. A part did not come in whole, so its value has nothing to match. |
| `surface_area` | `failed` | The file states the surface area of 2 of 2 parts: 1 value matches within 0.1 %, 1 value was not checked. The largest deviation is 0 %. A part did not come in whole, so its value has nothing to match. |
| `centre` | `failed` | The file states the centre of 2 of 2 parts: 1 value matches within 0.1 %, 1 value was not checked. The largest deviation is less than 0.0001 % (frame / Block). A part did not come in whole, so its value has nothing to match. |
| `records` | `not_checked_yet` | Not checked yet: whether every record is valid for the edition. |
| `assemblies` | `not_checked_yet` | Not checked yet: which parts the file's assemblies place, and where. |
| `tolerances` | `not_checked_yet` | Not checked yet: the file's dimensions and tolerances. |
| `design` | `not_checked_yet` | Not checked yet: how the file compares with the open design. |

**A file without check values:** `frame.step`, as SolidCraft exports it

`result`: `no_check_values`

> No check values: the file states no volume, surface area or centre for its parts, so their shape can't be checked again. Not checked yet: records, assemblies, tolerances, comparison with the open design. Only SolidCraft read the file: an error its reader shares with the program that wrote the file shows only in a second program.

| Row | Status | Text |
|---|---|---|
| `readable` | `passed` | The file was read again, and 2 bodies came in whole. |
| `edition` | `passed` | The file declares AP242 edition 1. |
| `volume` | `no_check_values` | No check values: the file states no volume for its parts. |
| `surface_area` | `no_check_values` | No check values: the file states no surface area for its parts. |
| `centre` | `no_check_values` | No check values: the file states no centre for its parts. |
| `records` | `not_checked_yet` | Not checked yet: whether every record is valid for the edition. |
| `assemblies` | `not_checked_yet` | Not checked yet: which parts the file's assemblies place, and where. |
| `tolerances` | `not_checked_yet` | Not checked yet: the file's dimensions and tolerances. |
| `design` | `not_checked_yet` | Not checked yet: how the file compares with the open design. |

## Integration status

Built on [every check value in a STEP file is listed as matching, differing or not checked](https://github.com/tangency-labs/solidcraft/pull/40769) at `4d585a123c`, which is built on `main` at `47d91ba1d8`. Newer changes on `main` are not merged in.

Packed STEP files (`.stpZ`) are refused as no STEP file until [they can be opened](https://github.com/tangency-labs/solidcraft/pull/39704) is merged.

[#40678](https://github.com/tangency-labs/solidcraft/pull/40678) adds `not_used` to the import's replies and changes neighbouring lines in six files that [#40769](https://github.com/tangency-labs/solidcraft/pull/40769) also changes. Both sides are kept when merging.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
