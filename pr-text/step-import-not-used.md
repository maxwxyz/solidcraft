# STEP import names the kinds of information that were not used

## Change

A STEP file can hold much more than shapes: joints of a mechanism, hole features, wire harnesses, ply tables, process plans, requirements, point clouds and more. SolidCraft reads the shapes, names, colours, layers and materials. Until now it said nothing about the rest, so a file with more in it looked as if everything had come in.

After a STEP file is opened or inserted, the status line now says which other kinds of information the file holds and how many of each, for example `Opened hinge · Not used from the file: joints (1), hole features (2).` Messages adds the STEP records they are written as. The model is the same as before.

- The replies of `file.insert_step` (with and without `split_to_files`) and `doc.open` have the same list as `not_used`: the kind, its name in plain words, the count, up to three record names (the most frequent first) and how many more names there are. The key is absent when there is nothing to list.
- There are 14 kinds in a fixed order, so the list is short however large the file is: joints, hole features, form features, wire harness segments, ply tables, additive manufacturing setups, process plans, requirements, point clouds, analysis models, saved views, documents, PMI items and other records. The status line names the first four kinds the file has and says how many further kinds there are.
- Each thing counts once: a joint not again by its links, a placed hole not again by its definition. Two records are one thing only when the file ties them, by a reference, a requirement by its assignment, or a document file by the product its document is. So a hole that is only defined counts beside placed ones, and a hole made in an assembly beside those of its parts. Records that belong to a kind the file has none of are counted under other records, as are records of no known kind.
- Geometry, units, contexts, styles and the file's papers (approvals, people, dates) are not listed, nor is what already has a warning of its own, such as free curves.
- The PMI is counted with the PMI reader's own rules, not with a second list of records. It is one line when the file is read without its PMI. With `pmi: true` it is left out, because the reply's `pmi` already lists each item that did not come in. The files `split_to_files` writes hold bodies only, so a split reads no PMI and lists it as not used, also with `pmi: true`.
- The command line prints the kinds as one note on stderr. It is no warning, so `--fail-on-import-warnings` goes on as before.
- A read with `body_index` lists nothing, as the rest was left out on purpose. The other import formats are unchanged. Nothing new is saved in the design. The local import cache keeps the list, so a reused import gives it too.

Closes #39233. Builds on #38945.

Changes a default: no

Test change: two lists of PMI cases are longer, and the test that damages a kept import writes the new format tag `SCSTEPI5`. No expected result changed.

### Reply before and after

`file.insert_step` of a block with a hinge, two placed holes and five records no standard names:

Before, nothing in the reply says that the file held more:

```json
{"bodies": ["Block"], "warnings": []}
```

After, the same reply also has:

```json
"not_used": [
  {"kind": "joint", "name": "joints", "count": 1, "records": ["KINEMATIC_JOINT"]},
  {"kind": "hole_feature", "name": "hole features", "count": 2, "records": ["BASIC_ROUND_HOLE_OCCURRENCE"]},
  {"kind": "other", "name": "other records", "count": 5, "records": ["VENDOR_D", "VENDOR_A", "VENDOR_B"], "more_records": 1}
]
```

`solidcraft-cli eval hinge.step` prints on stderr:

```text
hinge.step: note: not used from the file: joints (1), hole features (2), other records (5)
```

## Validation

Linux, `ci` profile. Only the new tests and the tests of the touched areas ran, not the full suites. The head is `70650b7262`. After `642aa68b14` it changes one page of the manual, where ISO's record names are held, and that a placement with a scale for each axis is no longer listed. The engine tests ran on `e480de5ff9`, which is `642aa68b14` merged with the command of #39239.

| What | Commit | Result |
|---|---|---|
| Kernel, `solidcraft-kernel-solidcore --lib` (`step_in::not_used`, `step_in::pmi`, kept imports, mapped items) | `70650b7262` | 34 passed, 9 of them new, 1 extended |
| Engine, `solidcraft-engine --lib` (`schema::insert_step`, `schema::file`, `schema::tests`, `split`, `doc_open`, PMI on open) | `e480de5ff9` | 324 passed; 2 new and 1 extended by this PR, 5 belong to #39239 |
| `cargo clippy --all-targets -D warnings`, kernel adapter and `solidcore-record` | `70650b7262` | clean |
| The same for the engine | `642aa68b14` | clean |
| `cargo fmt --check`, `cargo xtask lists`, `layers`, `mesh-decisions`, `git diff --check` | `60495a7a50` merged with #39239 | clean |
| Window, `solidcraft-ui-egui --lib` (`file_load`, `toolbar::tests`, the two status line tests) | `db3f00a035` | 158 passed, 3 ignored, 1 new |
| Window, `i18n` and `messages` tests | `db3f00a035` | 183 passed |
| Command line, `run_strict` | `db3f00a035` | 14 passed, 1 new |
| `solidcore-record --lib`, the parser (`step::p21`, dev profile) | `70650b7262` | 25 passed, 1 extended |

