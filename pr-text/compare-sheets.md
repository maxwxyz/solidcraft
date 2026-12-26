Drawings: a new command names every difference between two revisions of a sheet

Part of #39285.

## Change

You get revision B of a drawing and want to know what is different from revision A before you order the part. Until now you had to lay both sheets side by side and look. The new command `drawing.compare` compares a sheet of the open drawing with an older one and lists every change by name.

The example of the issue is a 60 × 40 mm plate with a hole. In revision B the hole is ⌀8 instead of ⌀6, the width dimension stands 5 mm higher, and there is a new note:

```json
{"command": "drawing.compare", "params": {"with": {"path": "rev-a/bracket.sc"}}}
```

| What | Reply |
|---|---|
| the hole in view 1 | view `changed`, 1 line removed, 1 line added (a whole circle is one line) |
| the diameter dimension | `changed`, was "⌀6", is "⌀8" |
| the note | `added`, "Deburr all edges" |
| the width dimension | `moved`, 5 mm; its value 60 is the same, so it is not "changed" |

Without `with` the sheet is compared with the last saved state of its own file. `with` names another design file or drawing file, and in it the drawing and the sheet if there are several.

**How it compares**

- Objects are paired by kind and id. Two drawings that share no id are paired by kind, then by equal text or equal look, then by place.
- What an object says, where it stands and its lines are compared one after the other. A view that moved is one move, and its lines are compared after the move is taken out. What is drawn for a view and went along with it is not listed.
- Lines are compared as whole lines. One that is cut into other pieces, but looks the same, is no change. Two lines are the same if every point of each is within 0.02 mm of the other on paper (`tolerance_mm`, 0.001 to 1).
- What one of the two sheets can't draw is listed in `not_compared` with the reason, never as removed or added. The same goes for the views of a design with features that fail to rebuild in one of the two files.
- A shaded picture counts as equal only if it is provably the same: same triangles, colours and view. Otherwise it is in `not_compared`. No pixels are compared.
- Sheets of two sizes are laid on each other at the lower left corner, and the reply says so.

**What stays untouched:** the older design is read into a session of its own. Its file is not written, it does not join the open design, and there is no undo step.

**Limits:** a file that is no design, is cut short or damaged is refused with a message. So is an older sheet that takes more than 120 s to draw, and a pair of sheets with so many lines close together that comparing them would take too long.

**Decisions to look at**

- A dimension that changed its value and moved as well is one row, `changed`, with the move beside it. The issue asks for one name per change. In the example ⌀8 also stands 1 mm further out than ⌀6, as its text follows the larger circle.
- `view` is the id of the view, as in the other drawing commands. Its number on the sheet is beside it as `view_number`.
- The title block prints the name of the design's file. Two revisions saved under different file names therefore have one more row, `title_block`, with both names. It is a difference on paper, so it is listed.
- An older sheet that takes too long is refused as a whole, as a sheet drawn halfway would report what is missing as removed.

**Where the code is:** the comparison of lines is in solidcore's `cad-geom` (`line_changes`), as it is geometry. The comparison of two sheets is in `solidcraft-geom` (`paper::compare`) and knows nothing of files. The command reads the older design and puts the result into words.

**Not in this change:** the marked sheet as PDF or SVG and the window (steps 3 and 4 of the issue).

Changes a default: no

## Validation

The example of the issue, built and compared with the command line, both files saved as `bracket.sc` in two folders:

| | Expected | Measured |
|---|---|---|
| Rows | 4 | 4: 2 changed, 1 moved, 1 added, 0 removed |
| View 1 | the circle | 1 line removed, 1 line added |
| Diameter dimension | ⌀6 → ⌀8 | was "⌀6", is "⌀8" |
| Width dimension | moved 5 mm, value 60 not changed | `moved`, 5.0 mm |
| Note | added | `added`, "Deburr all edges" |
| Revision A against itself, saved and opened again | no difference | `identical: true`, no rows |
| SHA-256 of the older file before and after | equal | equal |
| Revision B saved as `bracket-B.sc` | one more row for the title block | `title_block`, "bracket" → "bracket-B" |

