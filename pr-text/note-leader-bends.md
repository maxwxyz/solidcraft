<!-- Title: Drawings: a note's leader bends around other geometry, and can run as a curve -->

## Change

A drawing note points at the model with a leader: a line from its text to an arrow on an edge or a corner. That line was always straight. When a dimension stood in between, the only way out was to move the text, and the leader often ran through the next annotation instead.

A leader now has up to four bends, and it runs straight from bend to bend or as one smooth curve through the same points.

- **On the sheet:** select a note and its leader shows grips. Drag the small round one on the middle of a piece to add a bend there, drag the square one on a bend to move it. The text and the arrow's tip stay where they are, the arrow turns with the line, and each drag is one undo step. Esc leaves the leader as it was.
- **Right-click on the leader:** Add Bend, or Remove Bend on a bend, and Curved Leader. With four bends, Add Bend is off and says why.
- **In the note's options:** Leader, Straight or Curve, for all leaders of the note.
- **In commands:** `drawing.note.add` and `drawing.note.edit` take `leaders: [{leader, bends, shape}]`. A fifth bend, a bend off the paper's numbers, two bends in a row at the same place, a leader the note doesn't have and a leader named twice are refused with the reason, and the note stays as it was.

Bends are saved in millimetres of paper from the note's place, so they move along with the text. When the view moves, the arrow stays on its edge. The sheet in the window, the PDF and the DXF are made from the same drawn leader: a curve is a curve in the PDF and SPLINEs in the DXF.

Fixes #37703 (Let a drawing note use a curved leader): https://github.com/tangency-labs/solidcraft/issues/37703

Changes a default: no

Every existing leader stays straight and is drawn as before. A drawing only gets the new `leaders` key, and with it the pending drawing format (`crates/doc/src/drawing/format/pending/note-leader-bends.rs`), once a leader bends or curves.

Test change: `drawing_note_paper_tests.rs` calls `note_group` with numbered tips (`Tip`) instead of bare points, because a leader's bends are found by its number. The expected values are the same. Three other test files name the new, empty `leaders` field where they build a `Note`. `hermite_tests.rs` only imports the new function.

### Decisions

- **Bends are kept apart from the text.** They are a list of their own on the note, by the leader's number, beside `content` and `branches`. #27222 (formatted notes in a resizable box) changes a note's text, so the two should meet in few lines.
- **The side the leader comes to the text from follows its last bend**, not the arrow. Otherwise a leader led round to the other side of the text would cross it.
- **The arrow follows the piece it is on.** A curve leaves the arrowhead along the arrowhead's own axis, so the arrow points the same way for both shapes.
- **The curve** is the centripetal one a 3D sketch already draws through its points, which makes no loops between them. New in solidcore is only `hermite::arriving_along`, which turns its last piece so that it runs into the short line at the text without a corner.
- **A bend inside the arrowhead or on top of its neighbour** is passed by when drawing and stays saved. So a view or a text that moves never costs the leader or its bends.
- **Grips only show with one note selected**, and not while its view is drawn out of date. A grip counts as the note even where a view lies under it, so a click on it keeps the note selected.
- **A branch that is taken out takes its bends with it.** The other leaders keep theirs.

Not part of this: placing leaders with the mouse, dragging the arrow's end and text styles. CamWight does those in #36967 (https://github.com/tangency-labs/solidcraft/pull/36967) and agreed there to leave the bends and the curve to this change.

## Validation

All on commit 91fc49ad29, on Linux.

Tests, with unoptimised builds:

| Crate | What ran | Result |
|---|---|---|
| `solidcraft-doc` | `drawing` (with the note records) and `format` | 515 passed, 2 ignored; 251 passed |
| `solidcraft-geom` | `annotate` and `drawing` | 109 passed |
| `cad-geom` (solidcore) | all | 634 passed, 2 ignored |
| `solidcraft-engine` | `drawing_note`, `drawing_export`, `drawing_scene`, `drawing_hardware`, `drawing_template` | 473 passed, 3 ignored |
| `solidcraft-engine` | `schema::tests`, `hostile_params_never_panic` | 73 passed |
| `solidcraft-ui-egui` | `drawing_sheet_page`, `drawing_workspace`, `context_menu` | 456 passed, 2 ignored |
| `solidcraft-ui-egui` | `i18n` (the message catalogs), `ui_kit_guard`, `fonts`, `command_help`, `drawing_workspace::note` | 215 passed |

