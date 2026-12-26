# Hole: pull the diameter, the counterbore and the countersink in the model

Part of the [list of all handles](main-issue.md).

## What I want to do

I place a hole and make it bigger until it looks right next to the edge. Then I pull the counterbore until the screw head fits. Today I can only pull the depth.

## Today

Checked in the web app 0.73.0.

- An arrow for **Depth** (`canvas.rs:1675`). Pulling it also turns Through All into a fixed depth.
- A box for **Diameter** at the hole, but no arrow (`dialogs.rs:2727`).
- Boxes for the distances to picked edges (`hole_refs.rs`).
- A marker for the position, if the preference **Move by click or drag** for holes is on.
- Nothing in the model for the counterbore, the countersink and their depth or angle (`dialogs_hole.rs:237` lists the sizes).

#33850 lets you pull the diameter and depth of a **finished** hole after a click on its face. This issue is about the open window.

## Suggested behaviour

| Field | Handle | Shown when |
|---|---|---|
| Diameter | Arrow from the wall of the hole outwards | Simple hole. Not for a tapped or a clearance hole, there the size comes from the list |
| Depth | As today | Not with To Object |
| Counterbore ⌀ | Arrow from the wall of the counterbore outwards, second colour | Counterbore |
| Counterbore depth | Arrow from the top face to the floor of the counterbore, second colour | Counterbore |
| Countersink ⌀ | Arrow from the upper edge outwards, second colour | Countersink |
| Countersink angle | Grip on an arc between the two sides of the cone | Countersink |

The wall follows the pointer. If I pull 1 mm, the diameter grows by 2 mm.

With several holes the handles stand at one hole only, the first one, and change all of them.

Thread depth, Tip Angle, Bridge, Head clearance and the sizes of a seat on the far side stay in the window at first.

![Section through a counterbore and a countersink with their handles](images/hole-sizes.png)

**Limits.** A counterbore or countersink cannot be pulled smaller than the hole. The hole cannot be pulled wider than its counterbore. The arrow stops there. So a pull never ends in an error message.

**Many handles in a small place.** A small hole with a counterbore has four arrows. Depth and counterbore depth run side by side, not on one line. Diameter and counterbore ⌀ point in different directions, 90° apart. If two grips would still be closer than 24 px, only the value that has the keyboard keeps its grip, otherwise Diameter and Depth. After zooming in, all are back.

## Examples

Plate 40 × 40 × 10 mm.

| Start | Pull | Result |
|---|---|---|
| Hole ⌀6 mm, Through All | Wall 2 mm outwards | Diameter 10 mm, volume 15,717.3 → 15,214.6 mm³, still Through All |
| Counterbore ⌀11 × 4 mm on it | Wall 1 mm outwards | Counterbore ⌀ 13 mm, hole unchanged |
| The same | Floor 2 mm down | Counterbore depth 6 mm |
| Countersink ⌀12 mm, 90° | Grip to 80° | Countersink angle 80 deg, ⌀ unchanged |
| Hole tapped M6 | | no arrow for the diameter |

## Done when

- The examples give these numbers, for a new hole and in Edit Feature.
- Pulling the diameter wall inwards on the ⌀10 mm hole stops one step above zero.
- Pulling the hole wall beyond the counterbore stops at the counterbore ⌀.
- A diameter that is just a parameter name changes the parameter. With a formula there is no arrow.
- The Depth arrow and the edge distances work as before.
- Esc during a pull brings back the old value. After OK one Undo removes the hole.
- 1280 × 720 and 960 × 600, with a ⌀6 mm counterbore hole filling a quarter of the view height: every grip can be reached.

## Fits into

Case 3 of #33761. That row also says to hide the depth with Through All and the diameter of tapped and clearance holes. For the diameter I follow it. For the depth `main` does something useful today (pulling ends Through All), so I would keep that unless the maintainers want it changed.

Diameter is the first step, it needs one straight arrow. Then counterbore, then countersink. #36051 and #32100 are about other values of the same window.
