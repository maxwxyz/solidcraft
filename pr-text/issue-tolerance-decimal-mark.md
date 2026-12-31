# Drawings: a tolerance keeps the decimal point on a sheet with a decimal comma

On a drawing with the ISO 129-1 profile, a dimension writes its number with a decimal comma but its tolerance with a decimal point: `80,00 +0.20/−0.05`.

## Steps

1. Make a box of 80 × 40 × 30 mm and a drawing with its front view.
2. Dimension the 80 mm edge and give it the tolerance +0.2/−0.05.
3. Set the drafting profile to ISO 129-1.

## Result

The sheet reads `80,00` with `+0.20` and `−0.05` beside it.

## Expected

One decimal mark on the sheet: `80,00` with `+0,20` and `−0,05`. The profile itself writes a tolerance with a comma, `40,00 ±0,05` in the test `the_built_ins_write_their_numbers_their_own_way`.

## Notes

- Seen in the PDF and in the picture of the sheet, with 0.78.0 and with a build of the main branch of 31 December 2026.
- The drawing formats the numbers of a tolerance with the default number format, not with the format of its profile (`crates/doc/src/drawing/dimension.rs`, where the text of a dimension with plus and minus deviations is made).
- The code for a tolerance given as limits uses the default format too. That was not tried on a sheet.
- Not checked: whether an issue for this exists already.
