# Shell, Dome, Emboss and Bounding Solid: pull the main size with an arrow in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I hollow out a housing, put a dome on a pin or raise a logo, and pull the size right there in the model. I want to see which way the wall or the shape grows while I pull.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Shell** | Arrow for Thickness, but only if the first pick is a flat face. It stands on the face that is removed and always points into the body. It looks the same for Inside, Outside and Both. | `canvas.rs:244`, direction choice `dialogs_dense.rs:2145` |
| **Dome** | A box for Height, no arrow | `tool_definitions.rs:9`, `canvas.rs:278` |
| **Emboss** | A box for Depth, no arrow. Offset and angle have a marker and a ring if **Placement handles** is on | `tool_definitions.rs:54`, `place_gizmo/emboss.rs` |
| **Bounding Solid** | A box for Margin in the middle of the part, no arrow | `tool_definitions.rs:100` |

The box is there because the tools name their main value. The arrow is missing because `canvas::anchor()` gives no direction for them.

![Dome in the web app 0.73.0: a value box in the model, no arrow](images/today-dome-box.png)

## Suggested behaviour

| Tool | Field | Arrow |
|---|---|---|
| Shell | Thickness | At the rim of the opening, across the wall. **Inside**: from the outer face inwards. **Outside**: from the old face outwards. **Both**: across the whole wall. For a closed shell (no face picked) and for a curved first pick the arrow stands on the largest flat face that stays, or there is only the box if there is none. |
| Dome | Height | From the middle of the picked face along its outward normal |
| Emboss | Depth | From the middle of the profile on the target face. **Emboss** points out of the part, **Deboss** into it. On a curved face it follows the normal at that point. |
| Bounding Solid | Margin | On the middle of the top face of the box, outwards. All six sides move together, as the field says. |

All four values must stay above zero, except Margin, where 0 is a tight box.

![Shell arrow for Inside, Outside and Both](images/shell-direction.png)

For Emboss the arrow only shows Depth. The offset marker and the ring stay as they are.

## Examples

| Start | Pull | Result |
|---|---|---|
| Box 40 × 30 × 20 mm, Shell, top removed, Inside, 2 mm | 1 mm inwards | Thickness 3 mm, volume 7,152 → 10,128 mm³, outside still 40 × 30 × 20 |
| The same with Outside, 2 mm | 1 mm outwards | Thickness 3 mm, outside 44 × 34 × 22 → 46 × 36 × 23 mm |
| Cylinder ⌀20 mm, Dome on top, Height 5 mm | 5 mm up | Height 10 mm, the added volume goes from 1,047.2 to 2,094.4 mm³ |
| Emboss of a 10 × 10 mm square, Depth 1 mm | 1 mm out | Depth 2 mm, added volume 100 → 200 mm³ |
| Bounding Solid around 40 × 30 × 20 mm, Margin 2 mm | 3 mm out | Margin 5 mm, box 44 × 34 × 24 → 50 × 40 × 30 mm |

## Done when

- The examples above give these numbers, for a new feature and in Edit Feature.
- Changing Inside, Outside and Both moves the Shell arrow to the right side at once.
- Changing Emboss to Deboss turns the arrow round. Depth keeps its number.
- A field with just a parameter name changes the parameter. A field with a formula has no arrow.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600: the arrow, its value and the window do not cover each other.

## Fits into

Cases 5 (Emboss), 21 (Shell) and 29 (Dome, Bounding Solid) of #33761. It needs only a place and a direction for the arrow that exists, so it can start now and in small parts. Shell first, it is used most.

Neighbours: #40209 asks for a depth in Shell, #17043 for a margin per side in Bounding Solid. If one of them comes, its new fields can use the same arrows. #25634 changes Emboss (direction and several faces) and should go first, then the Depth arrow follows its direction.
