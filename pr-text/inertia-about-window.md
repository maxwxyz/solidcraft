# Properties: pick an edge, axis or point to take the moment of inertia about

Branch: `claude/inertia-about-window` (on top of `claude/inertia-about-axis`)

---

## Change

The Properties window shows a part's moment of inertia about its center of mass. For a part that turns about an edge or a shaft, that is not the number you need. The window now has an **About** row, first under **Moment of inertia**. It starts at **Center of mass**, as today. Choose **Edge, axis or point** and click in the view:

- A straight or circular edge, a round face, a construction or origin axis or a sketch line shows **About this axis** and **Radius of gyration**.
- A vertex, a construction point or an origin shows the whole tensor about that point, in world axes.

Part of [#10998, the moment of inertia about a chosen axis, point or coordinate system](https://github.com/tangency-labs/solidcraft/issues/10998). It builds on the pull request that adds the axis and point to the commands. Coordinate systems wait for [#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372).

What to expect:

- The view marks the picked line or point while the window is open. The part does not move, and nothing goes on the Timeline or into the design.
- The pick belongs to the placement you clicked. It follows that placement when it is moved or turned, and the edge when the part changes size.
- If an edit takes the picked edge away, the row says "The picked geometry is no longer there: pick it again" and shows no value. A curved edge without an axis gives its reason, also without a value. The window never goes back to the center of mass on its own.
- Bodies without a known inertia are named and leave no value, as today.
- Escape ends the picking and keeps the window. The ✕ on the pick goes back to the center of mass, and so does opening the window again. While the window stays open, the pick stays, so you can click through several parts and compare them about the same shaft.

Picking uses the same selection field and the same picks in the view as every other tool. A flat face is not offered, as it has no axis. Texts are in the eight languages the interface needs.

Changes a default: no

## Validation

DRAFT: not filled in yet (validation2).

## Screenshots of the behavior (when observable)

DRAFT: not filled in yet (pictures).

## Integration status

DRAFT: not filled in yet (integration2).
