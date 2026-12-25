# Drawing and sketch dimensions mix two minus signs

## What happens

On one drawing sheet, an ordinate dimension reads `-80.00` with a hyphen and the dimension beside it reads `30.00 +0.20/−0.05` with a real minus sign.

Which sign a negative dimension gets depends on the drafting profile, by accident:

| Drafting profile | Text |
|---|---|
| ISO, decimal point (the default) | `-80.00` |
| ISO 129-1 | `−80,00` |
| ASME Y14.5 in mm | `−80` |
| ASME Y14.5 in inches | `-3.15` |
| ASME Y14.5, fractional inches | `-3 1/8` |

These texts come from a run of the script below. `signs/beispiele/03-blatt-pdf.png` shows `-80.00` and `−0.05` on one exported sheet.

A sketch dimension or a model annotation with unequal deviations uses the hyphen: `25 +0.1/-0.05`. The same tolerance on a drawing reads `+0.10/−0.05`.

## How to see it

Drawing:

The window has no tool for ordinate dimensions and no control for the drafting profile, so two scripts set them.

1. Run `signs/beispiele/03-zeichnung.json` and open the saved design and its drawing. Below the view stands `-80.00`, to the left `30.00` with `+0.20` and `−0.05`.
2. Do the same with `signs/beispiele/03-zeichnung-iso.json`. The same dimension now reads `−80,00`.

Sketch, by hand:

1. Draw a line and dimension it.
2. Give the dimension a tolerance with plus 0.1 and minus 0.05.
3. The label in the sketch reads `+0.1/-0.05`.

## Expected

One minus sign, `−`, in every number on a sheet, in a sketch and in PMI on the model, whatever the drafting profile. The profile still decides the decimal marker, trailing zeros and `4X` or `4×`.

## Where in the code

- `crates/doc/src/drawing/dimension.rs:138-151` (`rounded_as_asked`): puts the hyphen back when the number format equals the default one. ISO 129-1 changes the decimal marker and ASME in mm changes the zeros, so their format is not the default and they get `−`.
- `crates/doc/src/drawing/length_format.rs:59`: the sign of a fractional inch.
- `crates/sketch/src/tolerance.rs:125-147` (`suffix`): the sketch and PMI deviations, also shown in the Browser and in `annotation.list`.
- `crates/ui-egui/src/drawing_workspace/panels.rs:1038`: the list of dimensions in the drawing panel.

Tests that hold the hyphen today: `crates/doc/src/drawing/dimension_tests.rs:869`, `crates/doc/src/drawing/length_format.rs:132`, `crates/engine/src/cmd/drawing_dimension_tests.rs:1100`, `crates/engine/src/drawing_dimension_paper_tests.rs:1590`, `crates/sketch/src/tests.rs:6210`.

## Proposal

1. Drop the special case in `rounded_as_asked`, use `−` in `crates/doc/src/drawing/length_format.rs`, and write the lower deviation in `suffix` with `−`.
2. Keep "no sign when the rounded value is zero" as it is.
3. Nothing changes in the file: dimensions are stored as numbers and references, not as text. A PDF has `−` as searchable text, DXF and SVG sheets hold the letters as curves, and the bundled text fonts contain the sign. The lower deviation goes this way today.
4. Text a user wrote over a dimension stays as typed.

**Needs a maintainer's decision first.** The comment in `dimension.rs` says that the default format keeps the hyphen on purpose (#15539), and tests hold it. Existing drawings in the default profile would look different after the update: only the sign, no geometry. If that counts as a changed default, the pull request needs `Changes a default: yes` and a place for the old behaviour. The sketch tolerance can go ahead without that decision.

## Done when

- [ ] The same negative ordinate dimension has `−` in all drafting profiles, in mm, inches and fractional inches.
- [ ] A sketch dimension and a drawing dimension show the same signs for the same tolerance.
- [ ] PDF, DXF and SVG exports of the sheet show `−`, and the PDF's text contains U+2212.
- [ ] No dimension reads `−0.00`.
- [ ] The tests above expect `−`, each with the reason in the pull request.
