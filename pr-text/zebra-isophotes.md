# Zebra Analysis: stripes that stay on the model when you turn the view (isophotes)

Branch: `claude/zebra-isophotes`, for [#40706](https://github.com/tangency-labs/solidcraft/pull/40706)

---

## Change

Zebra Analysis shows how smoothly faces join. Its stripes are light bars mirrored to your eye, so they run over the model as soon as you turn the view. That makes it hard to look at one spot from two sides, or to compare two pictures.

Zebra now has a second pattern, **Isophotes**. Each stripe joins the points where the surface has the same angle to a light. The view plays no part in it, so the stripes stay in place when you turn the model.

- In Zebra's details there is a new row **Pattern** with Reflection and Isophotes. With Isophotes there is also **Light**: X, Y or Z.
- The command `inspect.zebra` takes `pattern` (`reflection` or `isophote`) and `light` with a `direction`, which may be any direction: `{"pattern": "isophote", "light": {"direction": [2, -2, 3]}, "stripes": 12}`.
- Reflection stays the default. Without the new parameters the picture and the reply are the same as before.

How to read the lines where two faces meet: a line that is broken at the edge means only the position fits. A line with a corner means the direction fits too, but not the curvature. A smooth line means the curvature fits as well.

Like the reflection, this is only a display. It uses the normals of the display mesh, and no number or decision comes from it.

This is the first step of the issue. Highlight lines, several lights and picking the light's direction from the model are not in it, and nothing offers them yet.

Part of #39291.

Choices to look at:

- **It is a choice inside Zebra**, not a new button, as the issue proposes.
- **A flat face has one colour**, because it has one angle to the light. Lines show on curved faces only. In the issue's example, a flat face and a ⌀20 round, you therefore don't see a line cross the edge. You see that the round starts in the colour of the flat face. A chamfer in the round's place changes colour right at the edge. The corner in a line shows where two curved faces meet, such as a rod and its round end.
- **The light has no front and back.** A light along +Z and one along −Z give the same picture, so X, Y and Z are enough in the details, and a face looks the same whichever way its normal points.
- **With a whole number of stripes, faces square to the light and faces along it lie in the middle of a stripe**, not on its edge. They keep one steady colour.
- **`light` without `pattern: isophote` is refused** instead of ignored, because a reflection has no light to place.

Changes a default: no

## Validation

Measured in pictures from the command line at 33.3 pixels per mm (built from 9a2cd65235; since then only texts, tests and one comment changed):

| Case | Expected | Measured |
|---|---:|---:|
| Ball of radius 15 mm, light along Z, 12 stripes: heights of the 24 stripe edges in the middle | 0.625 mm, 1.875 mm, … 14.375 mm, up and down | the same within 0.03 mm, less than one pixel |
| The same, 6 mm to the left and to the right of the middle | the same heights | the same heights to the pixel |
| 3066 places on the ball seen from two views, light 2, −2, 3 | the same colour in both | 3039 the same, the other 27 less than one pixel from a stripe's edge |
| The same places with Reflection, for comparison | the stripes move | 1541 of 3066 have another colour |
| Reflection before and after this change, two views | the same picture | the same files, byte for byte |

What is refused, and the message:

| Call | Message |
|---|---|
| `pattern: "highlight"` | `pattern`: unknown variant `highlight`, expected `reflection` or `isophote` |
| `light` without `pattern: "isophote"` | `light` needs `pattern`: "isophote"; a reflection has no light to place |
| `light: [0, 0, 1]` | `light` must be an object, such as {"direction": [0, 0, 1]} |
| `light: {}` | `light.direction` is required |
| `direction: [0, 0, 0]` or `[0, 0, 1e300]` | `light.direction` must be X, Y, Z or a non-zero [x, y, z] |

New tests, all in existing test files:

- the picture on a ball against the definition, for a light along Z and for a tilted light in two views
- a ⌀20 rod with a round end: the lines run straight along the rod, go on across the join and turn away behind it
- a box with a ⌀20 round and one with a chamfer: one colour on each flat face, the round takes over the colour of the top, the chamfer doesn't
- what is sent to the graphics card for a reflection, unchanged, and for isophotes
- the command: replies, refusals in every parameter check mode, and a session's saved state without the new field
- Zebra's details: switching the pattern, the light's row only with Isophotes, and each change keeps the other settings

One existing test read the stripes as the first row of the details. It finds the row by its name now, because Pattern comes first.

Run at 5f796ff9dd, or at an earlier commit of this branch whose code for that part is the same:

- `solidcraft-gpu`: all 7 tests of the analysis pictures and all 23 of the headless pictures, `zebra_on_flat_faces_holds_still_while_the_view_turns` among them: passed. They ran on a software graphics driver.
- `solidcraft-viewport-gpu` (201 passed, 4 marked ignored) and `solidcraft-viewport` (126 passed, 1 marked ignored). They include the checks that the shader is valid and translates for OpenGL and Direct3D.
- `solidcraft-engine`: the schema, surface analysis, status, inspection, view, registry, plugin and hostile parameter tests, `hostile_params_never_panic` among them: 1122 of the library's own tests and 922 of the integration tests passed, 2 are marked ignored
- `solidcraft-ui-egui`: the tests of the analysis details and overlays, remote calls, documents, message catalogs, command help and colour vision: 688 passed, 1 marked ignored
- `cargo clippy --all-targets -- -D warnings` for these five crates: clean
- `cargo xtask wasm`: the 61 crates of the browser build pass the check
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `kernel-cases --coverage`: all passed

Not run here: the full workspace test run, clippy for the other crates, the app in a browser, and a hardware graphics card.

## Screenshots of the behavior

The same part from two sides: a block with a ⌀20 round, one with a chamfer, a ball and a ⌀20 rod with a round end.

Before, and still the default. The stripes run over the ball and the rod as the view turns:

| View 1 | View 2 |
|---|---|
| ![Reflection, view 1](zebra-isophotes/reflection-view1.png) | ![Reflection, view 2](zebra-isophotes/reflection-view2.png) |

Isophotes with the light along Z. The rings stay at the same heights:

| View 1 | View 2 |
|---|---|
| ![Isophotes with the light along Z, view 1](zebra-isophotes/isophotes-z-view1.png) | ![Isophotes with the light along Z, view 2](zebra-isophotes/isophotes-z-view2.png) |

Isophotes with the light along 2, −2, 3. The black of the top runs a little way into the round, but ends at the edge of the chamfer. On the rod the lines have a corner where the round end begins, and don't break:

| View 1 | View 2 |
|---|---|
| ![Isophotes with a tilted light, view 1](zebra-isophotes/isophotes-tilted-view1.png) | ![Isophotes with a tilted light, view 2](zebra-isophotes/isophotes-tilted-view2.png) |

In the app, at 1280×720. Before:

![Zebra's details before: only the number of stripes](zebra-isophotes/app-before.png)

After. Zebra's details have the row Pattern, with Reflection chosen:

![The new row Pattern with Reflection](zebra-isophotes/app-1-reflection.png)

![The list with Reflection and Isophotes](zebra-isophotes/app-2-choose.png)

With Isophotes the row Light appears, and the status names the pattern:

![Isophotes with the light along Z](zebra-isophotes/app-3-isophotes.png)

The view turned, the stripes stay on the model:

![The same after turning the view](zebra-isophotes/app-4-turned.png)

Light along X:

![Isophotes with the light along X](zebra-isophotes/app-5-light-x.png)

In a small window of 800×560:

![The details in a small window](zebra-isophotes/app-6-small-window.png)

## Integration status

Based on `main` at 47d91ba1d8. `main` has moved on to a72450a30b since then. The branch merges with it without conflicts (tried with `git merge-tree`); both sides change one file, `crates/engine/src/lib.rs`. The merged state has not been built or tested. Open pull requests were not checked for overlap.