The machine has 15 GB of memory, too little for the engine's and the UI's test builds in one piece. For those two, other test files were left out of the build locally. Nothing of that is in the diff, but it means the full suites have not run here.

What the new tests measure:

- **Bends:** for a tip at (150, 135) and a note at (260, 190), bends at (-110, -10) and (-60, 5) are drawn at (150, 180) and (200, 195). The arrow then points straight down, (0, -1), and the text box is the same as before. One undo step, no model evaluated.
- **Movement:** the text moved by (10, 5) takes the bends with it and not the tip. The view moved by (-20, 15) takes everything. A box made 20 mm taller, whose edge is then drawn 10 mm lower, moves the tip by 10 mm and nothing else.
- **Curve:** it passes through the same points and has no corner at a bend, at the arrowhead or where it runs into the line at the text.
- **Export:** with two bends the PDF has three curve operators more and three lines fewer than the straight leader, the DXF three SPLINEs on the leader's layer, and nothing else in the DXF changes.
- **Saving:** a note with bends reads back equal. Straightened again, the drawing is the same bytes as before.
- **On the sheet:** adding, moving and removing a bend, Esc, the limit of four, the menu and the note's options, by pointer input on the real sheet page.

Clippy with `-D warnings`: clean for `cad-geom` (all targets), `solidcraft-geom` and `solidcraft-doc` (library and tests), `solidcraft-engine` and `solidcraft-ui-egui` (library). The tests of the last two were linted with the other test files left out: no warning in a changed line.

`cargo xtask`: `ui-containers`, `ui-modules`, `layers`, `app-geometry`, `ui-text-ids` (the last three against f4477a4564), `mesh-decisions`, `maths-copies`, `raw-files`, `lists`, `i18n --check --no-registry`, `skills`, `assets`, `icons`, `package-includes`, `licences --check`, `fmt --check` and `wasm` (61 crates) pass. `scripts/test-format-pending.sh` passes.

Not run: `cargo xtask ci` as a whole and `web-offline-test`. Not tried on Windows or macOS.

## Screenshots of the behavior (when observable)

The sheet from the issue: an 80 × 16 × 10 mm bar at 1:1, "Deburr" on its front edge, and the 80 mm dimension with its text in the way. Both pictures are from this branch; the first has the straight leader every note had until now.

Before:

![A straight leader runs through the dimension's text](images/note-leader-bends-before.png)

After, with two bends and as a curve. The text and the arrow's tip are where they were:

![The leader curves around the dimension's text](images/note-leader-bends-after.png)

The whole flow at 1280 × 720.

1. Click the note. Its options open, and the leader has a grip on its middle:

![The note selected, with a grip on its leader and its options open](images/note-leader-bends-1-selected.png)

2. Drag the grip. The leader follows, the old one stays visible until you let go:

![A bend being dragged out of the leader](images/note-leader-bends-2-dragging.png)

3. A second bend, dragged from the next piece:

![The leader with two bends](images/note-leader-bends-3-two-bends.png)

4. Right-click the leader:

![The menu with Add Bend and Curved Leader](images/note-leader-bends-4-menu.png)

5. Curved Leader. The options show it too:

![The leader as a curve, Curve marked in the options](images/note-leader-bends-5-curve.png)

A small window (800 × 560), with the options open and with the menu on a bend:

![The options in a small window](images/note-leader-bends-small-window.png)

![The menu on a bend in a small window](images/note-leader-bends-small-window-menu.png)

The same sheet exported as PDF:

![The exported PDF draws the same curve](images/note-leader-bends-pdf.png)

## Integration status

- Claimed by the draft #40964 (https://github.com/tangency-labs/solidcraft/pull/40964). Built on its claim commit 1774ddd3ee, which is on `main` at f4477a4564. No newer `main` has been merged in, so there were no conflicts to resolve.
- #27222 (https://github.com/tangency-labs/solidcraft/pull/27222) changes a note's text. Its code was not available where this was written, so it is not included and the merge has not been tried. A small conflict in `crates/doc/src/drawing/note.rs` is likely.
- #36967 (https://github.com/tangency-labs/solidcraft/pull/36967) leaves the bends to this change, as agreed in its comments.
