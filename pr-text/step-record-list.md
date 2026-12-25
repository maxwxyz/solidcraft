Title: STEP import: a checked list of what SolidCraft does with each of the 2417 AP242 record types (#40821)

## Change

A STEP file is a list of records, such as a face, a colour, a tolerance or an approval. AP242 is the STEP standard for 3D parts with their manufacturing information. Its Editions 1 to 4 define 2417 record types, and SolidCraft reads only some of them. `docs/step-import.md` describes in words what the reader supports. Until now nothing listed every record type, or said which ones an import loses without a message.

This pull request adds that list, `xtask/step-records.txt`, and a check that compares the list with the STEP reader's code. The list and the check are for people who work on the STEP reader. The app itself does not change.

The list has one line for each record type: its name, its state, the editions that define it and its area.

| State | Meaning | Record types today |
|---|---|---|
| `used` | The reader names the record, and it ends in the design. | 138 |
| `kept` | SolidCraft stores the record and writes it back unchanged. | 0 |
| `named` | The import leaves the record out and says so. | 30 |
| `helper` | The record only serves another record, such as a unit, a role or a supertype. | 1332 |
| `silent` | The import loses the record without a message. | 917 |

`cargo xtask step-records` fails, and names the record, when:

- a record type has no line, or two lines;
- a line says `used`, but the reader does not name the record;
- the reader names a record, but its line says something else;
- more lines say `silent` than at the merge base.

The check reads record names from the reader's non-test code: `crates/kernel-solidcore/src/step_in` and `solidcore/crates/solidcore-step`, without the writer. Some places name a record only to leave it out, for example to count free curves for a message. The table `MENTIONS` in `xtask/src/step_records.rs` lists these places with a reason. The check fails when an entry of that table is no longer true.

The check runs in `cargo xtask ci`, in `cargo xtask fast` and in the "Format and repository checks" job.

Points for the review:

- The issue shows `cartesian_point` as `helper`. The reader names it, so the issue's own rule makes it `used`.
- The check cannot tell `named`, `helper` and `silent` apart. It only knows whether the reader names a record. The comparison with the groups of the import message is a later step of #40821.
- The split between `helper` and `silent` is a judgement. Abstract supertypes are `helper`. Other records are `helper` only when they mean nothing without another record. When in doubt, a line says `silent`.
- A missing record is named by comparing with the list at the merge base. That base has no list in this pull request, so here the check compares only the number of lines with 2417, and it does not judge the number of `silent` lines.
- The names and editions come from the four published AP242 schemas. The repository contains only the names, no schema and no text of the standard.

Changes a default: no

Part of #40821

## Validation

All runs are on commit `9d5c5732a3`, on Linux, unless a line says otherwise.

`cargo xtask step-records --base HEAD~1` passes:

```
step-records: 2417 record types of AP242: 138 used, 0 kept, 30 named, 1332 helper, 917 silent
```

Then I broke one thing at a time, ran the check again and undid the change. Each run failed.

The line of `risk_level` deleted:

```
error: xtask/step-records.txt:
  - `risk_level` has no line any more
```

`SURFACE_OF_REVOLUTION` renamed in the reader:

```
error: xtask/step-records.txt:
  - `surface_of_revolution` is `used`, but the reader doesn't name it: say what happens to it now
```

`DUPIN_CYCLIDE_SURFACE` added to the reader, with its line left as it was:

```
error: xtask/step-records.txt:
  - `dupin_cyclide_surface` is `named`, but the reader names it (solidcore/crates/solidcore-step/src/read.rs:738): say `used`, or add the place to MENTIONS in xtask/src/step_records.rs if it only leaves the record out
```

`tessellated_wire` changed from `named` to `silent`:

```
error: xtask/step-records.txt:
  - 918 record types are `silent`, 917 before, and the number may only fall. New: `tessellated_wire`
```

Tests and checks:

- `cargo test -p xtask --locked`: 430 passed, 0 failed. Nine of them are new. They cover a missing line, a line listed twice, a malformed line, a wrong state in both directions, more `silent` lines and an entry of `MENTIONS` that is no longer true. One of them runs the check on this repository.
- `cargo clippy -p xtask --all-targets --locked -- -D warnings`: no warnings.
- `cargo xtask fast --base 47d91ba1d8`: the repository checks and the tests passed. Its clippy step failed, because the system stopped clippy for lack of memory (15 GB) at the unit tests of `solidcraft-doc` and `solidcraft-engine`. A second run with one job stopped at the unit tests of `solidcraft-engine` for the same reason.
- `cargo clippy --workspace --lib --bins --profile ci --locked -j1 -- -D warnings`: no warnings. This leaves out the workspace's test targets, and this pull request changes only the ones of `xtask`.
- Not run: `cargo xtask ci`.

The list:

- I compared the 2417 names and their editions with the four published AP242 schemas. There was no difference.
- 25 of the 30 `named` records: I put each one into a small test file and imported the file with a build of `47d91ba1d8`. The import's warning contained the record's name each time.
- `geometric_curve_set`: the import's warning gives the number of free curves it left out, not the record's name.
- `dimensional_size`, `dimensional_location`, `angular_location` and `centre_of_symmetry`: I took the state from the code that writes the message, and did not run it.
- The `helper` and `silent` lines come from the schemas and from reading the reader's code. I checked only some of them with test files.

## Screenshots of the behavior (when observable)

None: the app does not change. The outputs above show the check.

## Integration status

Built on `1901eeaa36` (the claim commit) on `main` at `47d91ba1d8`. No conflicts. `main` was not merged in after that.
