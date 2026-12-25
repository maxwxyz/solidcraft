# Measure: click a circle's diameter or radius to see it drawn on the circle

Branch: `claude/measure-circle-leader`, tested at `9f5e7b323c`

---

## Change

Measure is the tool that tells you the size of what you pick. Pick the edge of a hole and its panel lists the diameter, the radius and the circumference. The view, however, showed only the highlighted edge and its centre. With several circles close together, or in a screenshot for a colleague, you could not see which value belongs to which circle.

Now you can click the ⌀ line or the R line in the panel, and the view shows that value on the circle:

- **⌀** draws a line through the centre, from rim to rim, with a label such as `⌀4.00 mm`.
- **R** draws a line from the centre to the rim, with a label such as `R2.00 mm`.

Click the line again to hide it. Until you click one, the panel and the view look as before.

You can drag the label away from the part. A thin line then joins it to the rim, and the ends stay on the circle, also when you turn the view. A double-click puts the label back. This is the overlay that Measure already uses for the distance between two items. It has the same end dots, the same label and the same units, including dual units.

Fixes #37719 ([radius or diameter leader on a circular edge](https://github.com/tangency-labs/solidcraft/issues/37719)).

Details:

- It works for one whole circle: a round edge of a body or a circle in a sketch. A pair of items, an arc and the wall of a hole are listed and drawn as before.
- The value, the centre and the axis come from the measurement, which reads the exact edge and not the display mesh. The ends are two fixed points of that circle.
- The ends lie at 45° between the axes of the circle's plane. That way none of the standard views looks straight along the line.
- The label sits just outside the rim, so the hole stays clear. If the rim is near the edge of the view, the label moves back inside, and you can drag it from there.
- The ⌀ and the R line keep their text to mark and copy, like the other lines in the panel. A drag marks the text, a click shows the value in the view.
- The choice stays when you pick another circle, so you can compare several holes without clicking the line each time.
- For scripts, the two lines are `dialog:list:diameter` and `dialog:list:radius`. For a whole circle they take the place of the first two `dialog:report:measure_item_0_…` lines.

The panel keeps its three lines and its size. For that, the UI kit gets one small control, `line_picker`: a line of results that looks like plain text and can be chosen. The kit's existing `list_picker` is a taller, centred button. With it, the R line no longer fitted into the panel in a small window.

Changes a default: no

## Validation

Tested on Linux. The last commits (`9f5e7b323c`) followed the review; the test runs below say what ran on them.

New tests, in the existing file `crates/ui-egui/src/measurement_ui_tests.rs`. The part is a plate of 20 × 10 × 5 mm with a ⌀4 mm hole in the middle.

| Case | Expected | Result |
|---|---|---|
| Rim of the hole in a counterbore, ⌀ clicked | `⌀4.00 mm`, ends 4 mm apart, both on the picked rim | within 1e-12 mm |
| The same rim, R clicked | `R2.00 mm`, from the centre to the rim | within 1e-12 mm |
| The ⌀8 mm rim about the same axis | `⌀8.00 mm` and `R4.00 mm` on that rim, 1 mm higher | within 1e-12 mm |
| Part moved by (30, 20, 10) and turned 90° about X | circle about (40, 15, 15), axis along Y | within 1e-9 mm |
| Label dragged by 150 × 110 points, then five views | the line's ends are where the two model points are on the screen | within 0.1 point |
| The label dragged away, in the same five views | its thin line joins the rim to the label | within 0.1 point |
| A rim 5 points from the edge of a view 800 points wide, label dragged 50 to the left | the label moves by 50, its thin line still starts at the rim | within 0.01 point |
| A drag over the ⌀ line and the R line in the panel, then copy | the whole text is copied, nothing is drawn | as expected |
| Dual units, and a design in inches | `⌀4.00 mm [0.1575 in]`, `R0.0787 in [2.00 mm]` | as expected |
| Nothing clicked, or the line clicked again | no line and no label in the view | as expected |
| Two circles, an arc | nothing new to click, values as before | as expected |

Test runs:

On `9f5e7b323c`:

