Title: `STEP import: every attribute, part number and material value that is not kept is named`

---

## Change

A STEP file can say more about a part than its shape: a part number, a revision, attributes such as `coating` = `ZnNi` or `coat thickness` = 0.02 mm, and values of its material. SolidCraft keeps some of this. What it dropped was often not mentioned.

Now the reply of `file.insert_step` and `doc.open` has a list `attributes`. It counts what the design keeps and what it does not, and shows each value as the file writes it, with its part, type, unit and the reason:

```json
{"kept": 0, "not_kept": 1, "rows": [
  {"part": "Bracket", "on": "part", "name": "coat thickness", "class": "user", "type": "measure",
   "value": 0.02, "unit": "millimetre", "kept": false, "reason": "not_text"}]}
```

This is step 2 of the concept in #36637. Nothing more is imported than before.

| File | Import | Kept | Not kept | Before |
|---|---|---|---|---|
| Two cubes with a material each (7 and 2 g/cm³), assembly with part number and revision | normal | both materials with their density | part number `CUBES`, revision `A` | the same was lost, no message |
| | `split_to_files` | part number, revision | both materials with their density | the same was lost, no message |
| Bracket with part number, revision and `coating` = `ZnNi` | normal | nothing | all three | the same was lost, no message |
| | `split_to_files` | all three | nothing | the same |
| Bracket with `coat thickness` = 0.02 mm | both | nothing | 0.02 `millimetre`, reason `not_text` | a warning with the name, without the value |
| Bracket with a material and its thermal expansion | normal | name and density | 0.000012 `kelvin^-1`, reason `material_value` | expansion lost, no message |
| | `split_to_files` | nothing | name, density and expansion | the same was lost, no message |

A file that only states a part number and a revision, as many do, gets this line on a normal insert too.

- **In the window:** one line with the number and the first three names, also for a file with thousands of attributes.
- **On the command line:** one note on stderr. It is no warning, so `--fail-on-import-warnings` still lets the file through.
- **Large files:** at most 100 rows, the lost ones first, and each reason has the first of its own among them. `rows_left_out` counts the rest, also the values of a representation that is too long to list. A text over 1024 bytes is cut and ends in `…`.
- **Fewer warnings:** the reader wrote one warning for each attribute without a text. Several with one reason now share one warning with their number and the first three names.
- **`body_index`:** the list has only the attributes of the chosen body's part.

### What this shows about `split_to_files`

The two ways to import keep different things, and the list says so. A normal insert keeps the material and drops part number, revision and text attributes. With `split_to_files` it is the other way round: the files keep those, and the material's name and density are lost, so both cubes in the table weigh as the default material. This was so before. This PR only names it.

With `split_to_files`, two more cases are named as lost:

- A part that is no component of the design has its part number and texts nowhere (`no_component`). It has no body, or the file places it mirrored or at another size.
- The file of an assembly keeps text attributes of up to 64 KiB together. More are lost (`too_many`), and the warning says so. It said before that they are kept on the component, which such a file does not have.

### Not in the list

- Values a file gives to check its own shape, such as volume, area and centroid. #40769 compares those.
- Kinds of information that are not read at all, such as joints or process plans. #40678 lists those as `not_used`.
- Classes from a class library.
- Files read with cadmpeg.

Changes a default: no

Test change: two lines in `step_in/tests.rs` follow the new field and the new version of the kept-import file. No expectation about geometry changes.

## Validation

The tests, clippy and the `xtask` checks ran on this branch, which has #40829 and `main` at `f679db3076` in it. I did not run the full `cargo xtask ci`, the wasm build, or build `main` for comparison. "Before" in this text is a build of #40829 at `9d911e93d2`, without this change. The values, the window, the times and the build with the stub kernel are from `93522e7be6`, before the review fixes; I did not repeat them.

- **Values:** each row of the table above is from `solidcraft-cli run`, with the old and the new build and the same file.
- **Reading the values:** `attributes`, `units` and `material` tests of `solidcore-step`: 29 passed. Ten are new. They read values and units as written, records that refer to themselves or lack fields, a text of 1 MiB, 1000 attributes that share 1000 values, 20,000 that share one list of 400,000 entries, and 20,000 that share one name of 4 MiB or one unit of 100,000 elements, each in less than 3 s.
- **Reader:** `step_in` tests of `solidcraft-kernel-solidcore`: 362 passed, 0 failed, 6 ignored. Six are new.
- **Engine:** `file::`, `schema`, `insert_step`, `step_metadata`, `saved_model`, `browser::` and others: 1151 passed, 1 failed, 6 ignored. The failing one is `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`, which passes alone (3 of 3 runs). I ran the test binary directly, with all tests in one process. The new test `attributes_a_step_file_loses_are_named_with_their_values` imports a file normally and with `split_to_files`. Three more check a part that is no component, properties too large for the file of an assembly, and a material lost after 109 that are kept. Each of the tests added after review fails with its fix switched off.
- **Command line** (also from `93522e7be6`): `run_strict`: 16 passed. The new one checks that the note does not stop `--fail-on-import-warnings`.
- **Window:** the tests matching `toolbar`, `file_load`, `attributes`, `import`, `step_`, `i18n` and `locale` in `solidcraft-ui-egui`: 760 passed, 0 failed, 5 ignored. The new one checks the line and its first three names.
- **IGES:** an IGES file gets no `attributes` in the reply.
- `cargo clippy --all-targets -- -D warnings` for `solidcore-step`, `solidcraft-kernel-api`, `solidcraft-kernel-solidcore`, `solidcraft-kernel`, `solidcraft-doc` and `solidcraft-engine`, and `rustfmt --check` for the changed files: clean. The tests also compile with the stub kernel (`kernel-stub` feature).
- `cargo xtask` `lists`, `assets`, `licences --check`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `raw-files`, `ui-text-ids`, `skills`, and `scripts/test-result-versions-pending.sh`: pass.

**Time to insert a file**, `solidcraft-cli run` with an empty cache, median of 5 runs (3 for the last row), 4 cores:

| File | Before | Now | Memory before | Memory now |
|---|---|---|---|---|
| 2000 parts, 20 MB, 20,002 values | 3.95 s | 3.96 s | 724 MB | 731 MB |
| the same without attributes, 15 MB, 2 values | 3.81 s | 3.61 s | 671 MB | 672 MB |
| one part with a million attributes, 105 MB | 6.42 s | 4.95 s | 1942 MB | 1278 MB |

The runs of the first two differ by up to 0.6 s among themselves, so there is no difference to see. The last one is faster because it wrote a million warnings before and writes one now. Its reply about the attributes is 16 kB.

## Screenshots of the behavior (when observable)

| Now | |
|---|---|
| The bracket with three attributes, right after opening it: one line with their number and names | `now_status_line.png` |
| The same line in Messages | `now_messages.png` |

There is no picture from before: for this file the old code adds nothing to `Opened b_part_number`, because its reply has no warning.

## Integration status

Builds on #40829 and contains its commits. Based on `main` at `f679db3076`, as that PR is.

Two open PRs touch the same places. I tried a merge with each, both conflicts are small:

- #40769 (check values): the command text in `crates/engine/src/cmd/file.rs` and the reader's result in `step_in/mod.rs`.
- #40678 (list `not_used`): the command line, the command text, the reply's schema, the window's line in `toolbar.rs`, and the version of the kept-import file. Both use `SCSTEPI5`, so the one merged second takes the next number.

Nothing is reported twice: check values and unread kinds of records are left to those two lists.

The files that keep a read import between sessions get a new version (`SCSTEPI5`), so each STEP file is read once more after the update. The design format does not change.

Relates to #36637
