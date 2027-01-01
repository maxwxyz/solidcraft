# Title

PMI frames on the model are typed and shown in mm in a design in inches

# Text

## What happened

In a design in inches, a PMI frame on the model is typed and drawn in mm, without saying so.

- The frame panel reads the tolerance as mm. Typing 0.01 saves 0.01 mm (0.0004 in), so the tolerance is 25.4 times tighter than an inch design suggests. The box is only named **Tolerance**. The panel mentions mm only in the error for text that is not a number: "Enter the tolerance as a number of millimeters."
- The frame on the model and its row in the Browser show the number in mm, without a unit. A dimension beside it shows inches: `⌀0.250 in ±0.002` next to a frame with `⌀0.254`.
- A drawing of the same design writes the tolerance of its frames in the units of the drawing. So the same value reads 0.254 on the model and 0.01 on a sheet.

The projected zone is read and drawn the same way in the code.

## Steps to reproduce

1. Start a new design and set its units to inches.
2. Make a box of 4 x 2.4 x 0.4 in.
3. On the Annotate tab, start the tool for feature control frames and pick the top face.
4. Type 0.01 as **Tolerance**, click beside the part to place the frame and choose OK.
5. Run `annotation.list`.

Result: the frame shows 0.01, and the list has `value_mm: 0.01`.

Expected: 0.01 in a design in inches is 0.01 in, so `value_mm: 0.254`. The frame on the model and its row in the Browser show 0.01.

## Version

Steps done on Linux with a build of the branch for #36625 on `main` at 61f7bf0e9a. That branch does not change how the frame panel reads the value or how a frame is drawn on the model. The code is the same on `main` at 61f7bf0e9a.

## Where it is in the code

- `crates/ui-egui/src/drawing_workspace/gdt.rs`: the draft parses the tolerance and the projected zone as plain numbers and saves them as `value_mm` and `projected_height_mm`.
- `crates/ui-egui/src/model_annotations.rs` and the preview in `crates/ui-egui/src/model_gdt.rs`: call `frame_items`, which writes mm. Sheets use `frame_items_in` with the units of the drawing.
- The name of the row in the Browser comes from `crates/ui-egui/src/model_annotations.rs` too, with the value in mm.

Reading and drawing have to change together. Otherwise a typed 0.01 would show as 0.254. Frames that are already saved keep their size and would show it in the unit of the design.

## Related

#36625 types its values in the unit of the design and saves them right. Until this is fixed, a frame it makes in a design in inches shows its value in mm.
