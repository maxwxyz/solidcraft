# Canvas: a photo taken at an angle is laid flat, true to size, from four corners of a known rectangle

Branch: `claude/canvas-straighten-photo`

---

## Change

A canvas is a picture you put on a plane to draw over. People use photos for this, and a photo is hardly ever taken from exactly above. A rectangular plate then shows as a crooked shape, and nothing traced from it has the right size.

The new command `canvas.straighten_perspective` fixes that. Give it the four corners of something rectangular in the photo, such as a plate or a sheet of paper, and its true width and height. The canvas then shows the photo as if it had been taken from straight above, at the right scale. Tracing, exports and the 3D view all use the straightened picture. Part of [#39296, straighten a photo taken at an angle](https://github.com/tangency-labs/solidcraft/issues/39296).

```json
canvas.straighten_perspective {
  "canvas": "Canvas1",
  "corners": [[100, 340], [520, 310], [450, 110], [140, 90]],
  "width": "40 mm", "height": "24 mm"
}
canvas.straighten_perspective { "canvas": "Canvas1", "corners": null }
```

This is the command only, for scripts and assistants. The window for picking the corners is a change of its own. Until then command search leaves the command out, because it cannot run without values.

How it decides:

- Corners are pixels of the picture as it shows, from its top left corner. List them one after another round the rectangle, the first two along its width. That first side becomes level.
- The rectangle stays where the canvas showed it. The rest of the photo is kept, with nothing round it.
- The photo itself stays in the design, unchanged. The design saves only the corners and the size, and the picture is worked out from them. `corners: null` brings the photo back at its old size and place. New corners always start from the photo, so correcting them adds no error.
- Ground more than four times as far from the camera as the far side of the rectangle is left out, with a warning. Near the horizon a few pixels would otherwise fill most of the picture.
- The picture is as fine as the photo is where it shows the rectangle best, up to 40 megapixels, the limit Canvas to Sketch already has. Above that it gets coarser and says so. A larger photo is refused.
- The reply has the map from pixels to millimetres, and how far a corner moves when its pick is half a pixel off.
- A locked canvas and one that follows a sketch are refused, as for the other canvas commands.
- Only things lying in the rectangle's plane come out right. Parts that stand above it are in the wrong place, and lens distortion is not corrected. The help text says so.

The maths is new in `solidcore/crates/cad-geom` (`projective`, `rectify`). It follows P. Heckbert, *Fundamentals of Texture Mapping and Image Warping* (1989), section 2.2.3. The picture is laid flat on a thread of its own, so the window stays free. Until it is ready the canvas shows nothing, and a screenshot waits for it.

An older design opens as before. The new field is one pending format change.

Changes a default: no

Test change: the list of wrong parameters in `schema/canvas_tests.rs` is five entries longer, so its loop runs to 20 instead of 15. No expected value changed.

## Validation

The test picture is the one from the issue: 600 × 400 pixels, a black plate on white with its corners at (100, 340), (520, 310), (450, 110) and (140, 90), on a canvas 60 mm wide. The plate is 40 × 24 mm.

| Case | Expected | Measured |
|---|---|---|
| Four corners on the plate | (0, 0), (40, 0), (40, 24), (0, 24) mm, to 1e-9 mm | off by at most 2.2e-14 mm |
| Pixel (247.3150267, 194.2181541) | (12, 12) mm, to 1e-6 mm | off by 2.0e-9 mm |
| Pixel (320.9854015, 194.7810219) | (20, 12) mm, to 1e-6 mm | off by 4.5e-9 mm |
| Map from pixels to mm, nine numbers | those of the issue, worked out again with a separate script | the same to 1e-9 |
| A corner picked half a pixel off | 0.138 mm | 0.1380 mm |
| Canvas to Sketch, photo as taken | crooked | one outline, 41.9 × 24.9 mm over all |
| Canvas to Sketch, straightened | one outline, 40 × 24 mm, to 0.3 mm | one outline, 40.03 × 24.06 mm |
| Photo taken from straight above, 5 pixels per mm | every pixel the same, only the scale changes | 400 × 300 pixels, all the same; 80 × 60 mm |

The issue gives the two check points to 1e-7 pixels, which explains their 1e-9 mm. Canvas to Sketch rounds the corners of an outline a little, before this change too, so the size is that of the whole outline.

Also tested: the plate darker and lighter than its table, on grey and on white; a photo three times as large; a photo stored on its side; undo, redo, saving and opening; corrected corners, which give the same canvas as if they had been the first; the two messages "The four corners must form a shape without a dent." and "Two corners are too close together."; corners outside the picture, missing or wrong values; 8000 × 5000 pixels accepted and 8000 × 5001 refused; a design with damaged numbers, which opens and shows the photo as taken; a decal in an export; a linked design whose source is straightened; the trace preview; and the view while the picture is being worked out.

Tests run at the last commit, `db0dfd1f60`, all passed:

- `cad-geom`: all of its tests, 643 passed, 2 ignored by the project; 11 of them are new.
- `solidcraft-doc`: 106 library tests chosen by name (canvases, saved formats, pending formats).
- `solidcraft-engine`: 623 library tests chosen by name (canvases, pictures, command contracts, hostile parameters, linked designs) and 849 integration tests (canvases, pictures, schemas and command contracts).
- `solidcraft-ui-egui`: 520 library tests chosen by name (canvases, pictures, icons, command help, languages) and all 133 integration tests that run by default.
- `cargo xtask wasm`: all 61 crates build for the browser.
- `cargo xtask`: `lists`, `assets`, `icons`, `licences --check`, `skills`, `layers`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `package-includes`, `i18n --check`, and `scripts/test-format-pending.sh`.

Clippy with `-D warnings` is clean at the same commit: `solidcraft-doc` and `solidcraft-io` with all their tests, the libraries of `solidcraft-engine` and `solidcraft-ui-egui`, and the engine's integration tests. The library tests of these two are too large for the memory here, so clippy saw a part of them, which includes every test added or changed here. `cad-geom` was clean at `7ea92454f3` and has not changed since.

A photo of 4000 × 2666 pixels took 1.4 s until the view had its picture and 1.4 s in Canvas to Sketch. One of 7740 × 5160 pixels took 2.7 s and 2.9 s. This is the test build, in which the engine is not optimised.

Not run: the full test suites, the app in a browser, and opening a straightened design in the last release. A browser has no thread for the picture, so it is worked out in place; a test covers that path.

## Screenshots

The same photo, the same view, at 1280 × 720: the app's own window drawn by its test renderer. A drawn test photo of a 40 × 24 mm plate with four round holes and a slot, on paper with a 5 mm grid.

Before, as inserted: `canvas-straighten-before.png`

After `canvas.straighten_perspective`: `canvas-straighten-after.png`. The holes are round and the grid is square.

## Integration status

Based on upstream `main` at `47d91ba1d8`. Checked against `e0f9009c2c` on 26 December 2026: it merges without conflicts. The tests were not run after a merge.
