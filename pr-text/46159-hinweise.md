# Answers to the review notes of #46159

All ten were checked in the code and all ten were right. They are fixed in one commit,
90eb413606f8471412f62ccf8e83963f03210ba3, directly on 7ead8166c2e3ac3e970f14b5f2d64c6b99f859e5.

## Per comment

- **5117801639** (`browser.rs`, `view.apply` loses the shift): Fixed. `view.apply` now takes `shift` with a
  camera given by its angles and with one given by its eye, and refuses one past the picture's height by name.
  Views saved with `view.save` keep none, by design.
- **5117801642** (`motion_animation.rs`, animations refuse the shift): Fixed. `camera` and `camera_keys` take
  `shift`, the command's schema lists it, and it moves evenly from key to key.
- **5117801648** (`line_up.rs`, focus falls back to the click): Fixed. If the exact point on a picked face or
  edge can't be found, `render.camera.focus` refuses and the shot keeps its focus; the editor says so. A mesh
  body still focuses on the place clicked, because its facets are its geometry.
- **5117801654** (`line_up.rs`, ends of the reference): Done. The maths is now
  `cad_geom::shot_camera::line_through`.
- **5117801658** (`display_lod.rs`, room for the shift): Done. The level of detail and the CPU lens check now
  share `half_holding_shift`, beside `ViewVolume` in `cad_geom::view_part`.
- **5117801666** (`render_workspace_shot_line_up.rs`, picks with Camera folded): Fixed. The editor now brings
  its picks up to the open shot before it draws any section, so **Focus on** works with Camera folded.
- **5117801672** (`render_workspace.rs`, sampler leaves a pick waiting): Fixed. Starting the sampler ends the
  shot's pick. The same was missing for the brush and for dragging a look, and is fixed there too.
- **5117801681** (`camera.rs`, `ui.camera` refuses its own reply): Fixed. `ui.camera` takes `shift` in the
  Render workspace. A whole camera passed back without one clears it, so a reply always sets the same view.
- **5117801689** (`camera.rs`, shifted rays): Done. The maths is now `cad_geom::shot_camera::shifted_rays`.
- **5117801693** (`shot_camera.rs`, focus plane on a side of the box): Fixed. Corners on the plane count as
  corners of the cut, within the rounding of the numbers, so the outline no longer vanishes there.

## Also found while checking every place that passes a camera on

- A camera followed from a command (`view.apply`) outside the Render workspace could have left a moved picture in
  the Model view, where nothing shows or resets it. The window now drops the shift there, and `ui.camera` refuses
  one.
- Checked and right as they were: the View angles card, linked views, picking, the render preparation and its
  keys, the CPU, GPU and wavefront renderers, and the MCP screenshot, which saves and restores the view through
  `ui.camera`.

## Sentences that change in the PR text

Under "Change", the sentence on refusals becomes:

> A reference that points straight at the camera is refused with a request for another one, and so is a focus on a
> face or an edge that can't be found exactly; the shot stays as it was.

Under "How it works", first point, after "so it acts alike everywhere.":

> `view.apply`, `ui.camera` and the camera of an animation take it as well. Only the Render workspace shows a moved
> picture, and a saved named view keeps none.

Under "How it works", second point:

> - The maths is in `shot_camera.rs` and `view_part.rs` in `solidcore/crates/cad-geom/src`.

Under "Validation", the list of what ran, for the numbers that changed:

> - `solidcraft-ui-egui` library tests, filtered to the render workspace, shots, cameras and view angles: 686 passed,
>   0 failed. With level of detail, navigation, appearances and texts added: 1339 passed; one new test had a wrong
>   setup, which was corrected and passes in the first run.
> - `solidcraft-engine` library tests, filtered to render, schemas, views, browser, motion and cameras: 2116 passed.
>   Eight clearance tests were refused because the test machine was out of memory during that run, and pass on their
>   own.
> - `solidcraft-engine` integration tests for the command schemas: 902 passed, 0 failed.
> - `solidcraft-render` 436 passed, `solidcraft-viewport` 137 passed, `cad-geom` 14 passed (the new maths).
> - Each fix of a fault was switched off once: its test fails without it.
> - Clippy with warnings as errors, all targets, for the five crates of this last step.
> - `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers` and `wasm`, and the
>   design-format check. The first four also pass together with `main` of 0.80.0 (2e2820af152).

`solidcraft-gpu` (25) and `solidcraft-doc` (328) were not run again; neither crate changed.
