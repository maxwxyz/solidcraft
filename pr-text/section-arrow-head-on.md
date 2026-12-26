# Section Analysis: the cut can be dragged while looking straight at it

## Change

Section Analysis cuts the view of a part open at a plane, so you can see inside it. An arrow on that plane, **Distance**, moves the cut through the part. The best view for reading a cut is the one straight at it, and that was the one view where the arrow didn't work: it points at you there, so on screen it was a dot.

- In a parallel view, dragging that dot did nothing.
- In perspective, the second pixel of the drag took the cut to the eye and out of the part.
- A few degrees beside the straight view, one pixel moved the cut by up to 10 mm.
- A press a little beside the arrow's tip added the way from the pointer to the tip to the distance.

Now:

- Within 10° of the view direction, the Distance arrow is a short one up and to the left, as Move/Copy's arrows already are. Dragging it that way makes the distance larger by the pointer's travel times the millimetres a pixel covers at the cut.
- What a drag does is settled at the press: the direction, the scale and the distance it starts from. Nothing changes on the way, and a press beside the tip adds nothing. Back at the start, Distance is again exactly what was typed. One drag is one Undo step.
- One pixel never moves the cut further than 6 pixels cover, from any side and in perspective too. Snapping to the grid comes on top, as before: a pixel that reaches the next step moves the cut by that step.
- The thickness arrow of a slice works the same way.

Three details follow from this:

- At a Distance near 0 the arrow is drawn longer than the distance. Its tip no longer jumps to the pointer there; the cut moves by the pointer's travel, as it already did when the arrow was taken by its shaft.
- A slice's thickness stops at 0 when an end is dragged past the middle. It used to grow again.
- The middle of the rings stays free: the short arrow starts 14 pixels beside it, and the thickness arrow takes a press only on the arrow itself while it is drawn aslant.

Only Section Analysis changes. Extrude, Offset Plane and the other tools with this arrow share the drawing function but not the new way of dragging. The maths is in `solidcore/crates/cad-geom/src/axis_drag.rs`.

