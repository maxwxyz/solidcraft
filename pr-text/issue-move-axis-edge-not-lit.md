Move/Copy: the picked axis edge of the part is not highlighted after a distance typed in Free Move

## What happens

In Move/Copy, type a distance in **Free Move** first, then change **Move Type** to **Rotate** and pick a straight edge of the part itself as the axis. The edge is picked and the turn is right, but the edge is not highlighted in the view. Without the distance it is highlighted.

## Steps

1. Make a box 70 × 36 × 6 mm.
2. Open **Move/Copy**, select the box, and type 15 mm in **Y Distance**.
3. Change **Move Type** to **Rotate**, pick a long edge of the box as the axis and type an angle of 20°.

## Expected

The picked edge is highlighted where the preview shows it, as it is when no distance was typed before.

## Cause

`build_highlight_with_projection` in `crates/ui-egui/src/viewport.rs` draws the part moved by everything set so far. It looks for the picked edge at a point that `dialogs_move::shown_point` moves only by the current type's own move. The selection gives that point where the design has the edge (`pick_pieces`), so the earlier distance is missing. The point then lies on no edge, and nothing is drawn. A move along the edge hides the fault, because the point stays on the line.

Move from pivot is not affected after #45829: it looks for the edge where the design has it.

## Checked

With a test in the window harness on the branch of #45829, whose code for **Rotate** is the same as on `main` at `61f7bf0e9a`: highlighted without a distance, not highlighted with 15 mm across the edge. Not checked with a build of `main` itself.
