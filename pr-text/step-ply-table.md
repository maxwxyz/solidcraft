STEP import: list the plies of a composite part, with material, thickness and angle

Part of #36640

## Change

A composite part is made of thin layers of fibre material, called plies. How they are stacked decides how strong the part is: which ply comes where, of what material, how thick, and at what angle its fibres run. A STEP file can say all of this in a table beside the shape. Until now SolidCraft imported the shape and said nothing about the table.

Now an import lists it. `file.insert_step` and `doc.open` reply with it in `file_layups`. The new command `inspect.layups` gives the same list for an open design, for one body or for all:

```json
{"command": "inspect.layups", "params": {"body": "washer"}}
```

The reply, shortened to the first ply and the first area. The file was written by hand for this check:

```json
{"parts": [{
  "part": "washer", "bodies": ["washer"], "source": "file",
  "tables": [{
    "name": "ply table", "kind": "plies", "layers": 4, "thickness": 0.5,
    "plies": [{
      "layer": 1, "name": "Ply 1", "kind": "ply", "thickness": 0.125, "angle_deg": 0.0,
      "material": {"name": "Carbon tape", "number": "M-1"},
      "reference": {"name": "rosette", "kind": "frame", "origin": [0, 0, 0], "direction": [1, 0, 0], "normal": [0, 0, 1]}
    }]
  }],
  "areas": [{
    "name": "Hole edge", "kind": "no_splice_area", "extent": "area", "table": 500, "layer": 2, "ply": 2104,
    "places": [{"name": "hole", "geometry": ["CARTESIAN_POINT"], "point": [5, 0, 0]}],
    "documents": [{"number": "DOC-7", "name": "Splice rules"}]
  }],
  "counts": [{"what": "plies", "stated": 4, "read": 4}]
}]}
```

Lengths are in mm and angles in degrees.

What the list has:

- **Plies in their order**, from the base surface outwards: name, material, thickness, angle, and the direction the angle starts from. An angle means nothing without that direction.
- **Zone tables**: the plies found in one zone of the part, where others have dropped off.
- **Areas, lines and points with a rule**, such as "no splice here": their kind, the table or ply they belong to, their place, and the number of the document that specifies them. SolidCraft never opens the document.
- **What is wrong**, in `findings`: a break, loop or fork in the chain of layers, an angle without its direction, a material without a name, a stated count that differs from what was read, a kind of table that is not read yet.

What it does not do:

- **The model stays as it is.** Nothing new is saved in the design. The list is made from the STEP text that the design holds already.
- **A mirrored part gets a message and no table.** Its angles turn the other way, and no rule for that is settled yet. If the design has the part and its mirror image, the part keeps its table.
- **The values are the file's.** They are not compared with the shape, or with what the design changes later.

Two warnings of the import change, because the list has what they are about:

- Every ply was called a product that is "not reachable from any top-level product". A ply is no lost assembly part. A ply with a solid of its own is still named there.
- A ply's thickness and angle and the stated counts were called properties that are "skipped". Other properties of a ply are still named.

**Decisions to look at**

- The list has one entry per part and names the bodies of that part. A part placed ten times is listed once.
- Points and directions are in the part's coordinates in the file, not in the design's. A copy that is turned keeps the same list. Showing turned directions belongs to the later step that draws them in the view.
- Plies side by side in one layer share its number and count once in the thickness of the table.
- Where a chain forks, the list ends and says so. It does not guess which way is right.
- One file gives at most 100,000 rows. Past that the list says that the rest is left out. Lists of one ply or part, such as its directions or documents, have limits too, so a small file that repeats its records cannot use up time or memory.

**Not in this change:** outlines and directions in the view, percentage tables, the shape of cores, and writing the table back.

**Where the code is.** The reader is `solidcore-step`'s `layups` module, with plain result types in `solidcore-record`. The kernel adapter ties each layup to the bodies of its part, and the engine adds what the design did with them. `docs/step-import.md` has a section on it.

Changes a default: no

## Validation

Unless a line says otherwise, this ran on `5547d46d89`, the last commit with code, on Linux.

**Six runs through the command line.** Each file is a washer of 3534.29 mm³, imported with `file.insert_step`:

| Run | Expected | Reply |
|---|---|---|
| Four plies at 0°, 45°, −45° and 90°, 0.125 mm each | 0.5 mm, in this order | 0.5 mm; 0, 45, −45, 90 |
| The two middle plies swapped | the list changes | 0.5 mm; 0, −45, 45, 90 |
| Stated count 5, and ply 3 without a direction | two messages | `count_differs`: "the file states 5 plies, and 4 were read"; `angle_without_reference` on ply 3 only |
| The last layer leads back to the first | a message and no sum | `broken_chain`: "the chain comes back to "L1" (#1000), so it has no end"; no thickness |
| The first file, with the body mirrored in SolidCraft | a message for the image, the table for the original | `mirrored_part` names `washer (2)`; `washer` keeps its four plies |
| The same washer without a layup | no list | no `file_layups` |

The washer has the same volume (3534.291735 mm³), area, faces and edges with the layup and without it.

**Tests**

| What | Result |
|---|---|
| `solidcore-step`, `layups` | 26 passed |
| `solidcore-record`, `step` | 87 passed |
| `solidcraft-kernel-solidcore`, `step_in` | 337 passed, 6 ignored |
| `solidcraft-engine`, test target `integration`, filters `layups holes_tests schema file_tests step` | 896 passed |
| `solidcraft-ui-egui`, `copy_read_audit control_job` | 33 passed |

The tests for broken input cover a loop, a fork and a gap in the chain, every entity left out in turn, every reference left dangling in turn, more than 100,000 layers, long lists that many plies share, values too large for a number, and a `NAN`. The last is no number in a STEP file, so such a file is refused as a whole.

`hostile_params_never_panic` passed with the new command on `be29615c11`. It was not run again, and the command's own code has not changed since.

**Checks**

- Clippy with `-D warnings` on all targets: `solidcore-step` and `solidcore-record`; `solidcraft-kernel-api`, `solidcraft-kernel`, `solidcraft-kernel-solidcore` and `solidcraft-engine`.
- `cargo fmt --check` in both workspaces, and `cargo xtask` with `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `assets`, `icons`, `licences --check`, `i18n --check` and `kernel-cases --coverage`: no findings.

**Not run:** `cargo xtask ci` as a whole, the full test suites, the wasm check, and files from real design offices. All test files are written by hand after the published schemas.

## Screenshots

None: nothing changes in the window. The list is a reply of a command, shown above.

## Integration status

- Built on `d2bc343981`, which is main at `a72450a30b` with an empty commit. Not merged with a newer main.
- It does not build on #40831, the list of record names, and merges with it (`245dec5f04`) without a conflict. Once #40831 has landed, the lines of the layup records in `xtask/step-records.txt` follow.
- The list of holes in #40815 touches the same places. Both add a field to the import's reply and a section to `docs/step-import.md`. Whichever lands second has small conflicts to resolve. `units::angle_rad` and `Reader::own_representations` are the same in both.
- #40678 lists what an import does not use, ply tables among it. When both have landed, a table that is read here no longer belongs there.
