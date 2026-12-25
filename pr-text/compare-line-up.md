Compare Bodies: line up a part that lies somewhere else by three points on each body

Part of #39284

Builds on #40235, which colours one body by its distance to another. The first commit of this change is the one after its last.

## Change

You have a part and a second version of it, for example a supplier's STEP file, and want to know whether both are the same shape. The second one often has its own origin and lies somewhere else, perhaps turned. `inspect.compare` then reports the whole part as different, with the distance between the two as the largest deviation. Until now you had to move the second body by hand first, which adds a step to the design, or export both.

Now give the command three points on each body that belong together, such as corners or hole centres, in mm:

```json
{"command": "inspect.compare", "params": {"a": "A", "b": "B", "align": {
  "points_a": [[0, 0, 0], [40, 0, 0], [0, 20, 0]],
  "points_b": [[100, 0, 0], [140, 0, 0], [100, 20, 0]]}}}
```

It compares a copy of the second body, moved so that its points lie on those of the first. The design does not change: no body or joint moves, and there is no undo step. The reply says how the copy was moved:

```json
"alignment": {"method": "three_points", "translation": [-100, 0, 0], "angle_deg": 0, "point_error_mm": 0}
```

- The first point goes onto the first, the second onto the line through the first two, the third into their plane. `translation` is how far the first point moved, `angle_deg` the turn about it, and `point_error_mm` how far the second or the third point still is from its own.
- The measures of `b`, the differences and the regions are those of the copy, where it lies on `a`.
- The copy is only turned and moved. A mirrored part shows its differences and is never made to fit.
- Points further apart on one body than on the other than the `tolerance` allows make a warning: the deviations may then come from the points.
- Refused with the reason, at every parameter-check level: three points on one line, two equal points, a wrong number of points, and numbers that are no coordinate.
- Mesh bodies are lined up the same way.
- Without `align` the bodies are compared as placed and the reply is the same as before.

**Where the maths is.** The motion is solidcore's (`cad_geom::affine::points_onto`). It takes the frame of three points from `frame::frame` and the motion between two frames from `match_frames`, which Align uses too, and adds the refusals and the remaining error. The copy is the exact body, placed as an occurrence is, so the cuts and measures are exact as before.

**Decisions to look at**

- **`align` together with `map` is refused** with a message. The colours of #40235 are drawn on `a` where `b` is placed: the view would hide `b` although it lies elsewhere, and a later move of either body would leave the points behind. That belongs with the window's row for this.
- `translation` is the move of the first point, not the last row of a matrix. For a turned part the matrix's row depends on how far the part is from the world origin and says little.
- Three points count as on one line when the triangle's height is at most 1/10 000 of its longest side. Points typed to 0.001 mm on a line of 10 mm are then still a line, and a part 5 mm wide and 2 m long is not.
- `color` works with `align`: as before it colours the faces of both bodies in the design and is an undo step of its own.

**Not in this change:** `align: "auto"` (refused with a message that says so), pairs of faces, and the row in the window.

Changes a default: no

Test change: two lists of parameters get the new one, no expectation of an existing test changes. `schemas_and_the_key_check_agree` in `crates/engine/tests/unit/schema/compare_tests.rs` names `align`, and `tests/units/length_fields.txt`, written by its own test, names the two lists of points.

## Validation

Expected values worked out by hand, measured with the command line built from `26920729b8` (only help text, handbook and the list of point fields changed after it):

| `b` compared with the plate `a` (40 × 20 × 5 mm, hole ⌀6 at 10, 10) | | Expected | Measured |
|---|---|---:|---:|
| the same plate 100 mm along X, as placed (before) | largest deviation | 100 mm | 100.000 mm |
| the same, with `align` | largest deviation | 0 mm | 3.1e-14 mm |
| | `identical` | true | true |
| | `translation` | [-100, 0, 0] | [-100, 0, 0] |
| | `angle_deg` | 0 | 0 |
| | volume of the copy, 4000 − 45 π | 3858.628 mm³ | 3858.628 mm³ |
| a copy turned 30° about Z, then 15° about X, moved by (100, 7, −3), as placed | `identical` | false | false (94.852 mm) |
| the same, with `align` | largest deviation | 0 mm | 3.4e-14 mm |
| | `translation` | [-100, -7, 3] | [-100, -7, 3] |
| | `angle_deg`, from 1 + 2 cos θ = cos 30° + cos 30° cos 15° + cos 15° | 33.46386° | 33.46386° |
| 100 mm along X, hole 0.5 mm further along, with `align` | largest deviation | 0.5 mm | 0.500 mm |
| | regions | 2, both at the hole | 2, both within x 7 to 13.5, y 7 to 13 |
| | volume of each crescent | 14.9826 mm³ | 14.9826 mm³ |
| the plate written as a mesh and read back 100 mm along X, with `align` | largest deviation | below 0.01 mm | 0.0085 mm |
| second point of `b` 2 mm short | `point_error_mm`, warning | 2 mm, one | 2 mm, one |

