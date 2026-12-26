# Fillet and Chamfer: one handle for each radius, both distances and the angle

Part of the [list of all handles](main-issue.md).

## What I want to do

A fillet should start at 2 mm and end at 5 mm. I want to pull the start and the end of the edge separately. For a chamfer I want to turn the angle.

## Today

Checked in the web app 0.73.0.

| Case | In the model | Where in the code |
|---|---|---|
| Fillet, one radius or a chord length | Arrow | `canvas.rs:241` |
| Fillet, spline | A grip for each control radius | `canvas.rs:3728` |
| Fillet, variable with start, middle and end radius | Nothing | `dialogs.rs:2707`, rows `dialogs_dense.rs:760` |
| Fillet, two distances | Nothing | `dialogs.rs:2707` |
| Chamfer, one or two distances | Arrows along both faces | `canvas.rs:656` |
| Chamfer, distance and angle | Arrow for the distance, nothing for the angle | `canvas.rs:656` |
| Vertex Chamfer | A box for the first distance, no arrow | `tool_definitions.rs:14` |
| Surface Fillet, Surface Chamfer | Nothing | `dialogs_surface.rs:684`, `688` |

## Suggested behaviour

- **Variable fillet.** One arrow at the start, one at the end and one for each middle point, each at its place on the edge. An arrow changes only its own radius. The place of a middle point is a diamond that slides along the edge (field Position).
- **Two distances.** Two arrows along the two faces, as Chamfer has them. Swapping the sides swaps the arrows.
- **Chamfer angle.** A turn handle at the edge, from the first face, in the plane square to the edge.
- **Vertex Chamfer.** Three arrows along the three edges. If Distance 2 and Distance 3 are empty, one arrow moves all three, as the fields do.
- **Surface Fillet and Surface Chamfer.** The same arrows, at the middle of the seam between the two surfaces.

A tangent chain or several picked edges get one set of handles, at the first picked edge. If edges have their own radius, the arrow belongs to the edge that is active in the window.

## Examples

| Start | Pull | Result |
|---|---|---|
| Edge of 40 mm, variable, start 2 mm, end 2 mm | End arrow 3 mm | End Radius 5 mm, start still 2 mm |
| Edge of 40 mm, chamfer 4 mm and 45° | Grip to 30° | Angle 30 deg, distance still 4 mm, the removed volume goes from 320.0 to 184.8 mm³ |
| Corner of a box, Vertex Chamfer 5 mm | 3 mm along an edge | Distance 8 mm, removed volume 20.83 → 85.33 mm³ |
| Two distances 3 and 3 mm | Second arrow 2 mm | Distance 2 is 5 mm, Distance 1 still 3 mm |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- The arrows stop at the largest radius that fits, as the arrow of a constant fillet does today (`blend_drag_cap`, `canvas.rs:3556`).
- Middle points keep their order when they slide along the edge.
- A field with just a parameter name changes the parameter. A formula has no arrow.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600: on an edge with a start, one middle and an end radius every grip can be reached. If the edge is too short on the screen, start and end stay.

## Fits into

Case 20 of #33761. It asks not to treat setback, radius and chord as the same thing. The number beside each arrow therefore carries its name.

Order: variable fillet, two distances, chamfer angle, Vertex Chamfer, then the two surface tools. The first three help most.

Neighbours: #27544 (a fillet jumps in steps while pulling), #32457 (first chamfer distance follows the arrow) and #40344 (a type for each group of edges). #32457 should go first, because it decides which side the first distance is on.