**Tests** on Linux, at `5aaf364d8c`, the app crates with the project's `ci` profile. Focused on what the change touches, not the whole suite:

| Tests | Passed | Failed |
|---|---:|---:|
| `cad-geom` | 640 | 0 |
| `cad-mesh` | 8 | 0 |
| `solidcraft-geom`: `paper` | 101 | 0 |
| `solidcraft-engine`: `drawing`, `cmd::file`, `command::tests`, `hostile_params` | 2138 | 0 |
| `solidcraft-engine`: `schema::`, the length field list | 411 | 0 |

New in existing test files: nine tests of the command in `drawing_tests.rs` (the example, a sheet against itself after saving and opening, a moved view, what the older file can't draw, a shaded picture, sheets of two sizes, unrelated drawings, a drawing file, hostile files and settings), and those of the scenes, the lines and the meshes in `paper_tests.rs`, `line_changes.rs` and `cad-mesh`.

**Checks** at `5aaf364d8c`

- `cargo xtask`: `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes`, `i18n --check`, `kernel-cases --coverage`, `wasm` (61 crates): no findings.
- Clippy with `-D warnings`, all targets: `cad-geom`, `cad-mesh`, `solidcraft-geom`, `solidcraft-engine`: no findings. `cargo fmt --check` in both workspaces: clean. solidcore's panic site check: no new site.

## Screenshots of the behavior (when observable)

Revision A and revision B of the issue's example, both written by `drawing.export`:

![Revision A: the plate with a ⌀6 hole and the dimensions ⌀6 and 60](compare-sheets/rev-a.png)

![Revision B: the hole and its dimension are ⌀8, the dimension 60 stands higher, and there is the note Deburr all edges](compare-sheets/rev-b.png)

The reply of `drawing.compare` for the two:

```json
{
 "changes": [
  {
   "at_mm": [130.0, 110.0],
   "kind": "view",
   "lines_added": 1,
   "lines_removed": 1,
   "object": "9srnfkcqdmp2d",
   "state": "changed",
   "view": "9srnfkcqdmp2d",
   "view_number": 1
  },
  {
   "at_mm": [139.899, 118.149],
   "is": "⌀8",
   "kind": "dimension",
   "moved_by_mm": [0.707, 0.707],
   "moved_mm": 1.0,
   "object": "3qqp0vtqsmxdr",
   "state": "changed",
   "view": "9srnfkcqdmp2d",
   "view_number": 1,
   "was": "⌀6"
  },
  {
   "at_mm": [38.664, 38.25],
   "is": "Deburr all edges",
   "kind": "note",
   "object": "cwt9e043pnzpp",
   "state": "added"
  },
  {
   "at_mm": [150.0, 156.0],
   "is": "60",
   "kind": "dimension",
   "moved_by_mm": [0.0, 5.0],
   "moved_mm": 5.0,
   "object": "0mvvnd8j1qps0",
   "state": "moved",
   "view": "9srnfkcqdmp2d",
   "view_number": 1
  }
 ],
 "counts": {
  "added": 1,
  "changed": 2,
  "moved": 1,
  "removed": 0
 },
 "identical": false,
 "newer": {
  "drawing": "at7d28795hjwy",
  "drawing_name": "Bracket",
  "sheet": "2jnxjw34dj9v0",
  "sheet_name": "Sheet 1",
  "size_mm": [297.0, 210.0]
 },
 "not_compared": [],
 "older": {
  "drawing": "at7d28795hjwy",
  "drawing_name": "Bracket",
  "path": "rev-a/bracket.sc",
  "sheet": "2jnxjw34dj9v0",
  "sheet_name": "Sheet 1",
  "size_mm": [297.0, 210.0]
 }
}
```

## Integration status

Starts from `main` at `47d91ba1d8`. Checked as text and without a build (`git merge-tree`) against `main` at `a2c7d0fcf6` (26 December 2026): no conflict. It needs no other open pull request.

Nothing existing changes: a new command and a new reply, no change to the design format, and no other command behaves differently. No test line that was there before is changed.
