# Inspect: the exact draft and curvature of a body at one point, by command

Branch: `claude/inspect-value-at`, for [#40558](https://github.com/tangency-labs/solidcraft/pull/40558)

---

## Change

You want to know how much draft a wall has, or how tight a rounded face is, at one point of a part. Draft Analysis and Curvature Map Analysis only colour the body in the window, so a script or an agent gets no number from them. Minimum Radius Analysis gives a number, but the smallest radius of a whole face, not the one at your point.

The new command `inspect.value_at` takes a body and a point on it and gives the values there: the draft to a pull direction, and the curvature with its smallest radius. It only reads; the design and its undo steps stay as they are.

- The point may lie on the display mesh, slightly off the true surface. The command moves it to the nearest point of the exact face first and returns that point as `at`. All values are read there, so they don't depend on the display quality.
- `draft_deg` is 90° minus the angle between the outward normal and the pull. It is positive where the face looks along the pull, as in Draft Analysis. Without a `pull` it is measured to +Z.
- Curvature is positive where the surface is round like a shaft and negative where it is hollow like a bore. A flat face has no radius (`null`).
- At the tip of a cone there is no direction. The reply then has no draft and no curvature, `normal` is `null`, and `note` says why.
- A point more than 1 mm from the body is refused, and the message says how far away it is. On a body larger than about 330 mm the limit is 0.3 % of its size, because the coarsest display mesh may lie that far off.

This is the first step: the command and the numbers only. Thickness, overhang and the label at the pointer are later steps.

Part of #39290.

Choices to look at:

- **Mesh bodies are refused**, as the other exact point queries do (`inspect.distance_to_body`, `inspect.classify_points`). `exact` is therefore always `true` for now. The field is there so that a later answer from a triangle can say `false`.
- **`values` has to be given.** A value added later then doesn't change what an existing call returns.
- **On an edge** one of the faces that meet there answers, and `face` says which one.
- The command is not on the ribbon. It is for scripts and agents, and for the label at the pointer later.

Changes a default: no

## Validation

Measured with the command line built from acfaa67c0a:

| Case | Expected | Measured |
|---|---:|---:|
| Cylinder ⌀20, 72 points on the wall, smallest radius | 10.00 mm | 10.000000 mm at all |
| The same, 72 points in the middle between two corners of a 24-sided mesh (0.086 mm inside the wall) | 10.00 mm | 10.000000 mm at all |
| Ball of radius 10 mm, 25 points, both curvatures | 0.100 1/mm | 0.100000 1/mm at all |
| Flat face, both curvatures and radius | 0, 0, no radius | 0, 0, `null` |
| Wall with 3° taper, 12 points on four sides, pull +Z | 3.00° | 3.000000° at all |
| The same, pull −Z | −3.00° | −3.000000° at all |
| Tip of a cone | no values, with a reason | `normal: null`, "the face has no normal at that point" |

The largest difference from the expected value is below 1e-12.

What is refused, and the message:

| Call | Message |
|---|---|
| A point 5 mm away | the point is 5.000 mm from `Shaft`; give a point on it, at most 1.000 mm off |
| A point 900 km away | the point is at least 899999960 mm from `Shaft`; give a point on it, at most 1.000 mm off |
| A body that doesn't exist | no body `Nope` |
| Pull `[0, 0, 0]` or `[1e300, 0, 0]` | `pull` must be X, Y, Z or a non-zero [x, y, z] |
| `null` (what NaN becomes in JSON) or `1e300` as a coordinate | `at` must be a point [x, y, z] of numbers |
| `values: ["thickness"]` | `values[0]`: unknown variant `thickness`, expected `draft` or `curvature` |
| `values: []` | `values` must name at least one of draft and curvature |

Five new tests in the existing test file of the inspection commands check these values and refusals. They also check:

- the middles of the display mesh's own triangles at every display quality, and the same reply to the last digit for one point whichever quality is set
- a bore of radius 4 mm: −0.25 1/mm
- the draft of a placed copy of the tapered part, read where the copy is
- a cone half way up: its draft and its radius against the closed form
- a mesh body, a point inside the body and a missing `values`, each refused with a reason in every parameter check mode
- the replies against their output schema, and that the design stays unchanged

Run at acfaa67c0a:

- `solidcraft-engine`: the 5 new tests, all schema tests (416 with the new ones), and the registry, plugin, inspection, surface analysis, rib and hostile parameter tests, `hostile_params_never_panic` among them (392): all passed, 1 benchmark is marked ignored
- `solidcraft-ui-egui`: the tests of remote calls, of readings answered from a copy of the design, and of the message catalogs (141): all passed, 2 are marked ignored
- `cargo clippy --all-targets -- -D warnings` for these two crates: clean
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `kernel-cases --coverage`: all passed

Not run here: the full workspace test run, clippy for the other crates, and the browser build.

## Screenshots of the behavior

The command has no window or button, so there is no picture of it. The tables above and this call show what it does. The point is 0.1 mm inside a cylinder ⌀20:

```json
{"command": "inspect.value_at", "params": {"body": "Shaft", "at": [7, 7, 13], "values": ["draft", "curvature"], "pull": [0, 0, 1]}}
```

The reply, as the command line printed it:

```json
{"at": [7.071067811865472, 7.071067811865478, 13.0], "body": "Shaft", "curvature": {"max_per_mm": 0.10000000000000002, "min_per_mm": 0.0, "min_radius_mm": 9.999999999999998}, "draft_deg": 0.0, "exact": true, "face": 0, "normal": [0.707106781186547, 0.707106781186548, 0.0]}
```

And one on the wall with 3° taper:

```json
{"command": "inspect.value_at", "params": {"body": "Housing", "at": [200.5, 12, 10], "values": ["draft", "curvature"], "pull": [0, 0, 1]}}
```

```json
{"at": [200.5240118424962, 12.0, 9.998741592658282], "body": "Housing", "curvature": {"max_per_mm": 0.0, "min_per_mm": 0.0, "min_radius_mm": null}, "draft_deg": 2.999999999999986, "exact": true, "face": 4, "normal": [-0.9986295347545739, 0.0, 0.05233595624294376]}
```

## Integration status

Based on `main` at 47d91ba1d8 (25 December 2026). That was still the newest commit of `main` when this text was written, so there was nothing to merge. Open pull requests were not checked for overlap.
