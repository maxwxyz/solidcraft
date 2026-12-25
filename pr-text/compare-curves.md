Compare Bodies: compare two edges or curves, with colours along the first one

Fixes #40207
Part of #40208

Builds on #40235, which colours one body by its distance to another. The first commit of this change is the one after its last.

## Change

You have two edges that should run at the same distance from each other, for example along the gap between two surfaces, or a curve you drew again from an imported one. Until now you could measure single points between them, but not see where along the edge the distance changes.

Now select two edges, or curves of a sketch or a 3D sketch, in any mix, and start **Inspect → Check → Compare Bodies**, as for two bodies. The first one is coloured along its length by its distance to the second:

- A ring and a label at the largest distance show it and the mean, for example "Largest 0.85 mm, Mean 0.47 mm".
- The colour key, the range to type, **Limit** and the × that turns the colours off are the ones two bodies have.
- What lies past an end of the second curve, or further away than the limit, is "Not compared": it is drawn in the plain body colour and counts neither in the largest distance nor in the mean.
- Esc stops the measuring until the two are compared again. Each view of the design keeps the two curves compared there, also when their bodies are renamed, and undo brings back what was measured before.
- It is a view only: the design stays as it is and there is no undo step.

A command takes the same as `a` and `b`:

```json
{"command": "inspect.compare", "params": {"a": {"edge": [20, 0, 10.3], "body": "Rebuilt"}, "b": {"sketch": "Outline", "curve": "w1"}, "map": true}}
```

The reply has `curves`: `largest` (the distance, its point and the nearest point of the other curve), `mean_mm` by length, the length compared and the length that is not. Without `map` it gives the numbers and leaves the view alone. Body names work as before, and every reply for two bodies is unchanged.

**Where the numbers come from.** The kernel walks the first exact curve in even steps of its length, 0.5 mm apart by default (64 to 10 000 steps), and takes the nearest point of the second exact curve at each. The largest distance is then followed to its peak between two steps. The points it measured are also the ones the colours are drawn through. No display line is read.

**Decisions to look at**

- **The distance has no sign.** A curve in space has no side, so there is no plus and minus as between two surfaces. The colours run from zero to the largest distance instead of the same both ways.
- Without `a` and `b`, two selected edges or curves are taken only together with `map`. A call without `map` keeps comparing the two selected bodies or the design's only two, as today.
- One body and one curve is refused with a message, and so is `color` with two curves, as it colours faces.
- An edge that only exists as a traced line between two free-form faces has no exact curve and is refused with that reason. The same goes for a sketch curve known only as points.
- The coloured curve is drawn over the model and the sketches, 4 pixels wide, so that it can be read where a body or its own sketch line lies in front. While the colours show, the two curves stay selected but are drawn without the selection's blue: they lie close together, and it would cover the colours.
- An edge is found again after its body has moved or changed, by its name.
- The coloured curve is drawn while its body or its sketch is shown, so not on a body that is hidden or at 0 %.

**Not in this change:** comparing a curve with a surface, which would give the distance a side.

Changes a default: no

Test change: none of an existing test. Tests are only added, in `crates/engine/src/cmd/compare_tests.rs`, `crates/engine/tests/unit/schema/compare_tests.rs`, `crates/ui-egui/src/distance_map.rs`, `solidcore/crates/solidcore-ops/tests/measure.rs` and beside the new kernel query. `tests/units/length_fields.txt`, the generated list of length and point fields, gains the two points of the edges.

## Validation

Expected values worked out by hand, as tests in `compare_tests.rs` (within 0.000001 mm) and measured with the command line:

