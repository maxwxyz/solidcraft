<!-- Branch: claude/pmi-surface-texture -->
<!-- Title: PMI: save a surface texture on a face of the model, list it and check it (commands only) -->

## Change

A sealing face needs "Ra 0.8, ground". Until now that could only be a note on the model, which no list or check can read. SolidCraft already has a record for such a requirement (`Indication` in `crates/geom/src/surface_texture.rs`, from #7258), but nothing saved it.

Four commands now put that record on one face of the model, on an annotation plane, beside the tolerance frames and datums:

| Command | What it does |
|---|---|
| `annotation.texture.add` | Adds a surface texture to one face. `dry_run` answers without changing the design. |
| `annotation.texture.edit` | Changes the face, the place or the whole indication, also with `dry_run`. |
| `annotation.texture.inspect` | Gives the saved record, its text, its face and its status. |
| `annotation.texture.delete` | Removes it. |

`annotation.list` has a new kind `texture`, and `annotation.plane.list` counts them.

- **The unit belongs to the value.** Ra 0.8 µm stays 0.8 µm when the design changes to inches.
- **Nothing is replaced or left out.** A filter, an areal parameter such as Sa, or another standard is refused with the reason. The rule for accepting measured values has no default: without it the call is refused.
- **A lost or split face is reported.** The texture keeps its reference and never moves to a neighbouring face. Undo finds the face again.
- **`annotation.check` finds contradictions.** Two textures on one face that ask for different values or acceptance rules of the same parameter give a finding `conflicting_texture`, and so does a lower limit above the other's upper one. To compare them, a microinch counts as exactly 0.0254 µm; the saved values stay as they are.
- **STEP:** there is no agreed form for a surface texture as data. An export with PMI lists each one under `not_written`.

This is step 1 of the design in #36560: one face, commands only. The tool and the symbol in the window, several faces, drawings and edge requirements are not part of it. The window doesn't show the textures yet.

Saved format: a list `textures` on the annotation plane, one new file in `crates/doc/src/format/pending/`. A design without textures saves its annotations as before.

Part of #36560.

Changes a default: no

### Request and reply

The sample request, on a box of 80 × 40 × 30 mm with a front annotation plane:

```json
annotation.texture.add
{"plane": 2, "controls": {"face": [10, 20, 30]}, "at": [40, 40],
 "indication": {
   "specification": {"standard": "iso_21920_1_2021",
     "lines": [{"parameter": "Ra", "tolerance": "upper", "limit_um": 0.8, "acceptance": "maximum"}]},
   "kind": "removal_required", "process": "ground"}}
```

Before: the command doesn't exist, and the list doesn't know the kind (an app built from `3617ae7c78`, which has none of this).

```text
unknown command `annotation.texture.add` (did you mean `annotation.datum.add`, `annotation.frame.add` or `annotation.plane.add`?)
invalid parameters for `annotation.list`: `kind`: unknown variant `texture`, expected one of `frame`, `datum`, `dimension`
```

After:

```json
{"kind": "texture", "id": 3, "plane": 2, "component": 0, "status": "ok",
 "text": "ISO 21920-1:2021; um; default rule=maximum; material removal required; Ra 0.8; process=\"ground\"",
 "references": [{"kind": "face", "body": "Box", "name": "F1:+z"}],
 "record": {"id": 3, "at": [40.0, 40.0],
   "controls": {"face": {"at": [10.0, 20.0, 30.0], "face": {"body": "Box", "name": "F1:+z", "origin_feature": 1}}},
   "indication": {
     "specification": {"standard": "iso_21920_1_2021",
       "lines": [{"parameter": "Ra", "tolerance": "upper", "limit_um": 0.8, "acceptance": "maximum"}]},
     "kind": "removal_required", "lay": null, "process": "ground", "all_round": false}}}
```

`annotation.texture.inspect` gives the same reply after the design is changed to inches, saved, closed and opened again.

The same request with one thing changed is refused:

| Changed | Reply |
|---|---|
| no `acceptance` | line 1 needs `acceptance`, one of maximum, sixteen_percent, median: the rule is never filled in, as another rule is another requirement |
| `"parameter": "Sa"` | line 1's `Sa` is an areal parameter (ISO 25178), which isn't supported yet: ISO 21920-1 takes Ra, Rz, Rp, Rv, Rq, Rmax, Rt, Pt, and none of them stands in for it |
| `"filter": "0.8"` in the line | line 1 takes parameter, tolerance, limit_um, acceptance, not `filter`. A filter, an evaluation length, an allowance or another condition can't be saved yet, and the texture is refused rather than saved without it |
| `"controls": {"edge": …}` | `controls` must be {face: a face}: a surface texture goes on one face, not on an edge, a dimension or several faces |

`annotation.check` after a 4 mm slot cuts the top face in two (undo gives no finding again):

```json
{"kind": "lost", "object": {"kind": "texture", "id": 3}, "plane": 2, "component": 0,
 "why": "face `F1:+z` is not found as one face",
 "fix": "pick its face again with annotation.texture.edit {texture, set: {controls}}, or delete it with annotation.texture.delete"}
```

`annotation.check` with a second texture, Ra 1.6, on the same face:

```json
{"kind": "conflicting_texture", "object": {"kind": "texture", "id": 13}, "plane": 11, "component": 0,
 "why": "it asks for Ra at most 1.6 µm (maximum rule), and surface texture 12 on the same face for at most 0.8 µm (maximum rule)",
 "fix": "change one of them with annotation.texture.edit {texture, set: {indication}}, or delete it with annotation.texture.delete"}
```

`file.export_step` with `"pmi": true` for these two:

```json
"pmi": {"datums": 0, "tolerances": 0, "dimensions": 0,
  "not_written": ["surface texture 12 on Front: STEP has no agreed form for it as data",
                  "surface texture 13 on Front: STEP has no agreed form for it as data"]}
```

## Validation

All on commit `1717078da7` (head). 14 tests are new: 2 for the saved record, 7 for the commands, the check and the STEP report, 5 for the schemas.

| What ran | Result |
|---|---|
| Document crate, filters `gdt` and `format::tests` | 114 passed, 0 failed |
| Engine crate, filters `drawing_gdt`, `annotation`, `surface_texture`, `insert_step`, `schema::file`, `step_export` and two tests of `doc.open` | 104 passed, 0 failed |
| Engine crate, general tests about commands, parameters and undo, among them `hostile_params_never_panic` and `registry_is_consistent` | 70 passed, 0 failed |
| Engine integration tests, filters `coverage_tests` and `annotation` | 14 passed, 0 failed |
| App crate, filters `annotat`, `copy_read_audit`, `model_gdt`, `joint_browser`, `pmi` | 99 passed, 0 failed, 1 ignored (a measurement) |
| App crate, tests of the texts, languages, command names and icons | 221 passed, 0 failed |
| `cargo fmt --all -- --check`, `git diff --check` | clean |
| `cargo xtask lists`, `skills`, `mesh-decisions`, `layers`, `i18n --no-registry --check`, `scripts/test-format-pending.sh` | ok |

Checked values:

- Ra 0.8 µm is 0.8 µm after changing to inches, saving and opening, and adding it is one undo step.
- All 82 records of the test table are the same after saving and opening: 8 ISO parameters with 3 acceptance rules and one or two limits (48), 6 ASME parameters in 2 units with and without a minimum (24), the other 2 symbols, 7 lays, and one with a process and the all-round mark.
- 32 µin (0.8128 µm) against 0.8 µm is a contradiction, 31.496062992125985 µin (0.8 µm) is not.
- A face cut in two by a slot, and a face cut away with a new one 5 mm lower: both are reported as lost, the saved reference stays, and undo finds the face again.
- 33 calls with something wrong or unsupported are refused with the expected reason, and the design stays as it was.

The replies above come from the app built from the same commit, asked through its control channel. The test programs and this app were built without optimisation (`opt-level=0`) for the engine and the app crates. Built that way, the app runs out of stack when it opens any design, also a plain box without annotations, so it was started with `RUST_MIN_STACK=16777216`.

Not run: the whole test suites, Clippy, the browser build and the `i18n` check of command labels against the CLI; CI does that. Opening such a design with a released version was not tried.

## Screenshots of the behavior (when observable)

None: nothing in the window changes.

## Integration status

Based on `main` at `47d91ba1d8`, which was still its head when this was checked, so there is nothing to merge.

Part of the plan in #36560. The tool and the symbol in the window come next, then several faces (after #36552) and drawings by reference (after #36566). `controls` is saved in the form tolerance frames use, so a group of faces can be added to it later.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx4aQo5wbvMCJvRe5kK
