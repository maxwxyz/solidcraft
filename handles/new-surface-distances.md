# Surface tools: pull thickness, offset, extension and angle in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I thicken a surface, extend its edge or offset it, and pull the distance in the model. With surfaces it is hard to guess from the window which side the result will be on. An arrow shows it.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Thicken** | A box for Thickness. Arrows show the side, but cannot be pulled (#24925) | `dialogs_surface.rs:258`, `canvas.rs:5114` |
| **Offset Surface**, **Extend**, **Ruled Surface** | A box for Distance, no arrow | `dialogs_surface.rs:264` |
| **Offset Curve**, only while a sketch is open | A box for Distance, no arrow | `dialogs_surface.rs:268` |
| **Surface Revolve** | A box for Angle, nothing to pull | `dialogs_surface.rs:267` |
| **Surface Extrude** | Arrow for Distance, nothing for Taper | `dialogs_surface.rs:261` |

These tools name their main value, but `canvas::anchor()` gives no direction for them.

## Suggested behaviour

| Tool | Field | Handle |
|---|---|---|
| Thicken | Thickness | The arrow on the first picked face can be pulled. Through zero it goes to the other side and the number becomes negative, as the field already allows. With Symmetric the arrow shows one side of the wall. |
| Offset Surface | Distance | Arrow from the face along its normal. Through zero to the other side. |
| Extend | Distance | Arrow at the middle of the first picked edge, away from the face, in the plane that touches the face there. Only for the extent type with a distance, not for To Object and Each Other. |
| Extend, type with an angle | Angle | Turn handle around the edge |
| Ruled Surface | Distance | Arrow at the middle of the first edge in the direction of the strip. Flip turns it round. |
| Ruled Surface, type Angle | Angle | Turn handle around the edge |
| Offset Curve | Distance | Arrow on the face, across the curve, to the side where the offset lies |
| Surface Revolve | Angle | The turn handle of the solid Revolve |
| Surface Extrude | Taper | The taper handle of the solid Extrude |

On a curved face the arrow shows the normal at one point. That is enough for pulling, it does not say how large the gap is elsewhere.

## Examples

| Start | Pull | Result |
|---|---|---|
| Thicken a flat 40 × 30 mm surface by 2 mm | 3 mm out | Thickness 5 mm, volume 2,400 → 6,000 mm³ |
| The same | 7 mm to the other side | Thickness -5 mm, 6,000 mm³ on the other side |
| Extend one 30 mm edge of a flat 40 × 30 mm surface by 5 mm | 10 mm out | Distance 15 mm, area 1,350 → 1,650 mm² |
| Ruled Surface on a 40 mm edge, Normal, 10 mm | 5 mm out | Distance 15 mm, area 400 → 600 mm² |
| Offset Surface 5 mm | 8 mm to the other side | Distance -3 mm |
| Surface Revolve, 360 deg | Grip to 180° | Angle 180 deg, half the area |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- Extend with To Object or Each Other shows no arrow.
- Extend and Offset Curve stop above zero. Thicken and Offset Surface go through zero.
- Reverse Normal still shows its arrows only as a sign, they cannot be pulled.
- A field with just a parameter name changes the parameter. A formula has no arrow.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Case 28 of #33761, which already lists Thicken, Extend, Offset, Ruled, Revolve and Offset Curve. It says that a shown normal is only a sign unless it can be reversed, and that a distance that is not free must be hidden. Both are kept here.

Straight arrows can start now. Order: Thicken and Offset Surface, Extend, Ruled Surface, Offset Curve, then the angles.

Neighbours: #38665 (taper on an open curve) and #36979 (start offset) are about new values of Surface Extrude, #34045 about a thickness that changes across the sheet.
