# STEP import: show the annotations a file draws on the model, from rows in the Browser

## Change

Many STEP files draw their tolerance frames, datums and dimensions as lines and filled triangles. Some files have nothing else: the part comes in, and the window shows no sign that it has requirements. #40770 made these drawings readable for scripts. This shows them on the model.

**In the Browser**, the Annotations folder of the component gets one row for each STEP file ("From supplier.step"), under it one for each saved view of the file, then "Not in a view", then the drawings. Each has the usual eye. The tooltip of a drawing says "Drawing from the file. SolidCraft does not check it."

**On the model**, a drawing has the size and place the file gives it. It belongs to its part: every placement of the part in an assembly shows it, moved and turned with the part, and hiding the part hides it. It has the colour of a finished sketch and is hidden behind the part like an edge.

**A click on a drawing's row** draws it in the selection's colour and lights the faces the file links it to. The faces are not selected, so Delete and the tools do not act on them.

**The new command `annotation.graphics.visibility`** does the same from a script, without a dialog: `visible`, and optionally `feature` with `view` or `items`. `annotation.graphics.list` now says for each drawing whether it is shown.

- A drawing never counts as a tolerance. It is not in `annotation.list`, not in the export and not in any calculation.
- A row without an eye cannot be shown, and its tooltip says why: the file gives the annotation only a place, or a file of several parts does not say which one it belongs to.
- The lines of a file are read when its first drawing is shown, beside the window. The list of drawings is read when its row is opened. The limits per file are those of #40770. At most 2,000,000 pieces of line and triangles are shown at once, counted at every place; past that the window says that some are left out.

### Two questions this leaves open

[The design proposal in #36564](https://github.com/tangency-labs/solidcraft/issues/36564) asks the maintainers two things that touch this, and this PR decides neither:

1. **May the design save a reference into the STEP text?** Nothing is saved here. The design file has no new field, showing a drawing is no undo step and does not mark the design as changed, and all drawings are hidden again when it is opened.
2. **Should drawings start shown or hidden?** They start hidden, also for a file that has only drawings. The proposal recommends showing those.

Later steps of the proposal, not in this PR: marking a drawing "out of date" when its tolerance was changed or "lost" when its face is gone, restoring the views of the file, and writing drawings.

Builds on #40770. Part of #36564.

Changes a default: no

Test change: helper lines in the test file of #40770 only (the reader now also returns the lines); no expected value changed.

## Validation

Tests at 035461a27c; the commit after it changes only formatting.

- Engine, `drawn_annotations` and `the_nist_drawings_are_shown_and_none_is_a_tolerance`: 3 passed. They cover a file in inches, a part placed twice with one placement moved and turned, a hidden part, wrong drawing numbers and view names, a design saved and opened again, and the export.
- Window, `drawings_of_a_step_file_are_rows_whose_eyes_show_them_on_the_model`: passed. It clicks the rows and eyes, checks the lines the view draws, the lit faces, and the second folder and its lines after the part is copied.
- Window tests of the Browser, joints, notes, menus, operations and view: 1232 passed, 11 ignored.
- Engine tests of the Browser, model annotations, schemas, file commands and view, and `hostile_params_never_panic`: 1405 passed, 5 ignored, 1 failed. The failing test, `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`, passes alone and with one thread. It fails when `a_step_file_opens_at_once_when_the_session_does_not_wait_or_is_stopped` runs beside it in the same process. This PR changes neither of them.
- `solidcore-step`, `drawing`: 16 passed, 1 ignored. Among them broken references, repeated ones and files past each limit.
- `solidcraft-kernel-solidcore`, `step_in`: 335 passed, 6 ignored (at 917e8796fa).
- NIST FTC-08 `e1-tg`, whose annotations are graphics only: 60 of 60 drawings are shown, and the design has 0 tolerances and 0 datums.

Time in the engine test at d20401dc51, optimised `ci` profile. "List" reads the drawings, "show" reads their lines and places them:

| NIST file | List | Show | Pieces of line and triangles |
|---|---|---|---|
| FTC-08 `e1-tg` | 40 ms | 42 ms | 31,198 |
| FTC-08 `e2` | 85 ms | 87 ms | 85,054 |
| FTC-09 | 113 ms | 93 ms | 77,947 |

Clippy with `-D warnings` for `solidcore-step`, `solidcraft-kernel-solidcore`, `solidcraft-kernel` (also without its kernel), `solidcraft-engine` and `solidcraft-ui-egui`, all targets, and for the library of `solidcore-record`: clean. `cargo fmt --all --check`: clean. `cargo xtask` `mesh-decisions`, `app-geometry`, `layers`, `lists`, `ui-containers`, `ui-modules`, `raw-files`, `ui-text-ids`, `assets`, `icons`, `skills`, `maths-copies` and `licences --check`: ok. `i18n --check` and `kernel-cases --coverage` with a CLI built from this branch: ok. `cargo xtask wasm`: 61 crates build.

## Screenshots of the behavior (when observable)

NIST's test part FTC-08 (`nist_ftc_08_asme1_ap242-e1-tg.stp`), inserted with `file.insert_step` and `pmi: true`. Before is release 0.73.0, after is this branch at d20401dc51, both with the same camera.

| Before | After |
|---|---|
| ![Release 0.73.0: the part without any annotation](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/before-1-isometric.png) | ![This branch: all 60 drawings stand around the part](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-1-isometric.png) |
| ![Release 0.73.0 from the top: the part alone](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/before-2-top.png) | ![This branch from the top: the frames and dimensions of view MBD_D](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-2-top.png) |

At the left of the last picture a dimension lies on a frame. The file has them at these coordinates.

**1. After the import** the drawings are hidden. The Annotations folder has a row for the file and one for each of its views.

![Browser rows From nist_ftc_08, MBD_A to MBD_D, all with closed eyes](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-3-rows.png)

**2. The eye of a view** shows its drawings. The tooltip says what they are.

![Tooltip: Drawing from the file. SolidCraft does not check it.](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-4-tooltip.png)

**3. The eye of one drawing** hides only that one: the upper of the two frames at the right, `Position.6`.

![The frame Position.6 is gone, the others stay](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-5-one-hidden.png)

**4. A click on a row** lights the drawing and the face it is linked to. This is the `e2` file of the same part, which also has tolerances: the three large frames are SolidCraft's own.

![A picked flatness frame in blue and the side face it points to](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-6-picked.png)

**5. In an assembly**, a second placement of the part, moved and turned by 90 degrees, has the drawings too.

![Two placements of the part, each with its drawings](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-7-assembly.png)

**6. In a small window** of 800×560.

![The rows, the tooltip and the drawings in a small window](https://raw.githubusercontent.com/maxwxyz/solidcraft/334aa55f6bc31ac26f81630f467b058238947e7d/review-images/41024/after-8-small-window.png)

## Integration status

Builds on #40770, including its commit 5208052bc4 with the fixes from review; it has to land first.

Checked against main at 240d1ac2ee: no conflicts. #38951 (saved views, a039383a77): no conflicts. #40681 (cb890f7c40): one, in the list of `mod` lines of `crates/engine/src/schema/mod.rs`; both lines stay.