| First curve against the second | Largest expected | Measured | Mean expected | Measured | Not compared expected | Measured |
|---|---:|---:|---:|---:|---:|---:|
| two parallel lines of 40 mm, 0.3 mm apart | 0.300 | 0.300 | 0.300 | 0.300 | 0 | 0 |
| a line that rises from 0 to 0.4 mm over 40 mm, against a level one reaching past it | 0.400 at x = 40 | 0.400 at x = 40 | 0.200 | 0.200 | 0 | 0 |
| the same with a limit of 0.2 mm | 0.200 at x = 20 | 0.200 at x = 20 | 0.100 | 0.100 | 20.001 (half) | 20.001 |
| quarter circle of radius 10.1 mm against one of 10 mm, and the other way round | 0.100 | 0.100 | 0.100 | 0.100 | 0 | 0 |
| a line of 40 mm against one of 20 mm, 0.3 mm apart | 0.300 | 0.300 | 0.300 | 0.300 | 19.990 | 19.990 |
| top front edges of two boxes, 10.3 and 10 mm high | 0.300 | 0.300 | 0.300 | 0.300 | 0 | 0 |
| rim of a ⌀20.2 mm cylinder against that of a ⌀20 mm one | 0.100 | 0.100 | 0.100 | 0.100 | 0 | 0 |

All in mm. A point up to `tolerance` (0.01 mm) past an end of the second curve still counts as opposite it, as past the free edge of a surface: hence 19.990 and not 20.

The table was measured with the command line built from `62b67f7aae`. After that commit only tests and the list of length fields changed.

**Tests** on Linux with software graphics; the app crates with the project's `ci` profile, the kernel and window crates less optimised so that they build in the memory of the machine. Focused on what the change touches, not the whole suite:

| Tests | Commit | Passed | Failed |
|---|---|---:|---:|
| `solidcore-kernel`: `curves_apart` | `253c9551d4` | 8 | 0 |
| `solidcore-ops`: `measure` | `253c9551d4` | 61 | 0 |
| `solidcraft-engine`, integration: `unit::schema`, `unit::cmd` | `62b67f7aae` | 2201 | 0 |
| `solidcraft-engine`, unit: `compare`, the length field list | `6cce1e70d4` | 84 | 0 |
| `solidcraft-engine`, unit: `schema::` | `6cce1e70d4` | 411 | 0 |
| `solidcraft-engine`, unit: analyses, status row, view, plugins, commands, placements | `62b67f7aae` | 925 | 0 |
| `solidcraft-engine`, unit: `hostile`, `every_`, `registry`, `catalog`, `mesh_decision`, docs | `253c9551d4` | 418 | 1, see below |
| `solidcraft-ui-egui`: `distance_map`, `copy_read_audit` | `5fdbf4493e` | 9 | 0 |
| `solidcraft-ui-egui`: overlays, details card, status row, jobs, control, highlight, documents | `5fdbf4493e` | 512 | 0 |
| `solidcraft-ui-egui`: `every_`, `hostile`, `message`, `catalog`, `esc`, `toolbar` | `5fdbf4493e` | 939 | 0 |
| `solidcraft-gpu`: `analysis_hooks` | `62b67f7aae` | 5 | 0 |
| `solidcraft-cli`, integration | `62b67f7aae` | 211 | 2, see below |

- The one engine failure was `every_length_and_point_field_is_listed`: the points of the two edges were missing in `tests/units/length_fields.txt`. `6cce1e70d4` lists them, and the test passes there.
- The two command line failures come from the test machine: `json_out_does_not_replace_a_file_the_caller_cannot_write` runs as root there, which may write any file, and `linux_software_policy_finds_opengl_llvmpipe_without_vulkan_icd` finds no OpenGL driver.
- New tests for the rules of #40235 on two edges: `a_map_of_two_edges_follows_their_bodies` (renames, placed bodies, undo and redo, views, a refused and a stopped call, an answer from a copy) and `two_edges_keep_to_a_stop_to_renames_and_to_their_view`.

**Checks**

- `cargo xtask` at `6cce1e70d4`: `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check`, `kernel-cases --coverage`, `wasm` (61 crates), `shared` (24 crates): no findings. `cargo fmt --all -- --check` in both workspaces: clean.
- Clippy with `-D warnings`, all targets: the changed app crates at `62b67f7aae`, `solidcraft-ui-egui` again at `5fdbf4493e`, `cad-values`, `solidcore-kernel` and `solidcore-ops` at `d6999c0a11`, after which `solidcore/` has not changed: no findings. solidcore's panic site check at `6cce1e70d4`: no new site.
- Not run here: the whole test suite, `web-offline-test`, macOS and Windows.