A mirrored part, a plate with a block of 10 × 6 × 5 mm on one corner, and its mirror image at the YZ plane, with the corners that belong together: `point_error_mm` 0, `identical: false`, largest deviation 10.000 mm. Three points have no handedness, so the points match and the parts do not.

The second placement of a component, turned and moved as above, comes out identical too. That case, the design left as it was (the same document, the same number of undo steps, the same view) and the refusals at each of the three parameter-check levels are tests:

- `crates/engine/src/cmd/compare_tests.rs`: `a_part_somewhere_else_is_lined_up`, `a_turned_part_is_lined_up`, `a_moved_hole_is_all_a_lined_up_part_differs_by`, `a_mirror_image_is_not_made_to_fit`, `points_that_do_not_match_are_warned_about`
- `crates/engine/tests/unit/schema/compare_tests.rs`: `align_is_checked_at_every_level`
- `solidcore/crates/cad-geom/src/affine.rs`: `points_onto_tests`, five tests

Run on Linux at `bf66451fcf`, the head of this change:

| Run | Result |
|---|---|
| engine unit tests, `compare` | 82 passed |
| engine integration tests, `schema` (with `align_is_checked_at_every_level`) | 844 passed |
| engine unit tests, `schema::` | 410 passed |
| `solidcraft-mcp` unit tests (the agent skills are checked there) | 325 passed |
| `cargo xtask kernel-stub` | builds without solidcore |
| `cargo xtask wasm` | 61 crates build |
| `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `skills`, `ui-text-ids`, `ui-containers` | passed |

Run at `26920729b8`, whose code is the same but for the texts and the list named above:

| Run | Result |
|---|---|
| `cad-geom`, all tests | 642 passed, 2 ignored |
| Clippy with `-D warnings`, all targets: `solidcraft-engine`, `solidcraft-kernel`, `solidcraft-kernel-api`, `cad-geom` | no findings |

Not run: the whole `cargo xtask ci`, the handbook build, Windows and macOS. A run of all engine unit tests in one process was ended after 4,534 of 13,883 passed. One failed in it, `a_join_right_after_the_first_open_of_a_step_file_works_on_the_part_its_check_healed`; alone it passed three times of three. It uses a check of imported files that the tests of one process share, and does not reach this change.

## Screenshots of the behavior (when observable)

A command without a window, so the call and its numbers instead of a picture. Two plates of 40 × 20 × 5 mm with a hole of ⌀6, the second 100 mm further along X:

```json
{"commands": [
  {"command": "solid.box", "params": {"length": 40, "width": 20, "height": 5, "body_name": "A"}},
  {"command": "solid.hole", "params": {"position": [10, 10, 5], "diameter": 6}},
  {"command": "solid.box", "params": {"length": 40, "width": 20, "height": 5, "corner": [100, 0, 0], "operation": "new", "body_name": "B"}},
  {"command": "solid.hole", "params": {"position": [110, 10, 5], "diameter": 6, "targets": ["B"]}},
  {"command": "inspect.compare", "params": {"a": "A", "b": "B"}},
  {"command": "inspect.compare", "params": {"a": "A", "b": "B", "align": {
    "points_a": [[0, 0, 0], [40, 0, 0], [0, 20, 0]],
    "points_b": [[100, 0, 0], [140, 0, 0], [100, 20, 0]]}}}
]}
```

`solidcraft-cli run plates.json --results`, the `verdict` of the two comparisons:

| | |
|---|---|
| as placed | 2 regions differ by more than 0.01 mm: 1 with material only in `A` (3858.628 mm³), 1 only in `B` (3858.628 mm³) |
| with `align` | identical within 0.01 mm (largest deviation 0.0000 mm), `B` lined up with `A` by three points |

What is refused:

| `align` | Message |
|---|---|
| `points_b` (0, 0, 0), (40, 0, 0), (20, 0, 0) | `align.points_b`: the three points lie on one line: pick another one |
| `points_b` with one point twice | `align.points_b`: two of the three points are the same: pick three different ones |
| two points | `align.points_b` must be three points [x, y, z] in mm (got 2) |
| a coordinate of 1e300, or none | `align.points_b`: each point must be [x, y, z] of numbers in mm, each below 1e9 in size |
| `"auto"` | `align: "auto"` is not available yet: give {points_a, points_b}, three points on each body |
| together with `"map": true` | `map` colours `a` by its distance to `b` where `b` is placed, so it cannot be combined with `align`: leave one of them out |

## Integration status

Builds on `158481478a`, the head of #40235, and needs it merged first. The merge base with `main` is `bbf3c1b300`; today's `main` is not merged in, and conflicts with it were not checked. #40421 changes the same command (`a` and `b` may be edges or curves) and also builds on #40235, so whichever lands second has to be brought together with the other in `crates/engine/src/cmd/compare.rs` and `crates/engine/src/schema/compare.rs`. CI has not been looked at.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7Fvea3XaPrUu3WcBu
