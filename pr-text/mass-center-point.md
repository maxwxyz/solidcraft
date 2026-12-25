# Construct: a point at the center of mass that follows the bodies and their materials

Branch: `claude/mass-center-point`

---

## Change

The center of mass was only a figure to read. To hang a part from it, put a sketch on it or place a joint there, you had to type its coordinates into a point, and do it again after every change of the design.

Point at Center of Mass, in the Construct menu, makes a construction point there. It is a step of the timeline: pick one or more bodies, and the point is worked out again on every rebuild. Sketches, planes, joints and patterns use it like any other construction point. Edit Feature opens it again with its bodies. Part of [#36623, a point and axes that follow the mass](https://github.com/tangency-labs/solidcraft/issues/36623). This is the first of three steps. The axes and the buttons in the Properties window build on it.

```json
construct.point.mass_center { "bodies": ["A", "B"], "name": "Balance" }
```

How it decides:

- It weighs the bodies as the Center of Mass command does: exact volume times the density of the material. Both now use the same code (`crates/doc/src/weigh.rs`), so the two agree.
- It takes the bodies as they are at its step. A change to their shape, their material or Include in Mass moves it. A cut made after it does not.
- One later step does move it: a Move of all its bodies takes the point along, as it does for any construction built on bodies ([#10127](https://github.com/tangency-labs/solidcraft/issues/10127)). The `leave` list of the Move keeps it in place.
- Bodies left out of the mass do not count. A surface body does not count either, and the step says so.
- A renamed body is still found. A body joined into another by Combine counts as the body it is part of now, and the step says so.
- If a body is gone, or none of them has a mass, the step fails with the reason. It never falls back to the origin or to the bodies that are left.
- In a component the point is in that component's coordinates, so it moves with the component.
- A design without such a step does no extra mass calculation.

Not part of this: one point for a whole assembly with moving parts.

Changes a default: no

## Validation

DRAFT: not filled in yet (validation1).

## Screenshots of the behavior (when observable)

To be added.

## Integration status

DRAFT: not filled in yet (integration1).