This is step 1 of [Section Analysis: move the cut while looking straight at it](https://github.com/tangency-labs/solidcraft/issues/40896). Step 2, dragging the plane itself, is not part of it, so the issue stays open.

**Question for the maintainers:** should every tool with this arrow (Extrude, Offset Plane and so on) work this way? The option is there (`ArrowLine::by_travel`); no other tool sets it yet.

Changes a default: no

Test change: `section_view_on_a_face_starts_a_section_on_its_plane` ended its drag at the model point 8 mm below the face and expected the arrow's tip to have jumped there from its drawn place, which at Distance 0 is not the cut's place. The drag now starts at the tip and goes the way 8 mm cover on screen. The expected 8 mm are the same.

## Validation

Everything below ran on commit `8d0132569c347cb65b8e8db1abb4336c2c124ee4` on Linux in a container with software rendering, in the `dev` profile (without debug information, `solidcraft-ui-egui` unoptimised).

**In the running window, 1280 × 720.** A block of 60 × 40 × 30 mm, cut at X = 20, the view 150 mm from the block's middle, Distance -20 mm before each drag. "Before" is the published release 0.72.1; both were driven by the same script over the control channel.

| View | Drag | Before | After |
|---|---|---|---|
| Isometric, parallel | 60 px along the arrow | -33 mm | -33 mm |
| Isometric, parallel | press 9.2 px beside the tip, then 1 px | -22 mm | -20 mm |
| Straight at the cut, parallel | 60 px up / right / up and to the left | -20 / -20 / -20 mm | -13 / -27 / -10 mm |
| Straight at the cut, perspective | 60 px up / right / up and to the left | -180 / -180 / -180 mm | -14 / -26 / -11 mm |
| 5° beside it, parallel | 10 px right / left | -40 / 0 mm | -21 / -19 mm |
| 1° beside it, parallel | 10 px right / left | -120 / +80 mm | -21 / -19 mm |
| 1° beside it, parallel | press 9.2 px beside the tip, then 1 px | -100 mm | -20 mm |

These drags snap to the 1 mm grid of this zoom, so one pixel (0.17 mm) rounds back to the start. Off the grid (Ctrl held) and zoomed to 0.25 mm a pixel, 100 px up and to the left should give 25 mm: -20 mm became 5.00001 mm in the parallel view and 4.99998 mm in perspective. One Undo gave -20 again.

**Automated tests**

- `cargo test -p solidcraft-ui-egui --lib section`: 216 passed. Five of them are new, in `section_browser_tests.rs`:
  - 100 px at 0.25 mm a pixel are 25 mm at 0°, 5° and 180°, in both projections, on and off the grid.
  - Off the grid, no pixel is worth more than 6, at nine angles from 0° to 90°, both ways, in both projections, with the press on the tip and up to 9.6 px beside it.
  - Seen from the side, the arrow's end stays with the pointer; the isometric drag is still -33 mm.
  - Back at the press gives the typed text (`-20.37 mm + 1/8 mm`), and one Undo takes a drag back.
  - The slice's thickness follows the same rules, and the middle of the rings still takes its own press.
- The tests of the other tools with a drag arrow or handle (canvas, Extrude, blends, patterns, Move, holes, welds, sketch Modify, preselection, value fields): 1684 passed, 1 failed. This run was on the same `canvas.rs`, before one tolerance in a new test's helper was corrected. The failure is `focused_only_steps_a_drag_or_type_number_only_during_its_edit`: a debug assertion of the vendored egui (`Dropped TexturesDelta with 1 unapplied deltas`), which only the `dev` profile has; the `ci` profile turns debug assertions off. The test draws one number field without a dialog or the canvas.
- `cargo test -p solidcraft-ui-egui --test scenarios` with the filters section, viewport_status, extrude, arrow, move and plane: 30 passed.
- `cargo test -p cad-geom`: 638 passed, five of them new. They cover the scale in the middle and off it, the point staying under the pointer, the limit from 0° to 180° in steps of 0.1°, a shifted view, and a point behind the viewer.
- `cargo clippy -D warnings` for `solidcraft-ui-egui` (library and tests) and `cad-geom`: clean. `cargo fmt --check` for both: clean.
- `cargo xtask app-geometry`, `layers`, `mesh-decisions`, `ui-containers`, `lists`, `skills`, `licences --check`, `assets`: passed.

**Not run:** the full `cargo xtask ci`, the wasm build, Windows, macOS, a real mouse, touch or pen.

## Screenshots of the behavior (when observable)

All from the running window at 1280 × 720. Before: release 0.72.1. After: this change; its title bar says v0.72.0, the version number `main` had at its base.

Straight at the cut. Before, the arrow is a dot in the middle of the rings:

![Before: looking straight at the cut, the Distance arrow is a dot](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/before-1-straight.png)

After, it is a short arrow up and to the left:

![After: looking straight at the cut, the Distance arrow is a short one up and to the left](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-1-straight.png)

After dragging it 60 px that way, Distance is -10 mm:

![After: a drag of 60 px takes Distance from -20 to -10 mm](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-2-straight-dragged-60px.png)

The same drag in perspective. Before, the cut jumps to the eye (-180 mm) and leaves the part:

![Before: the same drag in perspective takes Distance to -180 mm](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/before-3-perspective-dragged-60px.png)

After, Distance is -11 mm:

![After: the same drag in perspective takes Distance to -11 mm](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-3-perspective-dragged-60px.png)

A slice of 10 mm, straight at the cut. Before, neither arrow can be seen:

![Before: a slice seen straight ahead shows no arrows](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/before-4-slice-straight.png)

After, the Distance arrow and beside it the thickness arrow:

![After: a slice seen straight ahead shows the Distance and the thickness arrow](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-4-slice-straight.png)

From the side the slice looks as before:

![After: the slice in the isometric view, unchanged](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-5-slice-isometric.png)

A small window, 800 × 560:

![After: both arrows in a window of 800 by 560](https://raw.githubusercontent.com/maxwxyz/solidcraft/8d5c0d673c2d1ae6a611e691a7797f216f1b8b95/review-images/40896/after-6-small-window.png)

## Integration status

- Based on `main` at `a72450a30b`. Checked against `main` at `6d0e27cd6d` (2026-12-26): it merges without conflicts. The merged tree has not been built or tested.
- Two changes to the same area landed on `main` since: [Section Analysis: an offset, position or slice thickness beyond the limit is refused](https://github.com/tangency-labs/solidcraft/pull/35194) and [Move/Copy: the gizmo starts where you click or right-click](https://github.com/tangency-labs/solidcraft/pull/34360). Neither touches the arrow's drawing or dragging.
- CI has not run on this commit yet.
