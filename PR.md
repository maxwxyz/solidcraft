Compare Bodies: colours show the distance at every point, with the largest one marked

Fixes #40207
Part of #40208

## Change

You have two versions of a surface, for example one you rebuilt from an imported one, and want to see where they differ and by how much. Compare Bodies finds the difference, but its `color` option paints whole faces in one of two colours. A large face that is off by 0.4 mm at one corner turns red from end to end, the same as one that is off everywhere.

Now select two bodies and start **Inspect → Check → Compare Bodies**. The first body is coloured by its distance to the second:

- Distances have a sign: plus on the side the second body's normals point to (outside a solid), minus on the other. The colours run evenly over a face, also over a flat face that the view draws as two triangles.
- A ring and a label mark the largest distance on each side, for example "+0.40 mm".
- The colour key has a range to type, as Draft Analysis has. By default it reaches as far as the largest distance, the same both ways.
- **Limit** leaves out what is further away than the length typed. What has nothing of the second body opposite it, past that length or past the edge of a surface body, is hatched grey, is listed as "Not compared" and does not count in the mean.
- It is a view only: the design stays as it is and there is no undo step. The × of the analysis turns it off.

A command gets the same with `map`. `color` and the rest of the reply stay as they are:

```json
{"command": "inspect.compare", "params": {"a": "Rebuilt", "b": "Original", "map": {"range_mm": [-0.1, 0.1]}}}
```

`map` is `true` or `range_mm`, `within_mm` and `only` (the map without looking for the regions). `clear` turns the colours off.

**Where the numbers come from.** Points of the first body's exact faces, 0.5 mm apart by default and at most about 20 000, are measured to the second body's exact faces, with the side they lie on. The label shows the value of the reply. The triangles the view draws carry colours alone.

**Decisions to look at**

- While the colours show, the second body is left out of the view and of picking, as it would cover them. The Browser keeps showing it as visible, and it is back as soon as the colours are off.
- Started from the ribbon, the tool shows the colours and does not look for the regions. Until now it computed them on the window's thread and showed nothing of them. A command without `map` replies as before. The tooltip still speaks of material and volume, which the review window named under Integration status shows; it is left as it is.
- The measuring runs beside the window, as Thickness Analysis does: a row in the operations panel, stopped by its × or Esc.
- `map` refuses a mesh body with a message, as it has no exact faces. A scan as a point cloud has its own comparison, `pointcloud.deviation`. That one replies with numbers and draws nothing, and it gives a sign only for a body that encloses a volume, so there was no scale or colouring in it to use here. The sign means the same in both: plus is outside.
- The colours are the theme's curvature ramp, which gets lighter all the way and so also reads without telling hues apart.

**Not in this change:** comparing two edges or 3D curves (step 5 of the issue). It needs its own picking and its own way of drawing colours along a line. Comparing a picked face or a mesh body is not included either.

Changes a default: no

Test change: the list of the command's parameters in `crates/engine/tests/unit/schema/compare_tests.rs` has the two new ones, `clear` and `map`. All other expectations of existing tests are unchanged.

## Validation

The tests below ran at `6c81b1375c`, in the `ci` profile with less optimisation for the kernel and the window.

The table of the issue, as tests in `compare_tests.rs` (within 0.001 mm) and by the command line. An open sheet has no outside, so its sign is that of the side its normals point to; here they point up.

| A against B | Largest expected | Measured | Mean expected | Measured |
|---|---:|---:|---:|---:|
| flat sheet 40 × 30 mm, 0.3 mm up | +0.300 | +0.300 | +0.300 | +0.300 |
| the same with A and B swapped | −0.300 | −0.300 | −0.300 | −0.300 |
| sheet tilted from 0 to 0.4 mm, against a larger flat one | +0.400 at x = 40 | +0.400 at x = 40 | +0.200 | +0.200 |
| cylinder ⌀20.2 against ⌀20 | +0.100 | +0.100 | +0.100 | +0.100 |
| the same with A and B swapped | −0.100 | −0.100 | −0.100 | −0.100 |

The other checkboxes, each a test:

- The value the view colours by is a hundredth of x at every point of the tilted sheet, so 0.2 mm at x = 20. A picture of a quad sloped the same way shows the same colour on both sides of the edge its two triangles share.
- What is past a free edge, or further away than `within_mm`, has no value, is listed under `not_compared` and is in neither the mean nor the largest value.
- The largest value the view marks is the one in the reply.
- Turning the colours on and off leaves the design and the undo list as they were, and the rest of the reply is equal to that of a call without `map`.
- In the window: the measuring starts beside it, Esc stops it, the second body is not drawn over the colours, the label shows, and the card changes the range and the limit one at a time.

Test runs:

