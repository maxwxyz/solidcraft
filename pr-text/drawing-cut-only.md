# Drawings: a section can show its cut face alone, turned into the view or placed beside it

Branch: `claude/drawing-cut-only-section`, for [#40676](https://github.com/tangency-labs/solidcraft/pull/40676)

---

## Change

On a drawing you often need the profile of a bar, a lever or a rib at one place, and nothing else. A section view shows more than that: everything behind the cut is drawn too, so on a bar with a flange the profile sits in the middle of the flange.

A section can now show its hatched cut face alone, from the same cutting line, in one of two places:

- **Revolved**: the cut face is turned into the parent view, on its cutting line. It has a thin outline, no letter and no cutting line of its own. It stays on its line when the parent view moves or the part changes.
- **Removed**: the cut face is drawn at a place you choose on the sheet. It has the usual wide outline and carries the letter of its cutting line, as any other section does.

In the Section View panel both are new entries of the existing **Kind** list, next to Full and Half. You draw the line with two clicks as before. The third click says from which side a revolved section is seen, or where a removed one goes.

In a script both are the new optional `cut_only` parameter of `drawing.view.section`: `"revolved"` or `"removed"`. `drawing.view.inspect` says which one a section is.

The outline and its hatching are read from the same exact faces of the cut body. No display mesh is used for the outline, the hatching or the size of the view. The choice is saved in the drawing, and SVG, PDF, DXF and PNG draw what the sheet shows. A section made without `cut_only` is drawn as before.

Fixes #37702.

Choices to look at:

- **Straight lines only.** A half, offset or aligned line with `cut_only` is refused with the reason.
- **A revolved section has no place, scale or rotation of its own.** It takes them from its parent and moves only with it. `place` is refused, and moving it alone is reported as not moved, with the reason.
- **The parent's lines run through a revolved section.** The view is not broken around it.
- **Only what is cut is drawn.** A body the line misses is left out, and so are reference parts. A mesh has no faces to cut: it is left out and the view says so. If nothing is left to show, the section is refused.
- **Set when the section is made.** `drawing.view.edit` does not switch a section between the two or back to a full one.
- **No further views from it**, except a detail view.
- **In the browser** a revolved section is listed as "View N", as any view without a letter is.
- **An older version** draws these sections as full ones, warns about newer drawing data and keeps the choice when it saves.

Changes a default: no

## Validation

Measured on the sheet with the command line built from 345db3e536; the commits after it change tests and the panel, not what the sheet draws. The part is a bar 80 × 16 × 10 mm about the origin in a front view at 1:1, cut by an upright line from (210, 135) to (210, 160) mm on the sheet, arrows to the right.

| Case | Expected | Measured |
|---|---|---|
| Revolved section, size | 16 × 10 mm | 16.0 × 10.0 mm |
| Revolved section, middle | on the line, (210, 148.5) | (210.0, 148.5) |
| Removed section placed at (300, 100), size | 16 × 10 mm | 16.0 × 10.0 mm |
| Removed section, letter | that of its line | A, under the label A-A |
| Overall dimensions of the bar on each section | 16.00 and 10.00 | 16.00 and 10.00 |
| Both after the bar is made 20 mm wide | 20 × 10 mm about the same middles | 20.0 × 10.0 mm, middles unchanged |
| Both after saving and opening the file | as before | the same boxes |
| Front view moved up by 51.5 mm | the revolved one goes with it | middle at (210.0, 200.0) |
| Front view set to 2:1 | 32 × 20 mm | 32.0 × 20.0 mm, both |
| Hole ⌀6 along the bar | a round hole in the face, not hatched | drawn so in both |
| Bar, a rail 6 mm wide beside it, and a block the line misses | two hatched faces, 31 mm across | two faces, 31.0 mm across, no block |
| One undo after making a section | the section is gone | one view left on the sheet |
| DXF, the four sides of each face | revolved on THIN, removed on VISIBLE | 4 of 4 on each |

The differences are below 1e-9 mm.

What is refused, and the message:

| Call | Message |
|---|---|
| A line beside the bar | the cutting line doesn't cross any part of the parent view: draw it across the view |
| `place` with a revolved section | a revolved section sits at its cutting line: leave out `place`, or ask for a removed one |
| A half or an offset line | a removed section has a straight cutting line, of kind full |
| Moving a revolved section | a revolved section stays at its cutting line: move its parent view, or the line itself |
| `scale` on a revolved section | a revolved section is drawn in its parent view, so it takes `scale` from it |
| A projected or section view from one | not supported yet: a view made from a revolved or removed section, other than a detail view |

New tests, in the existing test files:

- `solidcraft-doc`: 3, for saving and reading the choice, which view goes with which, and a revolved section of a section
- `solidcraft-engine`: 9. The bar above with its size, outline widths, letter, undo and the change to 20 mm; a line of a view that is itself a section; a hole and two bodies; the refusals; moving and copying with the parent; dimensions on both kinds; no overlap reported between a revolved section and its parent; the SVG, PDF and DXF of a sheet with both; the input schema
- `solidcraft-ui-egui`: 1, three clicks with Revolved and Removed chosen, in first and third angle

Run at 1a0ace2019:

- `solidcraft-engine`, filters `drawing_export`, `drawing_view`, `drawing_check` and `cut_face`: 458 passed

Run at 68e1609cb5; the one commit after it changes how the new export test reads the DXF, nothing else:

- `solidcraft-engine`, filters `drawing` and `schema::`: 2174 passed, 4 marked ignored, 1 failed. The failure was that export test, which passes at 1a0ace2019
- `solidcraft-ui-egui`, the drawing workspace, message catalogue and translation tests: 383 passed

Run at 345db3e536:

- `solidcraft-doc`, filter `drawing::view`: 73 passed; nothing in this crate changed since
- `solidcraft-engine`, schema, command registry and hostile parameter tests: 437 passed

Checks, with the code of 1a0ace2019:

- `cargo clippy --all-targets -- -D warnings` for these three crates: clean
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids` and `i18n --check`: all passed
- `scripts/test-format-pending.sh`: passed

Not run here: the full workspace test run, Clippy for the other crates, and the browser build. A drawing with these sections was not opened in an older release.

Existing tests changed only where a call takes a new argument or field; no expected value changed.

## Screenshots of the behavior (when observable)

A bar 80 × 16 × 10 mm with a flange 40 × 26 mm at its right end and a hole ⌀6 through it, front view at 1:1, cut left of the middle.

Before: the section shows the flange behind the cut. The picture is an ordinary section drawn by the command line of this branch, which this change leaves as it was; release 0.72.0 was not available where this was tested.

![Before](images/cut-only-before.png)

After, from the same line: revolved in the front view, and removed with its letter.

![After](images/cut-only-after.png)

In the app at 1280 × 720. Section View in the ribbon, and the Kind list with the two new entries:

![Kind list](images/cut-only-ui-kind.png)

Revolved, after two clicks for the line. The arrows follow the pointer:

![Revolved, third click](images/cut-only-ui-revolved-line.png)

![Revolved, done](images/cut-only-ui-revolved.png)

Removed, on a second line. The third click is where the cut face goes:

![Removed, third click](images/cut-only-ui-removed-line.png)

![Removed, done](images/cut-only-ui-removed.png)

The list in a window of 800 × 560:

![Small window](images/cut-only-ui-small.png)

## Integration status

Starts at `47d91ba1d8`, the `main` this branch was claimed on. Newer commits on `main` were not checked for conflicts.

A break in the parent view around a revolved section is not part of this change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx6KhLAFwGXr1Ko93tJ
