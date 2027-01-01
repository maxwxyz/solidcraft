# PR 45807 (#45711): the four review notes

Commit: `eab14de32f02fb1478f6b3a7b63891d74e11f266`, one commit directly on `1d1dc804ea`, without `main`.

Files: `crates/ui-egui/src/design_properties.rs`, `crates/ui-egui/src/lib.rs` (one line),
`solidcore/crates/cad-geom/src/circle_points.rs`.

## Replies

1. Focus and pointer: "Fixed: the pointer and the keyboard focus are now kept apart and the pointer wins, also when the focused row is drawn later."
2. Several views: "Fixed: only the view under the pointer reports a line, and the window takes it over once after all views are drawn, so no other view can clear it and nothing stays lit when the pointer leaves or the view closes."
3. Last side of the circle: "Fixed: the hit test now also covers the side from the last corner back to the first; the open axis lines are tested as before."
4. Geometry in solidcore: "Fixed: the corners now come from the new `cad_geom::circle_points::chorded_circle`, and the window only projects them; cad-geom had no function that gives a circle as a closed line."

## Good to know

- The line in `lib.rs` is needed for note 2: `design_properties::views_drawn` runs at the end of `show_workspace`, after the last view.
- The order is now: row or number under the pointer, line under the pointer, keyboard focus, axis kept by a click. Before, a focused value also won over a line under the pointer in the view.
- `place_gizmo.rs` has its own `circle` in the app crate. It was there before and is not changed here.

## Tests

New, one for each of notes 1 to 3, in the tests of `design_properties.rs`:

- `the_pointer_points_out_an_axis_before_the_focus`
- `the_view_with_the_pointer_points_out_the_axis_in_every_view`
- `every_side_of_the_circle_points_out_the_equal_moments`

Counter-check: with the old behaviour of notes 1 to 3 put back into the new code, all three fail with the
reported faults. `the_focus_points_out_an_axis` fails there too, because it now reads the new focus field.

For note 4, in `circle_points.rs`: `a_chorded_circle_has_equal_chords_in_its_plane`.

| Check | Result |
|---|---|
| `design_properties` tests | 37 passed |
| `ui_kit_guard`, `context_menu` and `view_tiles` tests | 168 passed |
| all cad-geom library tests | 1346 passed, 1 ignored |
| Clippy `--all-targets -D warnings`, cad-geom and ui-egui | clean |
| rustfmt on the three files | clean |
| `cargo xtask lists`, `layers`, `app-geometry`, `maths-copies`, `ui-containers` | passed |
| `cargo check -p solidcraft-ui-egui --target wasm32-unknown-unknown` | passed |

## Not run

- The full `cargo xtask ci`, the full `cargo xtask wasm` and the other tests of ui-egui.
- Views in native windows of their own: the code path is the same, but no test covers it.
- No new pictures: the look does not change.
