# Measure: arrowheads can mark the two ends of a measured distance

Branch: `claude/measure-arrowheads-impl`, tested at `567ba366a2`

---

## Change

Measure is the tool that tells you the size of what you pick. Pick two corners of a part, and the view draws a line between them with its length. A round dot marks each end of that line. If the line runs along an edge of the part, the dots sit on the corners, among the numbers and the labels, and the two ends are hard to see.

The Measure panel now has a switch, **Arrowheads at the ends**. With it on, the line ends in arrowheads, as a dimension on a drawing does. The tip of each arrowhead is on the measured point. It stays there when you drag the label away, turn the view or change the units.

- If the line is too short on the screen for two arrowheads, they stand outside and point inwards.
- If the two ends are in the same place on the screen, there is no direction to point in, and the dots stay. This is the case for a length of 0, or when you look straight along the line.

The dots stay the default. The switch is off each time you open Measure, and it changes only this temporary line. Nothing is saved in the design.

Fixes #37701 ([arrowheads at the ends of a temporary distance measurement](https://github.com/tangency-labs/solidcraft/issues/37701)).

Details:

- The switch is below the results, and only there while the view draws a measured line. At 1280 × 720 the panel is already full. Above the results it would push the Distance row out of sight for everyone.
- It is an option of the tool and not a preference, because it belongs to the measurement you are looking at.
- The arrowheads are laid out by the function that lays out sketch dimensions, and painted by the one that paints theirs. That function decides if they fit between the ends. They are 12 points long, the ones in a sketch are 9 points. The measured line is thicker, and at 9 points they were hard to see next to a highlighted corner.
- The labels and the numbers of the picks keep clear of the arrowheads. A label that would lie on an arrowhead goes above the line or to its right instead. A label you moved by hand stays where you put it.
- A label that you drag past the edge of the view stops there. The next drag now starts from where you see it. Before, it first had to take back the part past the edge.
- The diameter and the radius of a circle (#40717) and the gaps in a row of holes are drawn with the same line, so the switch works for them too. A radius gets one arrowhead, on the circle. Its centre keeps the dot, as ISO 129-1 draws a radius.
- For scripts, the switch is `measure:arrows`.

This branch contains the commits of #40717 and needs that one first.

Changes a default: no

## Validation

All of this ran on `567ba366a2`, on Linux, except where another commit is named.

New tests, in the existing files `measurement_ui_tests.rs` and `canvas.rs` of `crates/ui-egui/src` and `label_place.rs` of `cad-geom`:

| Case | Expected | Result |
|---|---|---|
| Two corners 13 mm apart, five views | each tip where the measured point is on the screen, no dots | within 0.1 point |
| Label dragged by 180 × 130 points, then the view turned | the same | within 0.1 point |
| Dual units | the same | within 0.1 point |
| The line 60 and 32 points long on the screen | arrowheads between the ends, pointing out | as expected |
| The line 28, 12 and 3 points long | arrowheads outside, pointing in | as expected |
| The label and the numbers at all five of these lengths | none lies on an arrowhead | as expected |
| The label of a line of eight lengths from 2 to 400 points, in 72 directions | not on an arrowhead, and beside the middle of the line | as expected |
| A label moved by hand, then the switch off and on | the label stays | as expected |
| A label dragged past the edge of the view, then back by 30 points | it moves by 30 points from the edge | within 0.01 point |
| Seen straight along the line, and a length of 0 | dots, no arrowheads | as expected |
| Diameter of a ⌀4 mm hole | two arrowheads on the rim, the label in its old place | as expected |
| Radius of that hole | one arrowhead on the rim, a dot at the centre | as expected |
| A row of four holes with one uneven gap, in four directions and four sizes on the screen | a tip on both ends of each gap, also of the uneven one in its own colour | within 0.1 point |
| The numbers and the labels of that row | none lies on an arrowhead | as expected |
| Switched on and off again | same dots and texts as before; same selection, measurement and design | as expected |

Test runs:

- `solidcraft-ui-egui`, the tests for Measure, the view, the tool panels, the dimensions and the markers: 472 passed, 0 failed, 6 ignored. These six are marked as ignored in the source already.
- `solidcraft-ui-kit`, the tests for the choice controls and the gallery: 54 passed, 0 failed. These ran on `3d887593b9`; nothing in that crate has changed since.
- `cad-geom`, all library tests: 627 passed, 0 failed, 1 ignored.
- `cargo clippy` with `-D warnings` for `cad-geom`, `solidcraft-ui-kit`, `solidcraft-ui-egui` and `solidcraft`, all targets: no warnings.
- `cargo fmt --all --check`, also for `cad-geom`, and `cargo xtask` with `app-geometry`, `assets`, `layers`, `lists`, `maths-copies`, `mesh-decisions`, `raw-files`, `skills`, `ui-containers` and `ui-text-ids`: all passed.

A screenshot of the app without this change and one of this branch with the switch off are the same in every pixel of the view (same part, same view, 1280 × 720). In the panel, only the fade at its lower edge differs a little, because one more row follows below it.

Not run here: the complete test suites, `cargo xtask i18n` and the wasm build. CI covers them.

## Screenshots of the behavior

The box of the issue, 20 × 10 × 5 mm, with the corners (0, 0, 5) and (20, 0, 5) picked. Taken from the running app at 1280 × 720.

Before: a dot at each end.

![Before: the measured line with a dot at each corner](measure-arrowheads/before.png)

After: the switch is on.

![After: the measured line with an arrowhead at each corner](measure-arrowheads/after.png)

1. Measure is on the Inspect tab.

![The Inspect tab with the Measure button and its tooltip](measure-arrowheads/1-ribbon.png)

2. Pick the two corners and scroll the panel down to the switch.

![The switch Arrowheads at the ends below the results](measure-arrowheads/2-option.png)

3. The label dragged away. The tips stay on the corners.

![The label away from the part, the arrowheads on the corners](measure-arrowheads/3-label-moved.png)

4. The view turned.

![The turned view with the arrowheads on the same corners](measure-arrowheads/4-view-turned.png)

5. Zoomed out until the line is too short: the arrowheads point in from outside.

![A small box with the arrowheads outside the two corners](measure-arrowheads/5-short.png)

6. Dual units, and a design in inches.

![The label 20.00 mm [0.7874 in]](measure-arrowheads/6-dual-units.png)

![The label 0.7874 in [20.00 mm]](measure-arrowheads/7-inch.png)

7. The diameter and the radius of a hole.

![A hole with an arrowhead on each side of its rim](measure-arrowheads/8-diameter.png)

![A hole with one arrowhead on its rim and a dot at the centre](measure-arrowheads/9-radius.png)

8. The gaps in a row of three holes.

![Three holes with arrowheads at both ends of each gap](measure-arrowheads/10-gaps.png)

The same row running down the screen: the numbers stand beside the arrowheads.

![The row of holes from top to bottom, each number clear of the arrowheads](measure-arrowheads/14-gaps-down.png)

9. The dark theme.

![The same in the dark theme](measure-arrowheads/11-dark.png)

10. A small window (800 × 560), before and after.

![The small window before](measure-arrowheads/12-small-before.png)

![The small window after, scrolled to the switch](measure-arrowheads/13-small-after.png)

## Integration status

Based on #40717 at `9f5e7b323c`, which is based on `main` at `47d91ba1d8`. It merges without conflicts into `main` at `d1638ba19a`.

These open pull requests touch the same area. They were checked with `git merge-tree`, as text only; the merged code was not built.

- [#38580, second moments of area of a planar face](https://github.com/tangency-labs/solidcraft/pull/38580) at `a3e70c9934`: no conflict.
- [#37730, diameter and radius of flat round faces](https://github.com/tangency-labs/solidcraft/pull/37730) at `7554f22334`: no conflict.
- [#39703, driven angles of a sketch](https://github.com/tangency-labs/solidcraft/pull/39703) at `085ced8008`: no conflict.
- [#32098, Capture Position asks only before a command that changes the design](https://github.com/tangency-labs/solidcraft/pull/32098) at `d156064278`: it conflicts with `main` in six files. With this change it is the same six files.