## Screenshots of the behavior (when observable)

Two surfaces with a gap between their edges, 80 and 76 mm wide. The gap widens along its length, from about 0.3 mm to 0.85 mm.

All pictures show the state of `62b67f7aae`; nothing visible has changed since. Same model and same view with the command line. Before, as in #40235, two edges cannot be compared, `inspect.compare` takes bodies only:

![Before: the two surfaces, the gap shows as a thin line](compare-curves/before.png)

After (`"map": true`): the colour follows the distance along the edge. The short piece at the left end, past the end of the other edge, is not compared and stays in the body colour. The command line's pictures carry the colours only, without key and label, as with the other analyses.

![After: the edge runs from dark, where the gap is small, to yellow at its widest](compare-curves/after.png)

In the window at 1280 × 720. Both edges selected, **Inspect → Check → Compare Bodies**. The tooltip still speaks of material and volume; it is left as #40235 leaves it:

![The Check menu with Compare Bodies, both edges selected](compare-curves/1-menu.png)

The first edge in its colours, with the largest and the mean distance at the widest place. The white line is the sketch the surface was made from:

![The coloured edge with the label Largest 0.85 mm, Mean 0.47 mm](compare-curves/2-colours.png)

The card with the key. "Not compared" is there because the first edge reaches past the end of the second:

![The card names both edges and has the key with the row Not compared](compare-curves/3-key.png)

**Limit** at 0.5 mm: past it the edge is not compared and has the body colour:

![The colours end at 0.50 mm, where the label is](compare-curves/4-limit.png)

Small window, 900 × 620:

![The colours and the label in a small window](compare-curves/5-small-window.png)

<details><summary>The model</summary>

```json
[
 {"command": "sketch.create", "params": {"plane": "XZ", "offset": 0, "name": "Door line"}},
 {"command": "sketch.spline.fit_point", "params": {"points": [[0, 0], [20, -5], [40, -7], [60, -5.6], [80, 0]]}},
 {"command": "sketch.finish", "params": {}},
 {"command": "surface.extrude", "params": {"sketch": "Door line", "distance": 30, "body_name": "Door", "curves": ["s1"]}},
 {"command": "sketch.create", "params": {"plane": "XZ", "offset": -0.3, "name": "Wing line"}},
 {"command": "sketch.spline.fit_point", "params": {"points": [[-4, 1.2], [20, -5.0], [40, -7.3], [60, -6.3], [72, -3.4]]}},
 {"command": "sketch.finish", "params": {}},
 {"command": "surface.extrude", "params": {"sketch": "Wing line", "distance": -30, "body_name": "Wing", "curves": ["s1"]}},
 {"command": "inspect.compare", "params": {"a": {"edge": [40, -0.3, 7.3], "body": "Wing"}, "b": {"edge": [40, 0, 7], "body": "Door"}, "map": true}}
]
```

</details>

## Integration status

Builds on [Compare Bodies: colours show the distance at every point](https://github.com/tangency-labs/solidcraft/pull/40235) at `158481478a`, merged into this branch without rewriting its history. Checked against, as text and without a build (`git merge-tree`):

- `main` at `47d91ba1d8` (25 December 2026): no conflict.
- [Compare Bodies: find deviations and regions on the exact faces, not mesh triangles](https://github.com/tangency-labs/solidcraft/pull/36346) at `0510811fbb`: no conflict. It changes how two bodies are measured; two curves have their own kernel query and do not use it.
- [Compare Bodies: review added and removed material in 3D and export the results](https://github.com/tangency-labs/solidcraft/pull/36514) at `ce0b9162b4`: one conflict of 26 lines in `crates/engine/src/cmd/compare.rs`, the one that #40235 has with it already. This change adds none. When its review window opens from the same ribbon entry, two selected edges or curves should keep starting the colours, as that window compares material.
