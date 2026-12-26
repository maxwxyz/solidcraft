Title: STEP import: a part given in several states, such as folded and flat, comes in once

## Change

A STEP file can hold one part in several states: a sheet metal part folded and flat, or a casting before and after it is machined. The public practice for this ([Alternative Shapes 1.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_alt_shapes_v1.pdf), chapter 6) gives each state its own view of the same part number and revision, and marks every state but the main one with `alternative shape representation`. If the states are steps of making the part, a relation called `process state relationship` says which one comes first.

SolidCraft did not read this. Such a file came in as two parts with the same name, two rows in the parts list and the mass of both, and nothing said so. Now the main state comes in as the part, and the reply lists all states.

Part of #40823.

Changes a default: no

This is a bug fix, not a new default: nobody asked for a second part, and the mass was wrong. Files without the mark and without the relation come in as before. Designs already saved keep the parts they have. Only a new import of such a file has one part less.

What the import does now, with the file from the issue: a part `Bracket` of 1000 mm³ folded and 1600 mm³ flat, in the default material (1.29 g/cm³):

| The file | Before | Now |
|---|---|---|
| Both states, flat marked as the alternative | **2 bodies, 2 parts, 3.354 g**, no message | **1 body, 1 part, 1.29 g**, both states listed |
| The same, records in reverse order | not measured | 1 body, 1 part, 1.29 g, the same list |
| The same, entity numbers reversed | not measured | 1 body, 1 part, 1.29 g, the same list |
| Both states marked, so no main one | not measured | 1 body, 1 part, 1.29 g, and a warning |
| Two views, no mark and no relation | not measured | 2 bodies, 2 parts, 3.354 g |

"Before" is what the issue reports for `main` at 47d91ba1d8. `main` was not built again for this. The issue says that the mass counts twice but gives no grams; 3.354 g is what both bodies weigh in the last row.

`file.insert_step` and `doc.open` list the states in `representations`, the list #36644 added for the shapes of a part:

```json
"representations": [
  {"part": "Bracket", "name": "folded", "kind": "exact", "status": "used", "state": {"name": "folded", "order": 2}},
  {"part": "Bracket", "name": "flat pattern", "kind": "exact", "status": "left_out", "state": {"name": "flat pattern", "order": 1}}
]
```

`state.name` is what the file calls the state. `state.order` is its place among the steps of making the part, from 1. Either is missing when the file does not give it.

Decisions for review:

- **One list, not two.** `representations` got one field, `state`. A part given in one state has no `state`.
- **No mark says which state is the main one:** the state the assembly places comes in. Without an assembly it is the first in the file (by entity number, also when the file gives an order), and a warning says so.
- **An assembly keeps every part it places.** If it places both states, both come in. If it places only another state than the main one, that one comes in, and a warning says so.
- **The relation alone is enough** to make two views states of one part. Two views of a part number with neither the mark nor the relation stay two parts.
- **A main state that cannot be read** is replaced by the next one, with a warning, so the part is not lost.
- **The name of a state** is taken from the first of these that tells the states apart: the name of the shape, the description or the id of the view, the name of the body.
- **`body_index`** still counts the bodies of every state, so existing numbers stay valid. A state left out can be read by its number.
- **Saved designs** keep the states they hold. The product tree they already store shows which ones, so the file format does not change. A design that holds only the casting, because the machined part could not be read then, keeps the casting.
- **Update Links** on a changed STEP file uses the new rule, so a linked file can go from two parts to one.
- **Assemblies in two views**, such as assembled and exploded, still come in as two assemblies. Bringing another state in and the export are later steps of the issue.

The rule is in `solidcore/crates/solidcore-step/src/state.rs`. The import uses it in `crates/kernel-solidcore/src/step_in/mod.rs`.

## Validation

All on the code of commit eb8280ae87. The tests of `solidcore-step`, `solidcraft-kernel-solidcore` and `solidcraft-doc` ran one or two commits earlier; only test files of other crates changed after them.

Tests that ran:

- `solidcore-step`, all: 469 passed, 2 ignored. Nine of them are the new `state_tests.rs`.
- `solidcraft-kernel-solidcore`, everything in `step_in`: 347 passed, 6 ignored.
- `solidcraft-engine`, STEP import, insert and components: 124 passed.
- `solidcraft-engine`, imports, linked components, saved designs, split into files, file schemas and hostile parameters: 1033 passed, 11 ignored.
- `solidcraft-doc`, imports and their parallel reading: 85 passed, 2 ignored.

Checks that ran clean: `cargo fmt --all --check` here and in `solidcore/`, Clippy with `-D warnings` for the five crates touched and `solidcraft-doc`, with their tests (and for `solidcraft-kernel` without solidcore), `cargo xtask` `layers`, `lists`, `mesh-decisions`, `app-geometry`, `raw-files` and `package-includes`. On e1a5aa97e1, one test file earlier: `cargo xtask` `maths-copies`, `skills`, `licences --check`, `ui-text-ids` and `assets`, and in `solidcore/` the panic-site list and `cargo xtask layers`.

The table was measured with `solidcraft-cli` built from this code: `file.insert_step`, then `inspect.measure` and `assembly.bom`. `doc.open` gives the same list, 1 body and 1.29 g. Expected: 1000 mm³ x 1.29 g/cm³ = 1.29 g, and 2600 mm³ x 1.29 g/cm³ = 3.354 g.

Also covered by tests, with cubes of 1000 mm³ (machined) and 1728 mm³ (cast) as the two states of one part:

- two products of the same number without a mark stay two parts, 2728 mm³
- an assembly with two machined and one cast part keeps all three, 3728 mm³; one with two cast parts only has those, 3456 mm³
- a machined part that cannot be read is replaced by the casting, and by the casting's mesh if that cannot be read either
- a design holding both states still has 2 bodies and 2728 mm³ after it is saved, opened and rebuilt; the same file inserted again gives 1 body
- Update Links on a file that now marks its states gives 1 body, 1000 mm³
- each number of `body_index` still reads a body, those of the state left out too

The older design in that test is made with today's build: a file without the marks is imported, which gives the two parts older versions made, and the marked text is then put in its place. No design saved by an older version was opened.

Not run: the full test suite, the browser build, and files from other CAD systems.

## Screenshots of the behavior (when observable)

None. No dialog or button changes. The difference is one part less in the browser, one row in the parts list, the mass, and the reply shown above. The app was not built for this change.

## Integration status

Built on cd5396f90a, which is on the work for #36644 (#40762) at 92c71b2d34, on `main` at 47d91ba1d8. It also contains the fix for the review of #40762 (82c9affd32): both use the same way to leave a shape out and to keep what a saved design holds. #40762 should go in first. Not merged with a newer `main`.

No design format change. No line of a test that is in `main` was changed. In the tests of #40762 nothing changed either.
