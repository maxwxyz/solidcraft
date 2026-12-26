# Extrude: handles for the offset of the start, the wall thickness and the taper on both sides

Part of the [list of all handles](main-issue.md).

## What I want to do

I start an extrusion 5 mm above the sketch, or I extrude a thin wall, and want to pull these values too. Distance already works, and so does the taper with One Side.

## Today

Extrude has the most handles of all tools: arrows for Distance and Distance 2, an arrow for the offset from a target object, a dot that opens the second side, and with One Side a handle for the taper (`canvas.rs:1409`, `1641`, `1872`, `2760`, `4364`). Checked in the web app 0.73.0. These values have no handle:

| Field | Shown when |
|---|---|
| Offset of the start (`dialogs_dense.rs:1311`) | Start is Offset or From Object |
| Wall Thickness, and the second one with **Two Sides** | Thin |
| Taper and Taper 2 (`canvas.rs:1641` asks for One Side) | Two Sides |
| Taper | Symmetric |

## Suggested behaviour

| Field | Handle |
|---|---|
| Offset of the start | Arrow from the sketch, or from the picked object, to the start of the body, second colour. It goes through zero. With Start set to Profile Plane there is no arrow, so a simple extrusion looks as before. |
| Wall Thickness | Arrow across the wall at the middle of the longest line of the profile. Wall Location decides which way it points: Inside, Outside, or both ways for Center. With Two Sides there are two arrows. |
| Taper with Two Sides | The taper handle at the end of the first side, as with One Side today |
| Taper 2 | The same handle at the end of the second side. While Taper 2 is empty the second side follows Taper, as the build does today |
| Taper with symmetric | One handle, both ends follow |

No taper handle where the window offers no taper: a thin wall on two sides or symmetric, and symmetric with an offset (`extrude_taper_shown`, `dialogs.rs:202`).

## Examples

Square of 20 × 20 mm, Distance 10 mm.

| Start | Pull | Result |
|---|---|---|
| Start is Offset, 1 mm | 4 mm further | Offset 5 mm, the body lies between 5 and 15 mm, volume still 4,000 mm³ |
| Thin, Inside, 2 mm | 1 mm inwards | Wall Thickness 3 mm, volume 1,440 → 2,040 mm³ |
| Two Sides, 10 and 10 mm, Taper 2 is 0 | First taper to 5° | Taper is 5 deg, second side unchanged |
| The same | Second taper to 5° | Taper 2 is 5 deg, first side unchanged |

## Done when

- The examples give these numbers, for a new extrusion and in Edit Feature.
- A plain extrusion shows exactly the handles it shows today.
- The wall arrow stops before the inside closes.
- A field with just a parameter name changes the parameter. A formula has no arrow.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600, with Distance, Distance 2, both tapers and the Offset of the start at once.

## Fits into

Cases 17, 18, 19 and 84 of #33761. **Please wait for #34589.** It moves Extrude to the shared handles and removes the old taper handle. Work on `canvas.rs` before that would collide with it. The review of #34589 already covers two cases where its taper handle is missing, those are not repeated here. It also speaks of linked tapers, so please check after the merge what is still missing with Two Sides.

Neighbours: #33465 asks for a different taper per axis, #22918 is about the direction flipping after 0° is typed.
