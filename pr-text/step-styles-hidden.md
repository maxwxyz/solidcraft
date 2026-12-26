Title: STEP: export hidden bodies as hidden, and let an overriding style win on import

## Change

When you hide a body and export the design to STEP, the person who opens the file sees the body: SolidCraft wrote it as a visible one and said nothing. The other way round, a file that gives a body a second colour to replace the first opened in the first colour, because SolidCraft kept the style with the lower record number.

This is steps 1 and 2 of [STEP: keep the colour of one placed part, and export hidden bodies as hidden](https://github.com/tangency-labs/solidcraft/issues/40822). Steps 3 to 5, the colour and visibility of one placed part, are not in it.

Part of #40822

**Import**

- An overriding style (`OVER_RIDING_STYLED_ITEM`) replaces the style it names on the same item, wherever the two records are in the file. Its colour, colour name and transparency count. If only the replaced style was hidden, the body is shown.
- An overriding style without a surface colour, for example one for the lines, leaves the surface colour as it is.
- The colour of a face wins over the colour of its body, and the colour of a body over the colour of its part. The colour of a part, on its shape representation, was not read before.
- Reading a file with a hidden body in a part that is placed several times hides the body at every place. Before, only the first one was hidden.

**Export**

- STEP files written by SolidCraft now list the hidden bodies in one `INVISIBILITY` record, as the CAx-IF recommended practices for model styling and organization describe it. A body without a colour gets a style that states none (`NULL_STYLE`), because the record has to name a style. SolidCraft reads such a file back with the same bodies hidden.
- The reply has the number of hidden bodies as `hidden_in_file`, and the status line in the window shows it. Someone who does not want to send these bodies sees that they are in the file.
- "Visible bodies only" (`visible_only`) still leaves hidden bodies out. The flat file, one product per body, a list of `bodies` and a file with PMI treat them alike.
- An assembly file holds a component's body once for all placements of the component. The body is hidden in the file when every placement hides it. If only some do, it is written visible, and a warning names it and the count.
- A design without hidden bodies gives the same file as before, byte for byte.

IGES files and the export with `writer: "cadmpeg"` are unchanged: hidden bodies are still visible there.

Changes a default: no

The hidden bodies were in the file before and still are. Only their state, which was lost without a message, is now kept, as the OpenUSD export already does. `visible_only` stays off by default.

Test change: the tests of the STEP writer build its `ExportBody` field by field, so each of them now names the new field (`hidden: false`). No expected value changed.

## Validation

The last commit with code is `32be19a334`. What ran on an earlier one says so. All on Linux.

Two small designs and one file, exported by the command-line program and read back by it. "Before" is a build without this change.

| | Expected | Before | After |
|---|---|---|---|
| File with a red style (`#178`) and a blue one that overrides it (`#186`): colour of the body | blue | red, `#ff0000` | blue, `#0000ff` |
| Plate 40 × 30 × 10 mm and a hidden pin ⌀10 × 20 mm, read back: bodies shown and hidden | 1 and 1 | 2 and 0 | 1 and 1 |
| Volume of the two, read back | 40 × 30 × 10 + π × 5² × 20 = 13570.796 mm³ | 13570.796 mm³ | 13570.796 mm³ |
| Reply of that export | the count | no count | `hidden_in_file: 1` |
| The same design with nothing hidden | the same file | 13446 bytes | the same 13446 bytes, apart from the file's name in the header |
| The same design with `visible_only` | 1 body, no count | 9613 bytes | 9613 bytes |
| Component placed twice, hidden at one place | visible, with a warning | visible, no message | visible, "Pin body: hidden in 1 of the 2 placements of its component: written shown, as the file gives a component's body one visibility" |
| Component placed twice, hidden at both | hidden at both after reading back | visible at both | hidden at both, `hidden_in_file: 1` |

The same with GD&T: a block with a datum and a hidden pin, exported with `pmi`, with a provenance stamp and as AP242 edition 3 and 4. Each reply has `hidden_in_file: 1`, and each file read back has the pin hidden and the datums it was written with.

New tests:

- `solidcore-step`: one `INVISIBILITY` lists the hidden bodies of all products, with a colour and without one. The file that shows every body has neither this record nor a null style.
- `solidcraft-kernel-solidcore`: an overriding style wins for both orders of the records and in a chain, a face colour wins over the body's and that over the part's, and an overriding style shows the body again that only the replaced one hid. A hidden solid and a hidden surface go out and come back hidden, with and without a colour, the solid with the same volume.
- `solidcraft-engine`: a visible and a hidden body written with `file.export` and `file.export_step`, as one product per body, with named faces and from a list of bodies, and read back, `visible_only`, and the same bytes once the body is shown again. A component placed twice, hidden at one place and at both, read back with `file.insert_step` and `doc.open`. The reply's schema has the new field.
- `solidcraft-ui-egui`: the status line after an export with a hidden body.

What ran:

- `solidcraft-engine --lib`, the tests with import, step, export, visib and occurrence_tests in the name: 1260 passed.
- `solidcraft-ui-egui --lib`, the File menu, opening and exporting files and the translations: 387 passed. `solidcraft-mcp --lib`, export, step and schema: 32 passed.
- `cargo clippy --all-targets -- -D warnings` on the eight app crates that changed or use the change: clean.
- On `9c4e141413`, before the last commit, which changes how the import hides bodies and the wording of the status line: `solidcraft-kernel-solidcore --lib step_` 391 passed and `step_export_bytes` 2 passed, which compares STEP files byte for byte with the stored ones. `solidcraft-io --lib` 1604 passed. `solidcraft-engine --test integration`, every schema test 839 passed, and those with step or export in the name 58 passed.
- On `db32bfeba9`, in `solidcore/`: `solidcore-step --lib` 452 passed, its test `write_signed_volume` 18 passed, clippy with `-D warnings` clean.
- `cargo fmt --all --check` and `cargo xtask` `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `wasm`: passed. `kernel-cases --coverage` passed on `9c4e141413`.

The `solidcraft-ui-egui` tests ran without optimisation to fit the memory of the machine.

## Screenshots of the behavior

A plate with a motor and a pin under a cover. The cover is hidden, and the design is exported with File › Export › CAD & 2D › STEP. The status line says that a hidden body is in the file:

![The design with the hidden cover and the status line after the export](step-styles-hidden-export.png)

The exported file, opened again. Before, the cover is back and hides the motor and the pin:

![Before: the cover is visible](step-styles-hidden-before.png)

After, the cover is in the file and hidden, as it was in the design:

![After: the cover is hidden](step-styles-hidden-after.png)

The file from the first row of the table, with the overriding blue style. It opened in red before:

![The block in the colour of the overriding style](step-styles-hidden-colour.png)

## Integration status

Based on `main` at `47d91ba1d8` (25 December 2026).

- [#40838](https://github.com/tangency-labs/solidcraft/pull/40838), for [#39234](https://github.com/tangency-labs/solidcraft/issues/39234), changes the same places: `crates/engine/src/cmd/file.rs`, `crates/engine/src/schema/file.rs`, `crates/ui-egui/src/toolbar.rs` and `docs/book/src/guide/files.md`. Both use one field, `hidden_in_file`. Its note says that hidden bodies will be visible in the file, which is no longer true for STEP with this change. Whichever lands second keeps the field of the other and adjusts the note.
- [#40233](https://github.com/tangency-labs/solidcraft/pull/40233), the curves of sketches in STEP and IGES files, conflicts in three places of `crates/engine/src/cmd/file.rs` and one of `docs/book/src/guide/files.md`. Both sides are kept: `hide_bodies` marks the state that `written.world` returns, and `hide_component_bodies` the painted state of an assembly. One more place merges without a conflict and still needs the call: in `export_to_stamped`, the branch for a file with curves writes the bodies too, so it has to call `hide_bodies` for STEP and pass on the count. Without it, a flat STEP file with sketch curves would show its hidden bodies.
- A style that colours or hides one placed part (`CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM`) is not read or written yet, and a colour on a whole assembly is not read. Both were so before.