What the new tests check:

- One file with a hinge, a counterbored hole, a harness segment, a ply table, an additive setup, a process plan, a requirement and a point cloud gives these eight kinds, each with count 1. Its body and warnings are those of the block without them.
- Two records of a kind are one thing only when the file ties them. A joint without a pair, a hole that is only defined, a document without a file and an assignment without its requirement count beside others that have theirs. A hole in a part and one made in the assembly are two.
- A body placed with a different scale along each axis is read and not listed as unused.
- A plain part, also with approvals, people, dates, units and an unnamed camera, gives nothing.
- 100,000 records under names nobody knows give one entry with three names and the number of further ones. A name of 10,000 characters is cut.
- `docs/formats/samples/pmi-block.step` has two datums and four tolerances. Read without PMI the list says 6 PMI items. With `pmi: true` two datums and three tolerances come in, one is in `pmi.not_read`, and `not_used` is absent.
- With `split_to_files` the same sample lists its 6 PMI items as not used, with `pmi: true` too, and the reply has no `pmi`.
- `file.insert_step`, the same with `split_to_files`, and `doc.open` twice give the same list. A read with `body_index` gives none.

Checked by hand with the built command line program: the list is the same in `run --results`, in the note of `eval` and in the reply of the MCP tool `open`, there also with a reused import.

A temporary test, not part of this PR, ran the count over the 115 STEP files in the repository: 114 give nothing, the PMI sample gives its 6 PMI items. It also timed the count, which goes through the parsed records and does not read the file again. It ran on `e480de5ff9`. The times grow in line with the number of records:

| Records | 250,000 | 500,000 | 1,000,000 | reading 1,000,000 |
|---|---|---|---|---|
| points | 0.07 s | 0.14 s | 0.26 s | 0.98 s |
| each under a different unknown name | 0.24 s | 0.52 s | 1.02 s | 0.30 s |
| holes, each definition placed twice | 0.14 s | 0.30 s | 0.60 s | 0.57 s |
| documents, each tied to its file by a product | 0.16 s | 0.30 s | 0.69 s | 0.63 s |

The records in the tests are written by hand after ISO's published AP242 schema; no file from another program was read. The new messages are in English, Arabic, Chinese, German, Hebrew, Japanese, Korean and Vietnamese; no native speaker has checked the translations.

## Screenshots of the behavior (when observable)

One file, a plate with a hinge eye that also holds a hinge joint, two hole features, a wire harness segment, a setup for additive manufacturing, a process plan and a requirement. Those records were written by hand.

Before, with the published release 0.72.1: the status line and Messages say only `Opened hinge-plate`.

![Release 0.72.1 after opening hinge-plate.step: the status line and the Messages list say only "Opened hinge-plate"](images/step-import-not-used-before.png)

After: the status line names the first four kinds, and Messages lists all of them with the STEP records they are written as.

![After opening hinge-plate.step: the status line names joints, hole features, wire harness segments, additive manufacturing setups and two further kinds, and the Messages list gives the STEP records of all six](images/step-import-not-used-after.png)

![The same window without the Messages list](images/step-import-not-used-after-status.png)

The pictures after come from a window test build of `a6aacf11fc`. Its code is `db3f00a035` plus the command of #39239, which changes nothing in what an import says. The counting changed after that; the command line gives the same kinds and counts for this file with the new code. It draws with a software renderer. A test build has no window buttons and shows the version of the source tree, 0.71.0.

The command line, `solidcraft-cli eval hinge-plate.step`, prints nothing on stderr with release 0.72.1. Built from `e480de5ff9` it prints:

```text
note: not used from the file: joints (1), hole features (2), wire harness segments (1), additive manufacturing setups (1), process plans (1), requirements (1)
```

## Integration status

- Branch base: head `3023263c39` of #38945, which this PR needs. `main` was not merged in.
- #39072 changes the same PMI reader. A trial merge with its branch (`e16fdcd7aa`) has no conflicts. The PMI count calls the reader's own functions, so it follows what that PR changes in them.
