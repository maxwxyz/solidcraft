# Weldments: pull gussets, plates, caps, gaps and weld sizes in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I put a gusset into a corner and pull its legs until it clears the bolts. I put a foot plate under a post and pull it wider. Both are typical "until it looks right" sizes.

## Today

Checked in the web app 0.73.0.

| Tool | In the model | Where in the code |
|---|---|---|
| **Gusset** | Nothing | `dialogs_gusset.rs:53` |
| **Mounting Plate** | Nothing | `dialogs_frame_plate.rs:70` |
| **End Cap** | Nothing | `dialogs_end_cap.rs:56` |
| **Trim/Extend** | Nothing | `dialogs_frame.rs:2154` |
| **Weld** | Arrows for start and length once **From/To length** is on. A round point at a corner to click, not to pull. Nothing for the size | `canvas.rs:3087`, `dialogs_weld.rs:1085` |
| Frame Member, Rotate Member | Complete: marker and ring | `place_gizmo.rs:480`, `569` |

## Suggested behaviour

| Tool | Field | Handle |
|---|---|---|
| Gusset | Leg 1, Leg 2 | One arrow at the tip of each leg, along the support |
| Gusset | Thickness | Arrow square to the plate. With the placement in the centre both sides move. |
| Gusset | Offset | Arrow along the joint, second colour. It goes through zero. |
| Mounting Plate, rectangle | Width, Height | Arrows on two sides. The plate stays centred, so the size grows by twice the way. |
| Mounting Plate, round | Diameter | Arrow from the edge outwards |
| Mounting Plate | Thickness | Arrow square to the plate |
| Mounting Plate | X offset, Y offset, Angle | The marker and the ring that Frame Member has |
| End Cap | Thickness | Arrow along the member. Outward points away from the end, inward into the member. |
| Trim/Extend | Gap | Arrow at the cut, along the trimmed member |
| Weld, fillet | Throat or leg, whichever is chosen in the window | Arrow from the corner to the face of the weld, or along the leg |

Clip, relief, corner chamfer, inset and the hole pattern stay in the window at first.

![Handles for Gusset and Mounting Plate](images/weldments.png)

## Examples

| Start | Pull | Result |
|---|---|---|
| Gusset, legs 60 and 60 mm, Thickness 5 mm, no clip and no relief | Leg 1 by 20 mm | Leg 1 is 80 mm, volume 9,000 → 12,000 mm³ |
| Mounting Plate 100 × 100 × 8 mm, no holes | One side 10 mm out | Width 120 mm, still centred, volume 80,000 → 96,000 mm³ |
| End Cap, Thickness 3 mm, outward | 2 mm | Thickness 5 mm, length of the member unchanged |
| End Cap, Thickness 3 mm, inward | 2 mm into the member | Thickness 5 mm, total length unchanged |
| Trim/Extend, Gap 0 mm | 2 mm | Gap 2 mm |
| Fillet weld, throat 3 mm | 1 mm | Throat 4 mm, start and length unchanged |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- A leg that would leave its support stops at the edge of the face, or today's message appears and the last good plate stays visible.
- With several members one arrow changes the Gap of all of them, as the field does.
- The trim target itself gets no handle, only the gap.
- A field with just a parameter name changes the parameter. A formula has no handle.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Gusset, Mounting Plate, End Cap and Weld are in none of the 85 cases of #33761. Trim/Extend is in case 68, which says "Do not turn a trim target into a length handle". The gap is a value of its own, so the two do not collide.

Order: Gusset, Mounting Plate, End Cap, Trim/Extend, Weld. Each can be its own pull request.

Neighbours: #36486 and #41168 look for the largest gusset legs that fit. The arrows should stop at the same limit. Endplate Connector is case 31 of #33761 and has its own drawing in the window, it is not part of this issue.
