## Change

A STEP file can carry the tolerances of a design (PMI: datums, geometric tolerances and dimensions, attached to the faces they apply to). Until now, asking for them cost you the assembly. The file held one part with all bodies side by side, and the export of an assembly was refused unless you listed its bodies.

Now `file.export_step` with `pmi: true` keeps the component tree. The file has the same parts, names and placements as the export without tolerances. The option only adds the requirements.

- **Each requirement is written once, on the part it belongs to.** If a pin is placed twice, both placements share its tolerance.
- **Each part keeps its own datum letters.** The bracket and the pin can both have a datum A, and each tolerance points to the datum of its own part.
- **`structure: component` takes `pmi: true` too.** It was refused before.
- **A subassembly in two poses** is two parts in the file. Its own requirement is on both, and the reply counts it once.
- **A requirement between two parts is not written.** It is listed in the reply's `not_written` with the body and the component it points at, and it is on neither part. This includes every requirement on a plane of the design itself that points at a part.
- **Lines in `not_written` start with the component's name**, because two parts can both have a "datum A on Top": ``PartA: ⏥ frame 12 on Top: it is on body `BodyB` of PartB; a requirement on another component's body is not written yet``. A requirement on only one of two placed copies is listed in the same way.

What stays as it was:

- With `bodies` or `visible_only: true` the file is flat, one part. The export dialog of the app lists the bodies, so a file from the window is still flat. Whether that should change is question 1 of the design in #36565.
- `structure: products` with `pmi` is refused. It would repeat a requirement for each copy.
- `face_names` and `persistent_face_names` for an assembly still need `bodies`.
- A design without components gives the same file.

How it works: the STEP writer already knew the record number of every face and edge of each part. It now also returns the number of each part's shape, and the PMI writer takes one list of requirements per part. The records themselves are the same as before.

Two limits you may notice:

- **Import is not part of this change.** Reading a file with `pmi: true` still puts all requirements on one plane of the design. With the example below, the import brings in both tolerances but only the first datum A, and it lists the second one ("datum A is already in the design"). The tolerance of PartB then names the datum of PartA. The file itself is right. This is the import step of the design in #36565.
- For the same reason, a STEP file that was opened with `pmi: true` and is exported again as a tree has its requirements listed, not written. With `visible_only: true` or `bodies` they are written as before.

This is the first step of the design in the issue: its pull requests 1 and 2, without chosen bodies, which wait for #33886.

Part of #36565.

Changes a default: no

Test change: two tests expected `pmi: true` on an assembly to be refused. It now writes the tree. One test checks the tree instead, the other checks the refusal that remains (`pmi` with `persistent_face_names`). The test of the AP242 editions now also covers assemblies with PMI.

## Validation

Commit 2e02b0d74d holds the code. Commit 64fb9f74a3 only changes engine tests. No comparison build of `main` was made.

| What ran | Commit | Result |
|---|---|---|
| Engine tests for export, STEP, annotations, tolerances and schemas | 64fb9f74a3 | 1028 passed, 1 failed (see below) |
| Engine tests for components and import | 2e02b0d74d | 557 passed |
| Engine tests with hostile parameters | 2e02b0d74d | 11 passed |
| `solidcraft-io`, all unit tests | 2e02b0d74d | 1604 passed |
| `solidcraft-kernel-solidcore`, STEP tests | 2e02b0d74d | 388 passed |
| `step_export_bytes`: every STEP fixture is written byte for byte as before | 2e02b0d74d | 2 passed |
| `solidcore-step`, all tests | 2e02b0d74d | 474 passed |
| `solidcraft-sketch`, all unit tests | 2e02b0d74d | 988 passed, 1 failed (see below) |
| `solidcraft-kernel` without solidcore (stub) | 2e02b0d74d | 36 passed |
| Clippy with `-D warnings` for the six changed crates, `cargo fmt --check` | 64fb9f74a3 | clean |
| solidcore check for new panic sites | 2e02b0d74d | no new one |
| xtask `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `lists`, `raw-files`, `ui-text-ids`, `skills` | 64fb9f74a3 | passed |

Two tests failed when many tests shared one process, and pass when they run alone. CI runs one process per test. This change does not touch either test or the code it checks:

- `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed` also fails when only the browser tests run together, and passed 3 of 3 times alone.
- `turned_copies_of_a_letter_share_one_answer` failed once and passed 3 of 3 times alone.

I did not check whether they also fail that way on `main`.

What the new tests check:

- The example below: 3 products, 3 placements, 2 solids, 2 datums, 2 tolerances. Each tolerance leads to the datum of its own part, followed through the records of the file. SolidCraft's own STEP reader reads 3 bodies, both datums and both tolerances back without a warning.
- Up to the added records, the file is byte for byte the export without PMI. This also holds for a nested assembly with one pin turned by 90°, for the whole design and for `structure: component`.
- A subassembly in two poses: 5 products, its flatness on both, counted once.
- A datum, a tolerance and a distance between two parts, and a flatness on one of two copies: all listed, none in the file.
- An assembly opened from a STEP file, with a flatness and a ⌀12 put on one part: both are on that part. The size reads back as 12 within 1e-9.
- AP242 editions 1, 3 and 4 for an assembly with PMI: only the declared edition differs.
- A design without components: the sample file `docs/formats/samples/pmi-block.step` is unchanged.

Not run: the full `cargo xtask ci`, `cargo xtask shared` (it did not finish here, and no shared crate changed), the wasm build and the UI tests. No other program has read the files.

## Screenshots of the behavior (when observable)

Nothing changes in the window. The difference is in the file and the reply of `file.export_step`. The example has two parts, PartB placed twice, each part with a datum A on its bottom face and a parallelism tolerance to it on its top face.

| Export of the example | Products | Placements | Solids | Datums | Tolerances |
|---|---|---|---|---|---|
| without tolerances, before and after | 3 | 3 | 2 | 0 | 0 |
| before, `pmi: true` | refused | | | | |
| **after, `pmi: true`** | **3** | **3** | **2** | **2** | **2** |
| before and after, `pmi: true` and `visible_only: true` | 1 | 0 | 3 | 1 | 1, the other datum and tolerance are listed |

The refusal before: `supply bodies to export PMI in a flat STEP file for an assembly`. The reply now:

```json
"pmi": {"datums": 2, "tolerances": 2, "dimensions": 0}
```

The table in #36565 shows 2 tolerances in the flat file. It was made with 0.71.0, where the second one named the wrong datum A. In the commit this change builds on, that one is already listed instead.

The "after" numbers come from the tests. The refusal is the one the replaced test expected. The flat numbers were measured after the change, and the code that writes them is the same as before.

## Integration status

- Built on b0bd1de64b, which is on `main` at 47d91ba1d8. I worked in the fork and could not fetch a newer `main` there, so a merge with the current one is still to be done.
- Trial merges with the open work on the same code, by branch as it is in the fork: `claude/step-pmi-groups-next`, `codex/step-pmi-schema-records`, `codex/step-import-pmi-groups` and `codex/step-import-report-lost-pmi` merge without a conflict. These merges were not built or tested.
- `codex/pmi-sketch-dimension-export` conflicts in `crates/engine/src/cmd/file.rs`, `crates/engine/src/schema/file.rs` and `docs/formats/step-pmi.md`. It also gives `step_pmi` one more argument, which the export per component then has to pass on.
- Chosen bodies stay flat until #33886 is in.
