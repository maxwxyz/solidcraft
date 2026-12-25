Curvature Comb, Minimum Radius: 3D sketch curves work, and the reply says how picked curves meet

Fixes #40201
Part of #40208

## Change

You draw a 3D spline for a rail, a tube or the edge of a surface and want to see whether it bends evenly and what its smallest radius is. Curvature Comb and Minimum Radius did that for flat sketch curves, body edges and faces, but refused every 3D sketch curve: they looked an id such as `w1` up only among the flat curves. The way round was to build a tube or a surface on the curve and pick its edge.

Both now take drawn 3D lines, arcs, splines and blends and linked 3D curves, alone or together with flat curves and edges, by command and by a click in the window. All combs of a call share one scale. A 3D curve is read from its exact form by the evaluation body edges already use, so its teeth stand on the same side as an edge's, on the outside of the bend. After a 3D point moves, the comb shows the new curve.

Where two of the picked curves or edges meet end to end (within 0.001 mm, the distance a sweep takes for one path), both replies now list the join:

```json
"joins": [{"curves": ["w2", "w3"], "at": [36.67, -27.33, 16.67], "angle_deg": 0.0, "curvature_jump_per_mm": 0.1}]
```

0° is tangent; no jump as well is curvature-continuous. The jump is the length of the difference between the two curvature vectors, so two arcs of the same radius that bend opposite ways do jump. `joins` is a new field, left out when nothing meets, and it covers flat curves and edges as well; every field that was there before keeps its value.

Refused, with the curve's name in the message: an id the sketch doesn't have, a brush stroke, a 3D point, and a linked curve known only as points. Straight lines between points would read as "straight", whatever the curve is.

Two choices to look at:

- **A linked helix is shown as it is stored.** The design keeps it as a cubic spline within a millionth of its size of the true helix. Its position is that close, its curvature is not: it ripples by up to 0.33 %. The comb shows this ripple, because a sweep along the helix follows the same spline. #40201 asks for 11.013 mm; the smallest radius reads 10.978 mm. Closing the gap needs a finer helix in the kernel, which changes the result of existing designs, so it is not part of this change.
- **Teeth at a spline's fit points.** A spline through points is one piece per span, and its curvature can jump at a fit point. Each piece therefore gets a tooth at both of its ends, so the jump shows; such a curve can have a few more teeth than `density` asks for.

Changes a default: no

## Validation

Measured with the command line built at 0637174700; the commits after it, up to f646342484, change only tests:

| Curve | Expected | Measured |
|---|---:|---:|
| 3D arc ⌀20 in a tilted plane, curvature at every tooth | 0.1 1/mm | 0.1000000 1/mm |
| the same, smallest radius | 10.000 mm | 10.000 mm |
| helix on a cylinder ⌀20, pitch 20 mm, mean over 2000 teeth | 0.09080 1/mm | 0.0908003 1/mm |
| the same, every tooth | 0.09080 1/mm | 0.09065 to 0.09109 1/mm |
| the same, smallest radius | 11.013 mm | 10.978 mm |
| 3D line | 0, no radius | 0, no radius |
| line running tangent into the arc ⌀20 | 0°, jump 0.1 1/mm | 0°, jump 0.1 1/mm |
| G2 blend between a line and the arc ⌀20, at both ends | 0°, jump below 0.0001 1/mm | 0°, jump below 1e-15 1/mm |

The bound on the helix: a cubic spline through points h radians apart lies r·h⁴/384 off the helix. With 4·10⁻⁵ mm allowed for this one that gives h² ≤ 0.0392, and the second derivative is off by at most h²/12 = 0.33 % of itself.

New tests, in the existing test files of each area:

- the three rows of the table; the helix within the bound above and its mean against the closed form
- the join of the tangent line and arc from either end, a square corner (90°), two flat curves, and a 3D line running on from a box edge
- a G2 blend between a line and the arc ⌀20: no angle and no jump at either end
- a flat circle, a drawn 3D arc, a linked edge and the edge itself in one call: one scale, every tooth outward
- a moved 3D point, its undo, and a deleted curve under a comb that is shown
- refused ids, a brush stroke and a curve known only as points, each named in the message
- the replies against their output schemas
- a click on a 3D arc with either tool in the window

Flat curves, edges and faces are unchanged: one script with a circle, lines, an arc, an ellipse, a fit-point and a control-point spline, three body edges and two faces gives the same combs and radii on `main` (757210624b) and with this change, byte for byte, apart from the new `joins` field.

Run at f646342484, all passing:

- `solidcraft-engine`: the sketch, inspection, schema and command registry tests (2384)
- `solidcraft-ui-egui`: the sketch tool, viewport overlay, 3D sketch and analysis tests (351)
- `solidcraft-doc`: the construction, curve and sketch tests (253)
- `cargo clippy --all-targets -- -D warnings` for these three crates
- `cargo xtask wasm`
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `kernel-cases --coverage`

Not run here: the full workspace test run, clippy for the other crates and the browser app's offline test.

## Screenshots

The same model, commands and camera, before on `main` at 757210624b, after with this change at 0637174700. The command line's picture draws sketch curves but not the comb the window shows, so the teeth of the reply are added as orange lines.

Before: the helix, the 3D line and the 3D arc are refused ("Sketch curve w1 (2) can no longer be found."); only the flat arc gets a comb.

![Before: only the flat arc has a comb](before.png)

After: all four are combed at one scale; the line has no teeth because it is straight.

![After: the helix, the 3D arc and the flat arc have combs](after.png)

## Integration status

Based on `main` at 757210624b. It merges without conflicts into `main` at 47d91ba1d8 (25 December 2026, 147 commits later); the tests were not run again on that merge. Open pull requests were not checked for overlap.
