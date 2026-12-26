<!-- Branch: claude/sphere-preselected-edge -->
<!-- Title: Box, Sphere, Torus and Wedge go to an edge selected before the tool starts -->

## Change

Box, Sphere, Torus and Wedge have a Point field that says where the new body goes. With the tool open, a click on an edge fills the field and moves the body there. With the edge selected first and the tool started after, the field showed the edge, but X, Y and Z stayed at 0 and the body was made at the origin.

Now an edge selected first places the body as a click on it does: a round edge at the centre of its circle, a straight one at its middle.

The tool read its starting place from a selected face, corner or sketch point only. An edge in the Point field now goes through the function a click uses (`primitive_placement::picked`). When several things are selected, the one the field shows decides.

Edit Feature keeps the saved place of a Box, Sphere, Torus or Wedge, whatever is selected. Before, a selection took its place, and a box saved by its centre then had a corner as well, so OK was refused even without a change.

A snap point picked for Offset Plane's Through point or Plane at Angle's Pivot keeps its reference from the pick on. It was looked up at OK, and the window remembers only the last 256 snap points: past those the plane was saved with a fixed vertex and no longer followed the edge.

Fixes #40243. Part of #39319. Builds on #40135, which makes a click on a round edge its centre, and through it on #39692 and #39683.

Changes a default: no

## Validation

Head `538277049b`. The table was measured on `cfde397820`; the later changes touch Edit Feature and the two planes, not a new body.

A rod of radius 10 and 40 mm long along X at height 20, whose round end has its centre at (40, 0, 20), and a block with a straight edge from (60, 0, 6) to (80, 0, 6). In the running app, with the nightly `0.72.0-nightly.20261225.242.1` (`main` at `26dd4cd048`) and with this branch: the edge clicked and the tool started, and the other way round, the tool started and the edge clicked. The place saved with the new body, the same for Sphere, Torus, Box and Wedge:

| Edge | Before (nightly), edge first | Before, tool first | After, edge first | After, tool first |
|---|---|---|---|---|
| round | (0, 0, 0) | (40, -8.18, 14.25), on the rim | (40, 0, 20) | (40, 0, 20) |
| straight, clicked at x = 75 | (0, 0, 0) | (70, 0, 6) | (70, 0, 6) | (70, 0, 6) |

The round edge with the tool open is #40135's change, the column "edge first" is this one's.

On `538277049b`, with a 32 MB thread stack:

- The app crate's tests filtered to `primitive`, `round_pick_tests`, `fields_of_one_purpose`, `sketch_point`, `placement`, `preselect`, `dialogs::auto`, `dialogs_frame`, `snap_wake`, `dialog_drag_undo`, `construct`, `coil` and `edit_feature`: 1010 passed, 0 failed.
- The three tests of the last commit against the code before it (`ebfee93c32`): all three fail.
- Clippy with warnings as errors for the app crate, all targets: clean.
- `cargo fmt --all -- --check`, `git diff --check` and `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions` and `ui-containers`: clean.

On `cfde397820`:

- With the lines of `dialogs.rs` as they were before this change, the new test fails (`the X editor shows "40 mm"`), and the two tests of #40135 for a click still pass.

Not run: the whole test suite, and Clippy for the other crates; CI does that. The last commit was not tried in the running app.

New, in `crates/ui-egui/src/primitive_units_tests.rs`: `an_edge_selected_first_places_the_box_sphere_torus_and_wedge_as_a_click_on_it_does`, all four tools with the round edge, the round edge and a face selected after it, and a straight edge, and a sphere made at the round end. In the same file, `an_edited_box_sphere_torus_or_wedge_keeps_its_place_whatever_is_selected`: a box by its centre and by its corner, a sphere, a torus and a wedge, each edited with a round edge, a straight edge, a flat face, a round face and a corner selected. In `round_pick_tests.rs`, `a_plane_keeps_the_snap_point_picked_for_it_after_many_more_were_woken`: the middle of an edge and the centre of a circle, for both planes, which follow the model afterwards. In `dialogs_auto_tests.rs`, `a_snap_point_keeps_its_reference_through_a_change_of_method`. No existing expectation changes.

Not changed: the Cylinder and the Cone have a Face field, which takes no edge selected first.

## Screenshots of the behavior (when observable)

A rod with the round edge at its end selected, then Sphere is started. Same model and same view in all pictures.

![The edge selected](images/sphere-edge-selected.png)

Before (nightly `0.72.0-nightly.20261225.242.1`, built from `main`): the Point field shows the edge, X, Y and Z are 0, and the sphere is at the origin.

![Before](images/sphere-edge-before.png)

After: the field shows the centre of the edge, and the sphere is there. It touches the rod now, so Operation says Join, as it does after a click.

![After](images/sphere-edge-after.png)

## Integration status

Starts at #40135, `9f27e673b8`, with `main` merged in up to `a72450a30b`. `main` at `f395dd6b6c` conflicts in one line of `selection_label` (`crates/ui-egui/src/dialogs.rs`), which #39683 brings; it is resolved there. Checked for text conflicts on `cfde397820`: none with #40221 at `95d0a75984` or #40475 at `3f0744c760`. #40141 at `22ff61326b` and #39755 at `2bd040c5a9` have conflicts with `main` itself; #39755 also changes the same places in `crates/ui-egui/src/dialogs.rs` and `dialogs_auto.rs`. With #40874, and so with #40476, there is a conflict in `dialogs.rs`, which #40135 has with them too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
