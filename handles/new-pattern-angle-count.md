# Patterns: turn the angle, slide the spacing and pull the number of copies in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I put holes on a circle and pull the pattern open or closed. I pull a row longer and get more copies. I want to see the copies while I do this.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Rectangular Pattern** | Arrows for the distance in both directions. Nothing for the quantity | `canvas.rs:1483`, `1761` |
| **Circular Pattern** | A box for the angle, nothing to pull. Nothing for the quantity | `dialogs.rs:2753`, `dialogs_dense.rs:1451` |
| **Pattern on Path** | A box for Spacing or Distance, nothing to pull | `dialogs.rs:2760`, `dialogs_dense.rs:2250` |

A comment in the sketch code says the same about its circular pattern: it takes the value box alone until the turning handle is made general (`sketch_modify_ui.rs:1234`). `rotation_handle` in `canvas.rs:5007` now serves Revolve, Plane at Angle, Move and Rotate Member, so it is general enough.

## Suggested behaviour

**Circular Pattern, Total angle.** An arc around the axis, through the first copy. The grip sits at the end of the arc. It goes in 5° steps, Ctrl/Cmd or Alt pulls freely, and stops at 360°. With the alignment left or center the arc starts where the copies start.

**Pattern on Path, Spacing or Distance.** A diamond on the path at the second copy (Spacing) or at the last copy (Distance). It slides along the curve. A second diamond sets the start point.

**Quantity, all three tools.** A stepped arrow at the last copy that points in the direction of the row. Each full pitch adds or removes one copy. Only whole numbers, at least 1. The distance or the angle does not change.

If the last copy already carries the arrow for the total distance, the quantity handle stands beside it, on the other side of the row. This way each handle changes one value.

![Handles for pitch, angle and quantity](images/patterns.png)

No handle where the value is not in use: a spacing list, an object as the end, even spacing on a path.

## Examples

| Start | Pull | Result |
|---|---|---|
| Circular, 6 copies, 360° (60° apart) | Grip to 180° | Total angle 180 deg, copies 36° apart, first and last on the ends of the arc |
| Circular, 6 copies, 360° | Quantity up by 2 steps | 8 copies, 45° apart, angle still 360° |
| Rectangular, 3 copies, pitch 10 mm | Quantity arrow 20 mm | 5 copies, pitch still 10 mm |
| Path of 100 mm, 5 copies, Spacing 10 mm | Second copy 10 mm along the path | Spacing 20 mm, last copy at 80 mm |

## Done when

- The examples give these numbers, for a new pattern and in Edit Feature.
- Near 360° the grip does not jump to 0°. Both ends lie on the same spot there.
- Pulling the quantity arrow back to the first copy gives 1, never 0 or a negative number.
- An angle that is just a parameter name changes the parameter. A formula has no handle.
- Skipped copies stay skipped.
- With 200 copies the handle and the number follow the pointer at once, the copies follow when they are ready.
- Esc during a pull brings back the old value. After OK one Undo removes the pattern.
- 1280 × 720 and 960 × 600.

## Fits into

Cases 24, 76 and 77 of #33761. The angle can start now. The diamond on a path should use the shared mark from #34576. The quantity needs a decision first: #33761 says "Keep count discrete" but names no handle for it.

Neighbours: #40214 refuses an angle that stacks the copies on each other. The handle must follow it. #23879 asks for a Start to end type in Rectangular Pattern. #1639 and #11935 are about sketch patterns, which can take the same handle later.
