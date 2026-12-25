# Component Properties: the moment of inertia about an edge, an axis or a vertex you name

Branch: `claude/inertia-about-axis`

---

## Change

How hard a part is to turn depends on the line it turns about. `component.properties` and `occurrence.properties` gave the moment of inertia about the center of mass, and about a point with `about: [x, y, z]`. For a lid on its hinge or a lever on its shaft you had to work the rest out by hand. An edge or an axis was refused with "`about` must be a point [x, y, z] in mm".

Now `about` takes an axis or a picked point too. Part of [#10998, the moment of inertia about a chosen axis, point or coordinate system](https://github.com/tangency-labs/solidcraft/issues/10998). This is the first of three steps: the commands. The row in the Properties window comes next, on top of this one. Coordinate systems wait for [#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372).

```json
{ "component": "Block", "about": { "axis": { "edge": [20, 0, 0] } } }
```

```json
{ "inertia_about": { "axis": { "origin": [0, 0, 0], "direction": [1, 0, 0] }, "moment_g_mm2": 1720.0, "radius_of_gyration_mm": 12.91 } }
```

| You give | You get |
|---|---|
| `{"axis": …}`: a straight or circular edge, a cylinder, cone or torus face, `X`, `Y`, `Z`, a construction axis, a component's origin axis, a sketch line, or `{origin, dir}` | one moment about that line, and the radius of gyration |
| `{"point": …}`: a vertex, a construction point or an origin | the whole tensor about that point, in world axes |
| `[x, y, z]` | as before, unchanged |

How it decides:

- The moment about a line is uᵀ·I·u for the unit direction u through the center of mass, plus m·d² for the distance d to the line (the parallel-axis theorem). So it is the same whichever way the axis points. The radius of gyration is √(moment / mass).
- The line and the point come from the exact geometry, not from the mesh.
- A part placed twice has every edge twice. The pick is the edge of the placement it lies on. Where edges of two placements touch, `"body"` in the pick names the placed body as the view shows it, such as `Block (Block:2)`.
- Picks are where the design has the part. Moves not captured yet count, an exploded view does not.
- A pick never slides to a neighbour. If the edge is gone, or it is curved and has no axis, the command says why and gives no value.
- A body whose inertia is unknown makes the moment `null`, and `inertia_omitted_bodies` names it, as for the center of mass today. The value is never the sum of the rest.

The maths (`moment_about_line`, `radius_of_gyration`) is in `solidcore/crates/cad-geom`.

Changes a default: no

## Validation

DRAFT: not filled in yet (validation1).

## Screenshots of the behavior (when observable)

Nothing to see in this step: it adds command input and output. The window comes with the next pull request.

## Integration status

DRAFT: not filled in yet (integration1).
