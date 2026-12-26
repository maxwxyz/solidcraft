# Drawings: say on the sheet how sharp an edge has to be, with an edge indication

Branch: `claude/drawing-edge-indication`, for [#40933](https://github.com/tangency-labs/solidcraft/pull/40933)

---

## Change

A drawing shows most edges as a sharp corner, though no made part has one. The person making it needs to know what may be left there: a small burr, a small rounding, or neither. ISO 13715 has a symbol for this, an angle with a signed limit and a leader to the edge. Until now it had to be drawn as a sketch or written as a note, and neither followed the part.

**Edge Indication** is a new tool in the Annotate tab, under Symbols. You click an edge of a view, then the place of the symbol. The panel says what is asked of the edge:

- **Allowance**: a burr or a passing allowed (`+`), an undercut required (`−`), either (`±`), or two limits with their own signs.
- **Size**, or the upper and the lower limit, in millimetres, with a decimal point or a comma. The sheet writes them in the drawing's units and number format, with a real minus sign.
- **Direction** of the burr or the undercut on the sheet: either way, horizontal or vertical.
- **All around the outline**: it holds for every edge around the outline shown.

The symbol moves with its view and its leader follows the edge when the part changes. If the edge goes away, the symbol stays without a leader, and its card and the drawing check say why until you pick another edge. It can be edited, dragged, deleted and copied with its view like the other annotations, and SVG, PDF, DXF and PNG draw what the sheet shows. It never changes the model.

In a script: `drawing.edge_indication.add`, `.edit`, `.inspect` and `.remove`.

What is asked of the edge and how the symbol is drawn is a record of its own in `solidcraft_geom::edge_indication`. It knows no model, view or sheet, so an indication on the model (#36560) can use it later.

One change reaches an existing tool: Esc over a list open in the panel of a drawing tool now closes the list only, as in a dialog. Before, it put the whole tool away. Of the existing tools with this panel, Balloon is the one with a list.

Fixes #37705.

Choices to look at:

- **The sizes come from the 2000 edition** of ISO 13715, read in a freely published national adoption. The 2017 edition was not compared, so the text claims no conformance to either. `docs/edge-indication.md` says which sizes are ours.
- **The commands are finer than the panel in one point.** `along` says where on the edge the leader ends. In the panel the leader takes the point of a straight edge nearest the symbol, or the middle of a curved one.
- **Limits have at most four decimals on the sheet.** One that would be written as 0, or two that would read the same, are refused when they are entered. If a later change of units causes it, the drawing check reports it and the symbol is left out.
- **Turning the view by a quarter** swaps horizontal and vertical. Any other angle leaves the direction as it was.
- **Another edge** can only be picked in the view the symbol is on.
- **A placed one is not shown changing** while its panel is open: Apply shows the result.
- **Its button is the fourth in Symbols.** Weld, which is only announced so far, moved from there to the group's menu.
- **It has no entry of its own in the browser**, as feature control frames, datum features and weld symbols have none.
- **An older version** draws the sheet without the symbols, warns about newer drawing data and keeps them when it saves.

Not covered:

- a sign without a size, and collective indications beside the title block
- an indication for only a part of an edge
- the outline of a curved face: only edges of the model can be picked
- views of another design and flat pattern views
- whether an edge is an outside or an inside one, and whether an all-round one is on a section, is not checked

Changes a default: no

Test change: `every_placed_annotation_drags_like_a_note` also drags an edge indication, and the lists of everything a sheet can hold in `paper_tests.rs` (geometry and export) and `copy_read_audit_tests.rs` have one more entry. The count of drawing icons in `pending_drawing_artwork_renders_at_review_sizes_in_both_themes` goes from 44 to 45, for the new icon. No other expected value changed.

## Validation

Measured in the SVG that the command line built from 40240c1a5d writes. The part is an angle bracket 90 × 50 × 56 mm with a hole ⌀18, front view at 1:1 about (130, 162) mm on the sheet, view from above over it. Six indications, lettering 3.5 mm.

| Case | Expected | Measured |
|---|---|---|
| Leader to the end of the lower leg, top edge | (175, 176) | (175.000, 176.000) |
| Leader to the same end, bottom edge | (175, 190) | (175.000, 190.000) |
| Leader to the inner corner | (101, 176) | (101.000, 176.000) |
| Leader to the hole, from its middle at (143, 89) | 9 mm, on the circle | 9.000 mm |
| Part made 110 mm long: the four ends above | (185, 176), (185, 190), (91, 176), 9 mm | the same |
| The symbols themselves after that | not moved | not moved |
| Front view moved by (35, 10) mm | its symbols and leaders go with it | each symbol and leader end moved by (35, 10) |
| Width of the lines, a tenth of the lettering | 0.35 mm | 0.35 mm |
| Leg of the angle over its outside, √2 × 3.5 mm, without the round line end | 4.95 mm | 4.95 mm |
| Gap between the two lines, two line widths | 0.70 mm | 0.70 mm |
| After saving and opening the file | as before | the same SVG and PNG, byte for byte |

The PDF was looked at enlarged. The DXF was written and its lines are on layers, but it was not opened in another program.

What is refused, and the message:

| Call | Message |
|---|---|
| A size of 0, or above 1000 mm | a limit is above 0 and at most 1000 mm either way from the edge |
| Upper limit 0.1, lower limit 0.4 | the upper limit is above the lower one, counting their signs |
| A size of 0.00001 mm | a limit rounds to zero as the drawing writes it |
| A point where the part has no edge | no edge at [45, 25, 40] |

In the app, at 1280 × 720: the edge lights up under the pointer, the symbol previews at the pointer, and the tool stays for the next one. While a limit is refused, the panel says why and a click places nothing. Dragging, editing and deleting a placed one are one undo step each. With the edge rounded away, the symbol stays without its leader, and the drawing check lists it as lost. At 800 × 560 the tool is in the menu of the Symbols group, and its panel fits.

New tests:

- `solidcraft-geom`: 9, for the limits, the texts, the sizes of the symbol, the side the leader leaves on, and saving
- `solidcraft-doc`: 5, for saving and reading, a drawing without any, a renamed body, damaged data, and keeping what a newer version wrote
- `solidcraft-engine`: 9, for the four commands with undo, refused input, a lost edge, units and number formats, following the view and the part, moving, deleting and the four export formats, turning a view, copying a view, and a view of another design
- `solidcraft-ui-egui`: 3, for placing, editing with another edge picked, and the preview being what is placed

Run at 6c8cb4ff91; the commits after it change only the panel of the tool, its labels and interface tests:

- `solidcraft-engine`, filters `drawing` and `schema::`: 2257 passed, 4 marked ignored
- `solidcraft-doc`, filter `drawing`: 519 passed, 2 marked ignored
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-geom`, `solidcraft-sketch`, `solidcraft-doc`, `solidcraft-io`, `solidcraft-engine` and `solidcraft-ui-egui`: clean

Run at 40240c1a5d:

- `solidcraft-ui-egui`, the drawing workspace, message catalogue, translation and icon tests: 815 passed, 2 marked ignored
- `solidcraft-geom`, filters `edge_indication` and `paper`: 97 passed
- `solidcraft-io`, filter `paper`: 119 passed
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-ui-egui`: clean
- the check that pending design format changes merge and fold: passed

Run at 2979291667, which registers the tool with the command registry instead of adding it to the frozen viewport inventory:

- `solidcraft-ui-egui`, the same tests, the command registry checks and the tool panel tests: 865 passed, 2 marked ignored
- `solidcraft-ui-egui`, `icon_audit`: 5 passed
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-ui-egui`: clean
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids` and `i18n --check`: all passed

- `solidcraft-ui-egui`, all library tests: 12792 passed, 61 marked ignored, 1 failed. `promoted_long_labels_have_compact_ribbon_names` asked for a short name of the new button

60d0136572 adds that name in all eight languages. The tests were not run again after it; `cargo xtask` `fmt --check`, `lists`, `ui-text-ids`, `ui-modules` and `i18n --check` passed.

Not run here: the full workspace test run and the browser build. A drawing with these symbols was not opened in an older release; a test covers what this version does with data from a newer one.

## Screenshots of the behavior (when observable)

The same sheet before and after. Before, there was no way to place this symbol; the picture is the sheet without one.

![Before](images/edge-indication-before.png)

![After](images/edge-indication-after.png)

The part made 20 mm longer. The symbols stay and the leaders follow their edges:

![Longer part](images/edge-indication-longer.png)

The app pictures were taken at 40240c1a5d. Since then the button in the ribbon reads "Edge Indic.", as long names are shortened there.

In the app at 1280 × 720. The tool in the ribbon, and what can be asked of the edge:

![Allowance list](images/edge-indication-ui-allowance.png)

After a click on the edge, the symbol follows the pointer until the next click:

![Preview](images/edge-indication-ui-preview.png)

Two limits, on another edge:

![Two limits](images/edge-indication-ui-two-limits.png)

A placed one selected, changed to 0.5 and all around, with Apply:

![Editing](images/edge-indication-ui-edit.png)

The edge was rounded away in the design:

![Lost edge](images/edge-indication-ui-lost.png)

In a window of 800 × 560, the tool in the group's menu and its panel:

![Small window](images/edge-indication-ui-small.png)

## Integration status

Contains `main` at `e158204127`. No commit of another open pull request is in it.

The icon is new, drawn for this change, and is not marked as reviewed. The labels in the other seven languages were not checked by native speakers.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx6KhLAFwGXr1Ko93tJ