- `solidcraft-ui-egui`, the tests for Measure, the view and the tool panels: 289 passed, 0 failed, 6 ignored. These six are marked as ignored in the source already.
- `solidcraft-ui-kit`, the tests for the choice controls and the gallery: 54 passed, 0 failed. The new control is in the gallery test, in the light and the dark theme.
- `cargo clippy` with `-D warnings` for `solidcraft-ui-kit`, `solidcraft-ui-egui` and `solidcraft`, all targets: no warnings.
- `cargo fmt --all --check` and `cargo xtask` with `app-geometry`, `assets`, `layers`, `lists`, `maths-copies`, `mesh-decisions`, `raw-files`, `skills`, `ui-containers` and `ui-text-ids`: all passed.

On `b14cab0dac`, before the review:

- `solidcraft-ui-kit`, all library tests: 842 passed, 0 failed.
- `solidcraft-ui-egui`, also the tests for the message catalogs and the UI rules: 399 passed, 0 failed, 6 ignored.
- `cargo xtask i18n`: passed. No text changed since.

In the running app, a screenshot of the unchanged app and one of `b14cab0dac` are the same in every pixel as long as no line is clicked (same part, same view, 1280 × 720).

Not run here: the complete test suites and the wasm build. CI covers them.

## Screenshots of the behavior

The plate of the tests, taken from the running app at 1280 × 720.

Before: the panel lists the values, and the view shows only the picked edge.

![Before: the picked rim and three lines in the Measure panel](measure-circle-leader/before.png)

After: the ⌀ line is clicked.

![After: a line across the hole with the label ⌀4.00 mm](measure-circle-leader/after.png)

1. Measure is on the Inspect tab.

![The Inspect tab with the Measure button and its tooltip](measure-circle-leader/1-ribbon.png)

2. Pick the rim of the hole and point at the ⌀ line.

![The ⌀ line under the pointer with its help text](measure-circle-leader/2-hover.png)

3. The R line clicked instead.

![A line from the centre to the rim with the label R2.00 mm](measure-circle-leader/3-radius.png)

4. The label dragged away. The ends stay on the rim.

![The label beside the part, joined to the rim by a thin line](measure-circle-leader/4-label-moved.png)

5. The same from the top.

![The top view with both ends on the circle](measure-circle-leader/5-view-turned.png)

6. Two circles about one axis: first the outer rim, then the inner one.

![The outer rim with ⌀8.00 mm](measure-circle-leader/6-outer-rim.png)

![The inner rim with ⌀4.00 mm](measure-circle-leader/7-inner-rim.png)

7. A part that was moved and turned.

![A turned plate with ⌀4.00 mm on its hole](measure-circle-leader/8-placed-part.png)

8. Dual units, and a design in inches.

![The label ⌀4.00 mm [0.1575 in]](measure-circle-leader/9-dual-units.png)

![The label ⌀0.1575 in [4.00 mm]](measure-circle-leader/10-inch.png)

9. The dark theme.

![The same in the dark theme](measure-circle-leader/11-dark.png)

10. A small window (800 × 560), before and after. The third line needs scrolling in both.

![The small window before](measure-circle-leader/12-small-before.png)

![The small window after, with ⌀4.00 mm](measure-circle-leader/13-small-after.png)

## Integration status

Based on `main` at `47d91ba1d8`. It merges without conflicts into `main` at `a72450a30b`, the newest commit on 25 December 2026.

Three open pull requests touch the same area. They were checked with `git merge-tree`, as text only; the merged code was not built.

- [#38580, second moments of area of a planar face](https://github.com/tangency-labs/solidcraft/pull/38580) at `a3e70c9934`: no conflict.
- [#37730, diameter and radius of flat round faces](https://github.com/tangency-labs/solidcraft/pull/37730) at `7554f22334`: no conflict. Its values for flat round faces stay plain lines.
- [#32098, Capture Position asks only before a command that changes the design](https://github.com/tangency-labs/solidcraft/pull/32098) at `d156064278`: it conflicts with `main` in six files. With this change it is the same six files.
