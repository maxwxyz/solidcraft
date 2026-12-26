# A design can still say what its STEP file held that was not used

## Change

After a STEP import SolidCraft says which kinds of information in the file it did not use, such as hole features, joints or requirements (#40678). That message is shown once. A design that is saved and opened again a week later says nothing about it, and in an assembly nobody can see which part a requirement or a tolerance belonged to.

The new command `inspect.unused_step_data` ("Unused STEP Data") answers this at any time, for scripts, the command line and MCP. An import keeps the text of its STEP file in the design, and the command reads that text again when it is asked. So nothing new is saved, designs that already exist can be asked too, and opening a design takes no longer than before.

For each import the reply has the feature, its name, the source file and:

- `parts`: each part of the file something belongs to, with the names its bodies have in the design now. `not_used` belongs to the part as a whole, `on_faces` to some of its faces, edges or corners. Every entry has the kind, the count and the names of the STEP records, as in the import's own list.
- `not_used`: what the file ties to none of its parts, or to several of them. Nothing is guessed.
- `note`: why there is no list. A file read through cadmpeg is kept as bodies without its text, and the reply says that.

The designs that `split_to_files` writes keep a STEP text with the shapes only, so they list nothing. There the import's reply is the only place that says it. PMI is listed also when it was read with `pmi: true`, because the design does not record how its file was read.

`feature` asks for one import, `body` for the part one body was read from. A placed copy's name stands for the body it shows, as in the other commands.

**How a thing finds its part.** The references in the file decide. A hole or a tolerance points to its part itself, over any number of records. A requirement, a ply table or a scan is tied to its part by another record that points to both, for example the requirement's assignment. What points to a thing tied that way, such as a note on a document, goes with it. What leads to several parts, or to none, stays with the file. Names are not compared, and a list that a thing merely shares with a part (an approval, a layer, a category, a style) does not tie them.

The records and the kinds are those of the import's list, from the same count, so both always agree. The command only reads. In the window it runs on a copy of the design, so the window does not wait for it.

Part of #39239, its first step. Builds on #40678.

Changes a default: no

Test change: the changed test lines come from #40678. Two lists of PMI cases are longer, and the test that damages a kept import writes the new format tag `SCSTEPI5`. No expected result changed.

### Reply before and after

A file with a plate that has two holes and a requirement, a pin with a flatness tolerance on one face, and one record no standard names. The design was saved, the STEP file moved away and the design opened again.

Before, there is no such command, and `doc.open` of the saved design does not say that the file held more.

After, `inspect.unused_step_data` without parameters:

```json
{"imports": [{
  "feature": 7, "name": "Untitled", "file": "arm.step",
  "parts": [
    {"part": "Plate", "bodies": ["Plate"], "not_used": [
      {"kind": "hole_feature", "name": "hole features", "count": 2, "records": ["BASIC_ROUND_HOLE_OCCURRENCE"]},
      {"kind": "requirement", "name": "requirements", "count": 1, "records": ["PRODUCT_RELATED_PRODUCT_CATEGORY"]}
    ]},
    {"part": "Pin", "bodies": ["Pin"], "on_faces": [
      {"kind": "pmi", "name": "PMI items", "count": 1, "records": ["FLATNESS_TOLERANCE"]}
    ]}
  ],
  "not_used": [{"kind": "other", "name": "other records", "count": 1, "records": ["VENDOR_NOTE"]}]
}]}
```

The design was saved by a program built from `db3f00a035`, before the command existed. The same file read through cadmpeg:

```json
{"imports": [{
  "feature": 9, "name": "arm", "file": "arm.step", "parts": [],
  "note": "the design keeps the bodies of `arm.step` and no STEP text, as for every file read through cadmpeg: what else the file holds cannot be listed"
}]}
```

## Validation

Linux, `ci` profile, on `4c33a3f657` unless a line says otherwise. The commit after it changes one page of the manual. Only the new tests and the tests of the touched areas ran, not the full suites and not the wasm build.

| What | Result |
|---|---|
| Kernel, `solidcraft-kernel-solidcore --lib` (`step_in::not_used`, `step_in::not_used_parts`, `step_in::pmi`, kept imports, mapped items, surface models) | 46 passed, 6 of them new, 1 extended |
| Engine, `solidcraft-engine --lib` (`unused_step_data`, the checks over every command, `split`, `doc_open`, PMI on open) | 982 passed, 1 ignored, 5 new |
| Window, the reading commands that run on a copy, on `a6aacf11fc` | 6 passed |
| Window, messages in every language, the assistant's commands and the command search, on `a6aacf11fc` | 211 passed, 1 ignored |
| `cargo clippy --all-targets -D warnings` for the kernel adapter and the engine | clean |
| The same for the kernel interface, the router and the window, on `e480de5ff9` | clean |
| `cargo check` of the kernel router without a kernel, tests included, on `e480de5ff9` | clean |
| `cargo fmt --check`, `cargo xtask lists`, `layers`, `mesh-decisions`, `git diff --check` | clean |

What the new tests check:

- A thing goes to the part its references lead to, or to the part another record ties it to. What leads to two parts or to none stays with the file, and a shared list ties nothing.
- What points to a tied document goes with it, over more records, a property and a ring; between documents of two parts it stays with the file. With the earlier code this test, the requirement written in parts and the surface model below fail.
- PMI of a part is listed on its faces.
- A surface model with a closed shell and one or two open ones gives the bodies the import reads from it.
- Chains and rings of records come to an end.
- A design saved and opened again gives the list without its STEP file. A body is found by its new name and by a placed copy's. An import of one body gives its part only. An import without a text, a damaged text and a file with more parts than the reply holds are answered with a note or a count, not with an error.

Large files, with the command line program built from this code. The files hold the two parts above and as many unknown records, each of which refers to a part and to another such record. Times are for the whole program run, the middle one of three:

| Unknown records | STEP file | opening the design | opening it and asking |
|---|---|---|---|
| 250,000 | 11.6 MB | 0.07 s | 0.86 s |
| 500,000 | 23.2 MB | 0.11 s | 1.92 s |
| 1,000,000 | 46.6 MB | 0.19 s | 4.24 s |

So the text is read only when the command asks for it, and the time grows in line with the number of records. A temporary test, not part of this PR, had chains in which each document is tied only by the one before it: 50,000, 100,000 and 200,000 of them took 0.8 s, 1.7 s and 3.6 s.

The records in the tests are written by hand after ISO's published AP242 schema; no file from another program was read. The new messages are in English, Arabic, Chinese, German, Hebrew, Japanese, Korean and Vietnamese; no native speaker has checked the translations.

## Screenshots of the behavior (when observable)

The window looks the same as before; the command answers scripts, the command line and MCP.

## Integration status

- Branch base: `70650b7262`, the corrected head of #40678, which this PR needs. It is merged in, as are that PR's earlier heads. `main` was merged in once, for two names added to one list.
- Not part of this step: writing the kept data back to STEP. That needs an answer to the first question in #39239.
- Next step: a line in the part's Properties that leads to this list. There is no window yet that could show it, so this PR has the command only.
