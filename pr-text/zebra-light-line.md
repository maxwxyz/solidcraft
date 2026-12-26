# Zebra Analysis: the highlight of one straight light, fixed to the model (light line)

Branch: `claude/zebra-highlight-lines`, for [#40885](https://github.com/tangency-labs/solidcraft/pull/40885)

---

## Change

Zebra Analysis shows with many stripes how smoothly faces join. Now it can also show one single line, right where you want to look. This is its third pattern, **Light line**, beside Reflection and Isophotes.

It is the highlight of one straight light, a line through a point with a direction. A spot on the surface is white where the line along its normal meets the light. The view plays no part in it, so the line stays in place when you turn the model.

- In Zebra's details the row **Pattern** has a third entry, Light line. With it there are **Light** (X, Y or Z) and **Width** instead of the number of stripes.
- The command `inspect.zebra` takes `pattern: light_line` and in `light` a `direction`, a point `at` and a `width`:

  ```json
  {"command": "inspect.zebra", "params": {"pattern": "light_line", "light": {"direction": "Z", "at": [0, 50, 0], "width": 5}}}
  ```

  `at` is in mm. `width` is a length like any other: a number in the design's unit or an expression such as `"5 mm"`.
- Without `at` and `width` the command places the light itself: beside the visible bodies, as far from their middle as they are across, above them, or in front of them for a light that runs up. The width is a twentieth of that distance. The place is found once and then stays, also when you turn the view or edit the model. The reply says what was chosen.
- Reflection stays the default. Reflection and isophotes give the same pictures as before, byte for byte.

Where two faces meet, the line reads like an isophote: broken means only the position fits, a corner means the direction fits too, smooth means the curvature fits as well. For this the light has to run at a slant to the edge. A light that runs square to an edge gives a line that goes straight on, over a chamfer too. The pictures below show both.

Like the other patterns, this is only a display. It uses the normals of the display mesh, and no number or decision comes from it.

This is the second step of the issue. Several lights and picking the light on the model are not in it, and nothing offers them yet. It builds on #40706, whose commits are below this one's.

Part of #39291.

Choices to look at:

- **The name.** The issue asks whether "Highlight" is clear enough. I suggest **Light line** (`light_line`), because SolidCraft already uses "highlight" for what is selected or under the pointer. The command in the issue's draft would then read `"pattern": "light_line"`. The glossary has an entry that says so and names "highlight line" as the term used elsewhere.
- **The width is a distance, not an angle.** The band is exactly as wide as asked on every flat face, however the face leans, and it stays even along the arc in the issue's second example. An angle would widen that arc to the sides. On a round the band is narrower, because the normals spread: on a cylinder of radius R with the light at distance L from its axis it is R/L of the width.
- **The line is never thinner than about 1.5 pixels.** On a small round the band can be narrower than a pixel. Without this it drew as loose dots.
- **Which side the light is on** is measured straight across to the light. The issue's formula, `(A − P) · n > 0`, depends on which point of the endless light line you give. Now any point on it gives the same picture.
- **A flat face shows the line only where the light stands over it.** If the light passes beside the face, the face stays grey. If the light runs square through the face, there is a round spot as wide as the line.
- **The rest of the body is shaded in greys** that don't change with the view either, so that faces can still be told apart beside a single line.
- **A new direction in the details finds a new place for the light** and keeps the width. Through its old point the light could run through the model.
- **`stripes` counts as 1**, because there is one light. Any other number is refused, so that it can mean several lights in the next step.

Changes a default: no

Test change: three places in existing tests. The reply's light has two more optional fields, so two tests that build it now fill them with "none". The list of patterns in Zebra's details has one more entry, so the test that reads the list expects three.

## Validation

Measured in pictures from the command line at 33.3 pixels per mm (built from 4aa9fedc37), on a cylinder of radius 10 mm around Z, 30 mm high:

| Case | Expected | Measured |
|---|---:|---:|
| Light along Z through (0, 50, 0), width 20 mm: the line at five heights | x from −2 mm to 2 mm, the middle at x = 0, y = 10 | −2.01 mm to 2.01 mm at all five heights |
| The same seen from the far side | no line | no white pixel |
| Light along X at y = 50, z = 7, width 5 mm: the arc at seven places from x = −9.5 mm to 9.5 mm | z from 4.5 mm to 9.5 mm | 4.50 mm to 9.52 mm at all seven |
| The same seen from the left: how far round the arc runs | from y = 0 to y = 10 mm | 0.0 mm to 10.0 mm |
| The same seen from the far side | no line | no white pixel |
| 3066 places on a ball of radius 10 mm seen from two views, tilted light | the same colour in both | 3060 the same, their greys within 1 of 255. The other 6 are at most half a pixel from the line's edge |
| Reflection, and isophotes with two lights, before and after this change, two views each | the same picture | the same six files, byte for byte |
| The ordinary view without an analysis, before and after, 3840×2160 | the same picture | the same file, byte for byte |

One pixel is 0.03 mm.

The shader takes four more derivatives for every pixel of a body now, in the ordinary view too. In 16 runs each of the picture above on a software graphics driver that made no clear difference: 2.23 s before and 2.21 s after for the ordinary view, 1.99 s and 2.10 s for the reflection (median of the whole command).

What is refused, and the message:

| Call | Message |
|---|---|
| `pattern: "highlight"` | `pattern`: unknown variant `highlight`, expected one of `reflection`, `isophote`, `light_line` |
| `stripes: 12` with `light_line` | `stripes` must be 1 with `pattern`: "light_line", which has one light |
| `light.at` or `light.width` with `isophote` | `light.at` and `light.width` need `pattern`: "light_line"; isophotes take only the light's direction |
| `light` with a reflection | `light` needs `pattern`: "isophote" or "light_line"; a reflection has no light to place |
| `at: [0, 50]` | `light.at` must be a point [x, y, z] of numbers |
| `width: 0` | `light.width` must be more than 0 and less than 1000000 mm |

New tests, all in existing test files:

- the two cylinders of the issue, against the definition instead of the shader's formula: a ray leaves the surface along its normal, and the nearest it comes to the light counts
- a flat face square to the light in twelve slightly turned views: it doesn't flicker (#2153)
- the same places on a ball in two views, one of them in perspective: the same colour
- an open sheet: the line is on the side that looks to the light, and only there
- a line thinner than a pixel stays unbroken, and there are no stray lines along edges and no specks on the outline
- a real cylinder and a box with a ⌀20 round, from the command to the picture
- the command: the light's place for five directions, a hidden body and an empty design, inches and expressions, refusals in every parameter check mode, a session's saved state
- Zebra's details: the three patterns, a new width, a new direction, and back

To see that the picture tests notice a mistake, the shader was broken in nine ways, one at a time. Each time at least one of the tests failed.

Run at 4aa9fedc37, or at an earlier commit of this branch whose code for that part is the same:

- `solidcraft-gpu`: all 14 tests of the analysis pictures and all 24 of the headless pictures, `zebra_on_flat_faces_holds_still_while_the_view_turns` among them: passed. They ran on a software graphics driver.
- `solidcraft-viewport-gpu` (202 passed, 4 marked ignored) and `solidcraft-viewport` (126 passed, 1 marked ignored). They include the checks that the shader is valid, translates for OpenGL and Direct3D, and takes its derivatives where browsers allow it.
- The shader compiler of Chromium 159 accepts the shader without a message.
- `solidcraft-engine`: the schema, surface analysis, status, inspection, view, registry, plugin and hostile parameter tests, `hostile_params_never_panic` among them: 1958 of the library's own tests and 923 of the integration tests passed, 5 are marked ignored
- `solidcraft-ui-egui`: the tests of the analysis details and overlays, toolbar and sketch tools, remote calls, documents, message catalogs, command help and colour vision: 1036 passed, 2 marked ignored
- `cargo clippy --all-targets -- -D warnings` for these five crates: clean
- `cargo xtask wasm`: the 61 crates of the browser build pass the check
- `cargo xtask` `fmt --check`, `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check` and `kernel-cases --coverage`: all passed

Not run here: the full workspace test run, clippy for the other crates, the app in a browser, and a hardware graphics card.

## Screenshots of the behavior

The same part from two sides: a block with a ⌀20 round, one with a chamfer, a ball and a ⌀20 rod with a round end.

Before, and still the default. The stripes run over the ball and the rod as the view turns:

| View 1 | View 2 |
|---|---|
| ![Reflection, view 1](zebra-light-line/reflection-view1.png) | ![Reflection, view 2](zebra-light-line/reflection-view2.png) |

Light line without further settings, the light along Z in front of the bodies. It stays where it is. The light runs square to the long edges, so the line goes straight on over the round and over the chamfer:

| View 1 | View 2 |
|---|---|
| ![Light line along Z, view 1](zebra-light-line/line-z-view1.png) | ![Light line along Z, view 2](zebra-light-line/line-z-view2.png) |

A light at a slant above the bodies, `{"direction": [1, -3, 0], "at": [28, 50, 60], "width": 5}`. At the round the line has a corner and goes on, at the chamfer it breaks:

| View 1 | View 2 |
|---|---|
| ![Slanted light, view 1](zebra-light-line/line-slanted-view1.png) | ![Slanted light, view 2](zebra-light-line/line-slanted-view2.png) |

The two cylinders of the issue, from the side of the light and from the other side. In the last picture the arc ends where the cylinder turns away from the light:

| Light | Towards the light | From the other side |
|---|---|---|
| Along Z through (0, 50, 0) | ![Light along Z, near side](zebra-light-line/cylinder-along-z-near.png) | ![Light along Z, far side](zebra-light-line/cylinder-along-z-far.png) |
| Along X at y = 50, z = 7 | ![Light along X, near side](zebra-light-line/cylinder-along-x-near.png) | ![Light along X, far side](zebra-light-line/cylinder-along-x-far.png) |

In the app, at 1280×720. Before, the list has two patterns:

![Zebra's details before: Reflection and Isophotes](zebra-light-line/app-before.png)

After, it has a third one:

![The list with Reflection, Isophotes and Light line](zebra-light-line/app-1-choose.png)

With Light line there are Light and Width, and the status names the pattern and the direction:

![Light line with the light along Z](zebra-light-line/app-2-light-line.png)

The view turned, the line stays on the model:

![The same after turning the view](zebra-light-line/app-3-turned.png)

Light along Y. The light has moved above the bodies:

![Light line with the light along Y](zebra-light-line/app-4-light-y.png)

Width set to 12 mm:

![A wider line](zebra-light-line/app-5-width.png)

In a small window of 800×560:

![The details in a small window](zebra-light-line/app-6-small-window.png)

## Integration status

Builds on #40706: the branch starts at its head, 5f796ff9dd, which is based on `main` at 47d91ba1d8. `main` has moved on to e0f9009c2c since then. The branch merges with it without conflicts (tried with `git merge-tree`); both sides change three files, `crates/engine/src/lib.rs`, `crates/ui-egui/src/control.rs` and `crates/ui-egui/src/documents.rs`. The merged state has not been built or tested. Open pull requests were not checked for overlap.
