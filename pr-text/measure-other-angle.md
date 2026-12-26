# Measure: see the outside angle of a corner, with an arc on the side you mean

Branch: `claude/measure-other-angle-impl`, tested at `9cde6bd6a8`

---

## Change

Measure is the tool that tells you the size of what you pick. Two lines that meet at a corner have two angles: the one between them and the one around the outside. Together they make 360°. Measure gave you only the first one, as a number in its panel, and nothing in the view showed which side that number meant.

Now the panel lists both, for example **Angle 120.000°** and **Outside angle 240.000°**. Click one of the two rows, and the view draws an arc around that side of the corner, from one line to the other, with the value on it. Click the other row to switch. Click the same row again to hide the arc and see the distance again.

- The angle between the lines stays the first value.
- Until you click a row, the view shows what it showed before.
- Switching measures nothing new. Your selection and the sketch stay as they are.
- You can drag the label away from the corner. A double-click puts it back.
- The names in the table of results are no longer cut off when there is room for them. At 1280 × 720, "Distance" was shown as "Distan…".

Fixes #37718 ([measure the other angle between two lines](https://github.com/tangency-labs/solidcraft/issues/37718)).

For scripts, `inspect.measure` has a new parameter, `outside_angle`. With `outside_angle: true`, two lines that meet at a corner also give this:

```json
"outside_angle": {"angle_deg": 240.0, "vertex": [0, 0, 0], "legs": [[1, 0, 0], [-0.5, 0.866, 0]]}
```

`vertex` is the corner, and `legs` are the directions of the two items away from it, in the order they were picked. Without the parameter the reply is the same as before.

### When there is an outside angle

Only when two straight lines or edges meet at one end. That end is the corner, and only a corner has an outside. The two ends have to be the same point, to 0.000001 mm. In all other cases Measure answers as before, with one angle and no row to click:

- **Parallel lines, and lines that do not touch or cross each other between their ends.** Measure gives the angle between their directions, at most 90°. No point says which side is meant.
- **Two lines in one straight line (180°) or on top of each other (0°).** Neither side is the outside.
- **Two flat faces, or a line and a plane.** For two faces, Measure gives the angle between the directions the faces look in. That is not the angle of the material at their edge, so 360° minus that value would be wrong as an outside angle.

Details:

- The corner is found by a small function in `cad-geom`, `SharedCorner`. It replaces the one in the measure command, and the angle between the lines is still calculated in the same steps.
- The arc is laid out by the function that lays out the angle dimensions of a sketch, and it has the same arrowheads.
- A label that you drag past the edge of the view stops there. The next drag now starts from where you see it. Before, it first had to take back the part past the edge.
- The points on a circle that #40717 draws to are now calculated by the function for that in `cad-geom`.
- A double-click on a row counts as one click. Otherwise it would show the arc and hide it again.
- Quick measurement, the short text next to your selection, stays as it is.
- #39703 changes which side a driven angle dimension in a sketch keeps. It also takes the angle up to 180° as the normal one, so the two agree. They share no code.
- `main` now also gives the second moments of area of a flat face (#38580), in the same panel and the same reply. They need a flat face, and the outside angle needs two lines or edges, so a measurement never has both.

This branch contains the commits of #40717 and needs that one first.

Changes a default: no

## Validation

All of this ran on `9cde6bd6a8`, on Linux.

New tests, in existing files except for those of the new function, which are next to it:

| Case | Expected | Result |
|---|---|---|
| The lines of the issue, picked in both orders | 120° and 240°, corner at the origin, directions at 0° and 120° | within 1e-9° |
| The same without `outside_angle` | the same reply as with it, less that one field | equal |
| `outside_angle` that is not true or false | refused with a message | as expected |
| Two edges of a solid, corner with cos = -3/5 | 233.13° outside | within 1e-8° |
| Lines apart, parallel, crossing, at 180° and at 0° | one angle: 53.13°, 0°, 90°, 180°, 0° | within 1e-6° |
| Two lines 1000 mm long with 0.0005 mm between their ends | one angle, 126.87° | within 1e-6° |
| Two faces, a face and a plane, a face and a line | one angle: 90°, 0°, 0° | within 1e-9° |
| Each row clicked, seen from the top, from below and at a slant | one arc, its ends on the two lines, its middle on its own side | within 0.05 of the direction |
| Rows clicked back and forth | same selection, same measurement, same sketch | equal |
| The row clicked again | no arc, the same texts as before | equal |
| The label dragged, then double-clicked | it follows the pointer, then goes back | within 1 point |
| The label dragged past the left edge of the view, then right by 60 points | it moves by 60 points from the edge | within 1 point |
| The names Distance, Angle and Outside angle in the panel | read whole, not cut off | as expected |
| A flat face and an edge along it, with `outside_angle` | the second moments of area of the face (#38580) as without the parameter, one angle | equal |
| Two edges that meet at a corner | two angles, no second moments of area | as expected |
| Another pair without a corner picked while the outside angle is shown | one angle, and the distance is drawn | as expected |

Test runs:

- `cad-geom`, all library tests: 692 passed, 0 failed, 1 ignored.
- `solidcraft-engine`, the tests for measuring, the commands' schemas and their documentation: 1185 passed, 0 failed, 2 ignored.
- `solidcraft-ui-egui`, the tests for Measure, the view, the tool panels and quick measurement: 443 passed, 0 failed, 6 ignored. The ignored tests are marked as ignored in the source already.
- `cargo clippy` with `-D warnings` for `cad-geom`, `solidcraft-engine`, `solidcraft-ui-kit`, `solidcraft-ui-egui` and `solidcraft`, all targets: no warnings.
- `cargo fmt --all --check`, also for `cad-geom`, and `cargo xtask` with `app-geometry`, `assets`, `layers`, `lists`, `maths-copies`, `mesh-decisions`, `raw-files`, `skills`, `ui-containers` and `ui-text-ids`: all passed.

Before `main` was merged in, at `464e20bcec`, two screenshots with the two lines picked and no row clicked were compared, one of the app without this change and one of this branch. They are the same in every pixel except for the table in the panel: its Value column moved to the right to make room for the names (1280 × 720).

Not run here: the complete test suites, `cargo xtask i18n` and the wasm build. CI covers them.

## Screenshots of the behavior

The two lines of the issue, (10, 0), (0, 0) and (-5, 8.66), taken from the running app at 1280 × 720. The pictures were taken before `main` was merged in. The same pictures at `9cde6bd6a8` differ only in the version number in the title bar and in a few pixels of the history icon.

Before: one angle in the panel, and the view shows only the distance.

![Before: the panel with the angle 120.000°](measure-other-angle/before.png)

After: the Outside angle row is clicked.

![After: an arc of 240° around the outside of the corner](measure-other-angle/after.png)

1. Measure is on the Inspect tab.

![The Inspect tab with the Measure button and its tooltip](measure-other-angle/1-ribbon.png)

2. Pick the two lines. Nothing in the view changes compared with before.

![Two picked lines with the distance between them](measure-other-angle/2-picked.png)

3. Scroll the panel down to the two angles.

![The rows Angle and Outside angle](measure-other-angle/3-rows.png)

4. The Angle row clicked: the arc is between the lines.

![An arc of 120° between the two lines](measure-other-angle/4-included.png)

5. The outside angle again, with its label dragged away.

![The label away from the corner, joined to the arc by a thin line](measure-other-angle/5-label-moved.png)

6. The view turned.

![The same arc seen at a slant](measure-other-angle/6-view-turned.png)

7. The dark theme.

![The same in the dark theme](measure-other-angle/7-dark.png)

8. The inner corner of an L-shaped part.

![An arc of 270° at an inner corner of a solid](measure-other-angle/8-solid.png)

9. Two parallel edges: one angle, and the distance is drawn.

![Two parallel edges with one angle of 0°](measure-other-angle/9-parallel.png)

10. A small window (800 × 560), before and after.

![The small window before](measure-other-angle/10-small-before.png)

![The small window after, with the outside angle](measure-other-angle/11-small-after.png)

## Integration status

Based on #40717 at `9f5e7b323c`. `main` at `c27b0e6099` is merged in. The one conflict was the description of `inspect.measure`, where #38580 had added a sentence too. Both sentences stay. The branch also merges without conflicts into `main` at `df96c56e40`.

These open pull requests touch the same area. They were checked with `git merge-tree`, as text only; the merged code was not built.

- [#37730, diameter and radius of flat round faces](https://github.com/tangency-labs/solidcraft/pull/37730) at `6fa198e509`: one conflict, in `crates/engine/src/cmd/inspect.rs`. Both add a sentence to the same line, the description of `inspect.measure`. Both sentences stay.
- [#39703, driven angles of a sketch](https://github.com/tangency-labs/solidcraft/pull/39703) at `085ced8008`: no conflict.
- [#32098, Capture Position asks only before a command that changes the design](https://github.com/tangency-labs/solidcraft/pull/32098) at `d156064278`: it conflicts with `main` in six files. With this change it is the same six files.
