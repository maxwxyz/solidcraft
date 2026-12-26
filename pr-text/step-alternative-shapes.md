Title: STEP import: a part given as an exact shape and a named mesh comes in once, so its mass no longer doubles

## Change

A STEP file can hold one part several times: as an exact solid to work with, and as a mesh for programs that only show it. The public practice for this ([Alternative Shapes 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_alt_shapes_v1.pdf)) marks every shape but the main one with the attribute `alternative shape representation` and gives it a name such as `LOD_1`.

SolidCraft did not read this mark. Such a part came in as two bodies in the same place, its mass counted twice, and nothing said so. Now one shape comes in, and the reply lists all of them.

Part of #36644.

Changes a default: no

This is a bug fix, not a new default: nobody asked for a second copy of the part, and its mass was wrong. Files without the mark come in as before. Designs already saved keep the bodies they have. Only a new import of a marked file has one body less.

What the import does now, with a 10 mm cube in the default material:

| The file has | Before (0.71.0) | Now |
|---|---|---|
| Exact cube only | 1 body, 1.29 g | 1 body, 1.29 g |
| Exact cube and mesh marked as alternative `LOD_1` | **2 bodies, 2.58 g**, no warning | **1 body, 1.29 g**, both listed in `representations` |
| Exact cube and mesh linked to it | 1 body, 1.29 g | 1 body, 1.29 g |
| Exact cube and mesh, nothing says they belong together | 2 bodies, no warning | 2 bodies, 2.58 g, and a warning |
| Two meshes, the second marked `LOD_2` | not measured | 1 mesh body of 1000 mm³, the main one |

`file.insert_step` and `doc.open` list the shapes of such a part:

```json
"representations": [
  {"part": "Part", "name": "Part", "kind": "exact", "status": "used"},
  {"part": "Part", "name": "LOD_1", "kind": "tessellated", "status": "left_out"}
]
```

`name` is what the file calls the shape. The key is missing when the file marks nothing.

The warning for a mesh and a solid that are not tied together:

> part 'Block' came in as an exact body and a mesh body, and both count towards its mass; if they show the same shape, delete one of them

Both bodies stay in that case, because a part can really be made of an exact and a scanned region.

Decisions for review:

- **Exact before mesh.** If the file calls the mesh the main shape and the exact one the alternative, the exact one still comes in, and a warning says so.
- **A shape that cannot be read** is replaced by the part's next one, so the part is not lost.
- **`body_index`** still counts every body in the file, so existing numbers stay valid. A mesh chosen by its number comes in, even if it is an alternative.
- **Saved designs** keep the STEP text and read it again. The product tree they already store shows whether they were made with both bodies, so the file format does not change. They now show the warning above when they are opened.
- **Update Links** on a changed STEP file uses the new rule, so a linked part can go from two bodies to one.
- Alternative *parts*, such as a sheet metal part folded and flat, are separate parts in the practice and are left as they are.

The rule is in `solidcore/crates/solidcore-step/src/alternative.rs`. The import uses it in `crates/kernel-solidcore/src/step_in/mod.rs`. Export is not part of this pull request.

## Validation

All on commit 92c71b2d34. The "Before" column is from SolidCraft 0.71.0, as measured in the issue.

Tests that ran:

- `solidcore-step`, all: 460 passed, 2 ignored. Nine of them are the new `alternative_tests.rs`.
- `solidcraft-kernel-solidcore`, everything in `step_in`: 339 passed, 6 ignored.
- `solidcraft-engine`, `step_import` and `insert_step`: 52 passed.
- `solidcraft-engine`, imports, linked components, saved designs, split into files and the file schemas: 1018 passed, 11 ignored.
- `solidcraft-doc`, imports and their parallel reading: 85 passed, 2 ignored.

Checks that ran clean: `cargo fmt --all --check`, Clippy with `-D warnings` for the six crates touched with their tests (and for `solidcraft-kernel` without solidcore), `cargo xtask` `layers`, `lists`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `package-includes`, `skills`, `licences --check`, `ui-text-ids` and `assets`, and in `solidcore/` the panic-site list and `cargo xtask layers`.

Expected and measured:

- 10 mm cube: 1000 mm³ at 1.29 g/cm³ is 1.29 g. Measured 1.29 g for the exact cube alone and with a marked mesh, 2.58 g for the pair that is not tied together. The same for `file.insert_step` and `doc.open`.
- The same cases in inches, a cube of side 1 in: 25.4³ = 16387.064 mm³, once.
- A pin of ⌀20 x 30 mm, exact and marked `LOD_1`, placed twice: one row with count 2 in the bill of materials. 2 x 9424.778 = 18849.556 mm³, measured 18849.556 mm³.

Also covered by tests:

- a mark that points at nothing, at the wrong entity or has another name is ignored
- a shape marked as an alternative of itself, and a part whose shapes are all marked, keep one body
- an exact shape that cannot be read is replaced by `LOD_1`, and by `LOD_2` if that cannot be read either
- a design holding both bodies still has 2 bodies and 2000 mm³ after it is saved, opened and rebuilt; the same file inserted again gives 1 body
- Update Links on a file that now marks its mesh gives 1 body

The older design in that test is made with today's build: a file without the mark is imported, which gives the two bodies 0.71.0 made, and the marked text is then put in its place. No design saved by 0.71.0 itself was opened.

Not run: the full test suite, the browser build, `cargo xtask shared` (stopped after 400 seconds while still compiling), and files from other CAD systems.

## Screenshots of the behavior (when observable)

None. No dialog or button changes. The second body lay exactly in the place of the first, so the picture is the same; the difference is one body less in the browser, half the mass, and the reply shown above. The app was not built for this change.

## Integration status

Built on 956dcd56dc, on `main` at 47d91ba1d8. Not merged with a newer `main`.

#40678, #38945 and #39072 are open and touch the same files. They were not read or merged here. The places most likely to conflict are `StepInserted` and its three constructors in `crates/engine/src/cmd/file.rs`, and the warnings in `crates/kernel-solidcore/src/step_in/mod.rs`.

No design format change. No line of an existing test was changed.
