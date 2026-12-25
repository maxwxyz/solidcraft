# Construct: axes along the principal axes of inertia that follow the bodies and their materials

Branch: `claude/mass-principal-axes`, on top of `claude/mass-center-point`

---

## Change

Properties shows the principal axes of inertia, the three directions a body turns about without wobbling. You could read them, but not use them: a revolve, a joint or a pattern needs an axis in the design.

Axis Along Principal Axis, in the Construct menu, makes construction axes there. Pick one or more bodies and choose axis 1, 2 or 3, or all three in one undo step. The axes go through the center of mass and are worked out again on every rebuild. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). It is the second of three steps and builds on Point at Center of Mass.

```json
construct.axis.principal { "bodies": ["Block"], "which": 1 }
construct.axis.principal { "bodies": ["Block"], "which": "all", "name": "Balance" }
```

How it decides:

- The numbers and directions are those Properties shows: axis 1 has the smallest moment of inertia, axis 3 the largest, and the three are right-handed.
- If an edit makes two moments change places, their axes change places too. The help text says so.
- Some shapes leave a direction free. Across a round rod every direction is as good as the next. The axis then takes the nearest axis of the component, and its step says that the shape does not fix the direction. Two moments count as equal within 0.1 % of the largest, the limit Properties already used.
- Which bodies count, what they weigh, and what happens to a renamed, joined or deleted body is the same as for Point at Center of Mass.
- `all` makes three separate steps. Each can be edited, renamed or deleted alone.

The new maths (`weighted_inertia`, `shifted_inertia`) is in `solidcore/crates/cad-geom`. The icon is original, drawn for this change.

Changes a default: no

## Validation

DRAFT: not filled in yet (validation2).

## Screenshots of the behavior (when observable)

To be added.

## Integration status

DRAFT: not filled in yet (integration2).
