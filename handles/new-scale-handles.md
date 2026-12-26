# Scale: pull a corner to change the factor

Part of the [list of all handles](main-issue.md).

## What I want to do

I scale a part until it fits next to another one. I want to pull a corner of its box and see the factor.

## Today

Checked in the web app 0.73.0.

Scale shows a box for the uniform factor in the middle of the body, and nothing for X, Y and Z (`tool_definitions.rs:27`, `dialogs.rs:2766`). There is nothing to pull. A comment in `canvas.rs:266` explains it for the sketch tool: a factor is not a length, and the square handle it wants is a change of its own. This is that change for the 3D tool.

## Suggested behaviour

While the window is open, the model shows the box around the picked bodies with square grips.

| Type | Field | Handle |
|---|---|---|
| Uniform | Scale factor | One square grip at the corner that is farthest from the base point |
| Per axis | X, Y, Z | One square grip on each of the three faces away from the base point |

- The base point does not move. The grip stays under the pointer. The factor is the new distance from the base point divided by the old one.
- Factors go in steps of 0.05, Ctrl/Cmd or Alt pulls freely.
- A factor stops above zero. The body is never mirrored by pulling.
- If the base point lies on the face or the corner where the grip would be, the grip moves to the opposite one.

The step of 0.05 is my suggestion. The steps for lengths follow the zoom and do not fit a factor.

![Square grip at the corner, second grips for separate axes](images/scale-sweep.png)

## Examples

Cube of 20 mm, base point at one corner.

| Start | Pull | Result |
|---|---|---|
| Uniform, factor 1 | Opposite corner, until the edge is 30 mm | Factor 1.5, volume 8,000 → 27,000 mm³ |
| Per axis, 1, 1, 1 | X grip 20 mm out | X is 2, Y and Z are 1, volume 16,000 mm³ |
| Uniform, base point in the centre | Corner, until the edge is 10 mm | Factor 0.5, volume 1,000 mm³, the centre has not moved |

## Done when

- The examples give these numbers, for a new feature and in Edit Feature.
- The base point is at the same coordinates before and after a pull.
- Two picked bodies share one box and one set of grips.
- A factor that is just a parameter name changes the parameter. A formula has no grip.
- Esc during a pull brings back the old value. After OK one Undo removes the feature.
- 1280 × 720 and 960 × 600.

## Fits into

Case 78 of #33761. The square grip is a new mark, so this should wait for #34576.

Neighbour: #25979 asks to scale by a known distance between two points. That is a different way to enter the same factor and both can live side by side. A sketch can take the same grip later.