- `solidcraft-engine`, unit tests on comparing, analyses, the view, the status row, schemas, plugins and hostile parameters: 70, 888 and 419 passed, none failed.
- `solidcraft-engine`, integration tests of all commands and schemas: 2200 passed, none failed.
- `solidcraft-ui-egui`, unit tests on the new view, thickness, status row, details card, colours, control channel, operations and toolbar: 5, 282 and 939 passed, none failed.
- `solidcraft-gpu`, `analysis_hooks` on a software Vulkan device: 5 passed.
- `solidcraft-cli`, all integration tests: 211 passed, 2 failed for reasons of the machine: `json_out_does_not_replace_a_file_the_caller_cannot_write` as it ran as root, and `linux_software_policy_finds_opengl_llvmpipe_without_vulkan_icd` as no Mesa OpenGL was installed.
- solidcore: `cad-geom` `foot` 8 passed, `solidcore-ops` `side_distances` 3 passed, `solidcore-kernel` `free_edges` 1 passed.

Checks of `cargo xtask ci`, run one by one, all without a finding:

- At `6c81b1375c`: `fmt --check` (and solidcore's own), `assets`, `icons`, `licences --check`, `lists`, `skills`, `layers`, `package-includes`, `ui-containers`, `ui-modules`, `mesh-decisions`, `app-geometry`, `maths-copies`, `raw-files`, `ui-text-ids`, `i18n --check`, `kernel-cases --coverage`. In solidcore: clippy with `-D warnings` for `cad-geom`, `solidcore-ops` and `solidcore-kernel`, the panic-site inventory, and `cargo check` for wasm32.
- At `aa61f34f56`, after which only solidcore changed: clippy with `-D warnings` for all targets of the eight changed SolidCraft crates and `xtask`, `wasm` (61 crates) and `shared`.

Not run here: the rest of the engine's and the window's tests, clippy of the unchanged crates, solidcore's kernel rig and `web-offline-test`.

## Screenshots of the behavior (when observable)

Same model and same view with the command line, a 40 × 30 × 10 mm block and a copy whose top rises from 10 mm to 10.4 mm.

Before (`757210624b`, `"color": true`): the whole top is red.

![Before: the whole top face is red](before.png)

After (`"map": {"range_mm": [-0.4, 0.4]}`): the colour follows the distance. The command line's pictures carry the colours only, without key and label, as with the other analyses.

![After: the top runs evenly from the colour of zero to that of 0.4 mm](after.png)

In the window at 1280 × 720. Both bodies selected, **Inspect → Check → Compare Bodies**:

![The Check menu with Compare Bodies](1-menu.png)

The first body in its colours, with the largest distance marked:

![The coloured body with the label +0.40 mm](2-colours.png)

The card with the range and the key:

![The card with Range to, Range from, Fit range, Limit and the key](3-key.png)

**Limit** on, within 0.2 mm. What is further away is hatched and "Not compared":

![The key with the row Not compared](4-limit-key.png)

![Half of the top is hatched, the largest distance is now +0.20 mm](5-not-compared.png)

Small window, 900 × 620:

![The colours and the label in a small window](6-small-window.png)

<details><summary>The model</summary>

```json
[
 {"command": "solid.box", "params": {"length": 40, "width": 30, "height": 10, "body_name": "Original"}},
 {"command": "sketch.create", "params": {"plane": "XZ", "name": "Rebuilt side"}},
 {"command": "sketch.line", "params": {"points": [[0, 0], [40, 0], [40, -10.4], [0, -10]], "closed": true}},
 {"command": "sketch.finish", "params": {}},
 {"command": "solid.extrude", "params": {"sketch": "Rebuilt side", "distance": 30, "operation": "new", "body_name": "Rebuilt"}},
 {"command": "inspect.compare", "params": {"a": "Rebuilt", "b": "Original", "map": {"range_mm": [-0.4, 0.4]}}}
]
```

</details>

## Integration status

Based on `757210624b`. It also merges without a conflict with `main` at `47d91ba1d8` (25 December 2026); that merge was checked as text and not built.

Two open pull requests work on the same command. Checked with `git merge-tree`:

- [Compare Bodies: find deviations and regions on the exact faces, not mesh triangles](https://github.com/tangency-labs/solidcraft/pull/36346) (draft, at `e72ad5c6d1`): no conflict, and the functions this change calls have the same signatures after the merge. This change does not wait for it: the colours and their numbers come from exact faces already. That pull request replaces the meshes in the regions and in `deviation`, which this one leaves alone. Until it lands, `deviation` of a curved body still carries the error of its triangles (0.1025 mm for the cylinder of the table), while `map` says 0.1000. Its distance queries could later take the place of the ones in `crates/kernel-solidcore/src/side_distance.rs`; that is the one spot to change.
- [Compare Bodies: review added and removed material in 3D and export the results](https://github.com/tangency-labs/solidcraft/pull/36514) (at `ce0b9162b4`): one conflict of a few lines in `crates/engine/src/cmd/compare.rs`, where both add a function in front of `compare_bodies`. Keep both: its new signature, and the call of `compare_map::alone` at the top of `compare_command`. That pull request opens a review window from the same ribbon entry. When it lands first, the entry should open its window and the colours belong there as a switch; the command and the view need no change for that.

Outside its own files the change touches `surface_analysis.rs` in two lines, as the new kind of analysis has to be listed in two `match` expressions there.
