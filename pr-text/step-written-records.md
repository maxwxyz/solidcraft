## Change

A STEP file says in its header which edition of AP242 it follows. A program that receives the file may refuse it, or lose part of it, when a record in it does not exist in that edition or has the wrong number of values. Until now nothing checked this for the files SolidCraft writes.

This adds the check. A test exports seven of our own designs as Edition 1, 3 and 4 and looks at every record in every file:

- **The record must exist in the edition the file declares.** The test reads this from `xtask/step-records.txt`, the list from #40831. Records that are combined in one instance are checked one by one.
- **The record must have as many attributes as the schema gives it.** The numbers are in a new small file, `crates/engine/src/cmd/step_written_records.txt`, with one line for each of the 136 record types we write.

If something is wrong, the test names the record and the edition:

```
#246: CIRCULAR_RUNOUT_TOLERANCE has 5 attributes in AP242 edition 1, the file writes 6
#2: A3M_DATA_QUALITY_CRITERION is not a record of AP242 edition 1, only of edition 4
```

### Two mistakes in the export, found and fixed

Both are in files with tolerances (`pmi: true`), and both are wrong in every edition:

| | Before | After |
|---|---|---|
| Circular run-out had one value too many. The record has no attribute of its own. | `CIRCULAR_RUNOUT_TOLERANCE('F4','',#243,#241,(#245),$)` | `CIRCULAR_RUNOUT_TOLERANCE('F4','',#243,#241,(#245))` |
| A diameter that is also a datum has to say what it applies to. The file had a `*`, which is only allowed for a value the schema derives. It has to be a reference to the record itself. | `#396=DIMENSIONAL_SIZE_WITH_DATUM_FEATURE('D','',#17,.T.,*,'diameter')` | `#396=DIMENSIONAL_SIZE_WITH_DATUM_FEATURE('D','',#17,.T.,#396,'diameter')` |

SolidCraft reads both the old and the new form: its reader does not use these two values.

The new test finds the first mistake. It cannot find the second one, because the number of values was right. That one came from a one-time, stricter comparison with the public schemas (see Validation), and two existing tests now hold it.

### Decisions

- **The test is in the engine**, next to the test of the edition choice. The export command is there, and `solidcore/` must not depend on a list outside of it.
- **Only names and numbers are in the repository**, no text of the schemas. The numbers were counted in the four published schemas. All four agree for each of the 136 records, so one line per record is enough.
- **The new list must match the samples exactly.** A record we start to write needs a line, and a line that no sample writes any more fails too. Otherwise the check could lose a part of the export without anyone noticing.
- `xtask/step-records.txt` and `xtask/src/step_records.rs` are not changed here.

### What the check does not cover

- Types of values, references to the right kind of record, and the rules in the schema. The one-time comparison looked at the types and references, but not at the rules.
- 18 record types the writer knows but none of these designs, and none of the 85 STEP files I opened and exported again, makes it write. Examples are `HYPERBOLA`, `OFFSET_SURFACE`, `SURFACE_OF_REVOLUTION` and `TRIMMED_CURVE`.
- Check values (volume, area, centre of gravity) are not in the samples, because the export does not write them today.
- An assembly with tolerances: on this base it is still refused. Once #40761 is in, one more sample is enough.

This is step 3 of the issue, the check of the files we write.

Part of #40821.

Changes a default: no

Test change: three existing tests and the sample file `docs/formats/samples/pmi-block.step` expected the two mistakes. One wanted a sixth, empty value on the run-out, and two wanted the `*`. No edition of AP242 has either. They now expect the corrected records.

## Validation

The commit numbers are those of the branch `claude/cool-ptolemy-rob7lq` in the fork, where everything ran. No comparison build of `main` was made.

| What ran | Commit | Result |
|---|---|---|
| The two new tests | a01aaf6139 | 2 passed in 0.8 s |
| Engine tests for export, STEP, annotations, tolerances and schemas | a01aaf6139 | 1026 passed, 1 failed (see below) |
| `solidcraft-kernel-solidcore`, STEP tests | 87c45ffd3a | 387 passed |
| `step_export_bytes`: every STEP fixture is written byte for byte as before | a01aaf6139 | 2 passed |
| Clippy with `-D warnings` for `solidcraft-kernel-solidcore`, `solidcraft-engine` and `xtask`, all targets | a01aaf6139 | clean |
| `cargo fmt --check` | a01aaf6139 | clean |
| xtask `step-records`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `lists`, `raw-files`, `ui-text-ids`, `skills` | a01aaf6139 | passed |

The one failure is `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`, a test of the browser that this change does not touch. It fails when many tests share one process and passed 3 of 3 times alone. CI runs one process per test. I did not check whether it also fails that way on `main`.

Commit 87c45ffd3a holds the last change to the export. After it come only the tests and the merge of #40831.

Not run: the full `cargo xtask ci`, the wasm build and the UI tests. No other program has read the files.

### Files checked by the new test

Each of these was exported as Edition 1, 3 and 4, so 21 files. The three files of a design have the same number of records.

| Design | Instances | of them with several records | Record types | Ed. 1 | Ed. 3 | Ed. 4 |
|---|---|---|---|---|---|---|
| One part, 10 bodies: colours, a coloured face, transparency, material, folder, cavity, open surface | 1018 | 33 | 88 | ok | ok | ok |
| The same, a part for each body (`structure: products`) | 1142 | 43 | 92 | ok | ok | ok |
| The same, with named faces | 1018 | 33 | 88 | ok | ok | ok |
| Assembly with a subassembly, part numbers and revisions | 323 | 9 | 68 | ok | ok | ok |
| One component of it (`structure: component`) | 307 | 8 | 68 | ok | ok | ok |
| 4 datums, 14 tolerances, 6 dimensions with limits | 543 | 24 | 95 | ok | ok | ok |
| The same with a fit (H7) and a theoretical dimension | 538 | 20 | 97 | ok | ok | ok |

The second new test gives the check eight wrong records, alone and combined with others: a record of a later edition, one that was removed again, a name that does not exist, too many and too few attributes, and a record without a line in the new list. It compares the whole message each time.

### One-time comparison with the full schemas

A script outside the repository compared the files with the published schemas of the declared edition: attributes, types, references, enumerations, empty and derived values, and which records may be combined.

- The 21 files above, as commit a01aaf6139 writes them: no difference.
- 85 STEP files from the repository, opened and exported again as Edition 1 with the code of commit 4060a68c11: no difference. These had no tolerances written.

This comparison is not part of the pull request, because it needs the schema files.

## Screenshots of the behavior (when observable)

Nothing changes in the window. The difference is in the exported file, see the table of the two mistakes above. The first "before" line is from the sample file in the repository, the second from an export before the fix.

## Integration status

- Builds on #40831 at 245dec5f04 and needs it first.
- `main` as of bbf3c1b300 and the branches of the open work on the same code (`claude/step-pmi-component-tree` for #40761, `claude/step-pmi-groups-next`, `codex/pmi-sketch-dimension-export`, `codex/step-import-pmi-groups`, `codex/step-import-report-lost-pmi`, as they are in the fork) merge without a conflict. These trial merges were not built or tested.
- If another pull request makes the export write a new record type, this test fails there until the type has a line in `step_written_records.txt`. The message says so.
