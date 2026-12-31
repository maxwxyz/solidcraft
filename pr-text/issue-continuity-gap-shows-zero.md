# Continuity Analysis shows its gap limit of 0.001 mm as 0.00 mm

## What happens

The card of Continuity Analysis shows lengths with the number of decimals set in Preferences, two at first. The default gap limit is 0.001 mm, so the field reads `0.00 mm`. That looks like a limit of zero, which no seam would meet.

## Steps

1. Make a box and run Continuity Analysis on one edge.
2. Open the card of Continuity Analysis.

## Expected

The field shows the limit in use, 0.001 mm.

## Actual

`Gap 0.00 mm`. The limit in use is still 0.001 mm.

## Cause

The description of the Continuity card in `crates/ui-egui/src/viewport_details.rs` gives the gap limit to the general length field with `app.preferences.length_decimals`. A field that shows a small number to its own size would fit better, as #44727 adds for the G3 and G4 limits.

## Version

Seen in the app built from `4ef038ed4f1dd7361d68673e509be0ad876d1677` with the changes of #37755, which leave this window as it was. `main` at `bbf3c1b300` has the same lines; it was read, not built.
