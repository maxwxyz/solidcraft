# Sheet metal: turn the bend angle and pull offset, gap and width in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I bend a flange to 60° and look whether it clears the part next to it. I want to turn the flange itself, not type angles until it fits.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Flange** on an edge | Arrow for Height. Nothing for the angle and the ends | `dialogs_sheet.rs:3216`, `1475` |
| **Flange** from a contour | A box for Distance, no arrow | `dialogs_sheet.rs:624` |
| **Hem** | Arrow for Length, nothing for Gap | `dialogs_sheet.rs:3275`, `1592` |
| **Fold** | A box for Angle, nothing to turn | `dialogs_sheet.rs:1602` |
| **Jog** | A box for Offset, no arrow | `dialogs_sheet.rs:1627` |
| **Corner Join** | Nothing | `dialogs_sheet.rs:957` |

## Suggested behaviour

| Tool | Field | Handle |
|---|---|---|
| Flange | Angle | Grip on an arc around the bend line, at the free end of the flange. 5° steps. Stops at the limits of the field. |
| Flange | Start and End Set-back, Start and End Extension | One arrow at each end of the edge. Inwards sets Set-back, outwards sets Extension, as they are two directions of the same end. |
| Flange, contour | Distance | Arrow square to the contour's sketch. With Symmetric both sides move. The number is what the field says, see #38922. |
| Hem | Gap | Arrow between the leg and the sheet, second colour |
| Fold | Angle | Grip on an arc around the bend line, on the side that moves |
| Jog | Offset | Arrow square to the sheet, on the side that moves. It ends on the face from which the offset is measured (outside, inside or same face). |
| Jog | Angle | Turn handle at the first bend |
| Corner Join | Gap | Arrow across the gap |
| Corner Join, partial overlap | Overlap | Arrow along the overlap |

Bend Radius and the relief sizes stay in the window. They normally come from the rule.

If several edges are picked, the handles stand at the first one and change the common values. An edge with its own angle or height gets its handle when it is the active row in the window.

![Handles for Flange, Fold and Jog](images/sheet-metal.png)

## Examples

| Start | Pull | Result |
|---|---|---|
| Flange on a 40 mm edge, Height 20 mm, 90° | Grip to 60° | Angle 60 deg, Height still 20 mm along the flange |
| The same | Start arrow 5 mm inwards | Start Set-back 5 mm, the flange is 35 mm wide |
| The same | Start arrow 5 mm outwards | Start Extension 5 mm, the flange is 45 mm wide |
| Contour flange, Distance 20 mm | 15 mm | Distance 35 mm |
| Fold, 90° | Grip to 45° | Angle 45 deg, the side that stays has not moved |
| Jog, Offset 5 mm | 3 mm up | Offset 8 mm |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- Flip turns the handles to the other side.
- The Height arrow follows the flange when the angle is turned, as it does today when the angle is typed.
- If the sheet metal rule or the bends do not allow a value, for example a jog that is too low, the handle stops at the last value that works or the message of today appears. The old model stays visible.
- A field with just a parameter name changes the parameter. A formula has no handle.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Case 27 of #33761. It asks to use the real bend line, the side that stays and the rule, and to hide values that are derived.

Order: angle of Fold and Flange, offset of Jog, distance of the contour flange, then the ends, Hem and Corner Join. The straight arrows of Jog and the contour flange can start now.

Neighbours: #5926 (other ways to enter the bend angle, a handle is one of them), #35958 (height up to a face), #37889 (how each flange end is made) and #38922 (total or half distance with Symmetric). #37889 touches the same ends and should be decided before the end arrows.
