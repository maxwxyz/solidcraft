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
- A pick never slides to a neighbour: the point has to lie on the edge, within 0.2 % of the body's size as for other picks. If the edge is gone, or it is curved and has no axis, the command says why and gives no value.
- A body whose inertia is unknown makes the moment `null`, and `inertia_omitted_bodies` names it, as for the center of mass today. The value is never the sum of the rest.

The maths (`moment_about_line`, `radius_of_gyration`) is in `solidcore/crates/cad-geom`.

Changes a default: no

## Validation

Run on 3e9317238b.

The block of the issue: 40 × 20 × 10 mm, one corner at the origin, default material, 10.32 g. The tests hold each value to a relative 1e-9.

| About | Expected | Result |
|---|---|---|
| center of mass (unchanged) | 430, 1462, 1720 g·mm² | the same |
| bottom edge along X, m (20² + 10²) / 3 | 1720 g·mm², radius √(500/3) = 12.91 mm | the same |
| diagonal of the bottom face, either way | 894.4 g·mm², radius 9.309 mm | the same |
| line through the center of mass along Z | 1720 g·mm² | the same |
| corner at 40, 20, 10 | m (a² + b²) / 3 on the diagonal, −m·a·b / 4 beside it | the same, and equal to `about: [40, 20, 10]` |

- `cargo test -p solidcraft-engine --lib -- component::properties::tests`: 48 passed. Five are new:
  - the block's values above;
  - a cylinder about its round face, its circular edge, its origin axis, a construction axis and point and a sketch line (m·r²/2 about its own axis);
  - a part moved, turned, with moves not captured and in an exploded view keeps 1720 g·mm² about its own edge;
  - an edge of the second placement is that placement's, also where edges of both cross;
  - 16 refusals with their reasons: an edge or vertex rounded away (picked by name, and by a point 0.3 mm from the new edges), an ellipse edge, a flat face, a body, axis or point that does not exist, and malformed input.
- The existing test of a body with unknown inertia also checks that the moment about an axis is `null` and that the body is named.
- `cargo test -p solidcraft-engine --test integration -- schema::component`: 24 passed (what `about` accepts and refuses, and the reply against its schema).
- `cargo test -p solidcraft-engine --lib -- schema::tests:: hostile_params_never cmd::mass_properties cmd::construct crash_share::tests::every_commands script_api::tests recipe`: 123 passed.
- `cargo test -p cad-geom --lib -- mass` in `solidcore/`: 6 passed, 3 of them new (the closed forms, a block 3.7 km from the world origin still gives 1720 g·mm², and no mass or no direction gives no value).
- `cargo xtask lists`, `app-geometry`, `layers`, `mesh-decisions` and `skills`: no findings.

The app crates were built without optimisation to fit the machine's memory; that changes speed, not results.

Not run here: clippy, the wasm build, `cargo xtask i18n` and the full test suites. CI runs them.

Test change: `tests/units/length_fields.txt` lists every point and length field of every command by its path. `about` now has its own schema type, so its two old lines are replaced by the new paths; the test that owns the list wrote it (`LENGTH_FIELDS_BLESS=1`). No expected value changed.

## Screenshots of the behavior (when observable)

Nothing to see in this step: it adds command input and output. The window comes with the next pull request.

## Integration status

Built on upstream `main` at 0b976da3bc. A trial merge with `main` at df6894798a had no conflicts. No open pull request does the same (checked on 25 December 2026). [#39806, a mass of its own for a body](https://github.com/tangency-labs/solidcraft/pull/39806), touches the same totals and may need a look when both are in.
