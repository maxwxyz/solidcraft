# Properties: buttons that make a point at the center of mass and axes along the principal axes

Branch: `claude/mass-datum-buttons`, on top of `claude/mass-principal-axes`

---

## Change

The Properties window shows where the center of mass is and how the principal axes run. To use them in the design you had to close the window, find the two Construct commands and pick the same bodies again.

Now the window has two buttons, Create Point and Create Axes. They make the construction point and the three construction axes for the bodies the window shows. Each click is one undo step. What they make are steps of the timeline, so they follow later changes of the design and are not a copy of the figures. The window stays open. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). It is the last of three steps and builds on Point at Center of Mass and Axis Along Principal Axis.

How it decides:

- The buttons are there only when something the window shows has a mass. A surface body alone has none.
- For one of several placements of a part, the point goes to the placement the window shows.
- If the commands refuse the bodies, for example because they belong to a component other than the active one, the status line gives the reason and nothing is made.

A button for a coordinate system waits for [#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372).

Changes a default: no

## Validation

DRAFT: not filled in yet (validation3).

## Screenshots of the behavior (when observable)

To be added: the window at 1280×720 with both buttons, the result in the view and the timeline, and a small window.

## Integration status

DRAFT: not filled in yet (integration3).
