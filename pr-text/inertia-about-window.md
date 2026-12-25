# Properties: pick an edge, axis or point to take the moment of inertia about

Branch: `claude/inertia-about-window` (on top of `claude/inertia-about-axis`)

---

## Change

The Properties window shows a part's moment of inertia about its center of mass. For a part that turns about an edge or a shaft, that is not the number you need. The window now has an **About** row, first under **Moment of inertia**. It starts at **Center of mass**, as today. Choose **Edge, axis or point** and click in the view:

- A straight or circular edge, a round face, a construction or origin axis or a sketch line shows **About this axis** and **Radius of gyration**.
- A vertex, a construction point or an origin shows the whole tensor about that point, in world axes.

Part of [#10998, the moment of inertia about a chosen axis, point or coordinate system](https://github.com/tangency-labs/solidcraft/issues/10998). It builds on the pull request that adds the axis and point to the commands. Coordinate systems wait for [#31372, Coordinate System](https://github.com/tangency-labs/solidcraft/pull/31372).

What to expect:

- The view marks the picked line or point while the window is open. The part does not move, and nothing goes on the Timeline or into the design.
- The pick belongs to the placement you clicked. It follows that placement when it is moved or turned, and the edge when the part changes size.
- If an edit takes the picked edge away, the row says "The picked geometry is no longer there: pick it again" and shows no value. A curved edge without an axis gives its reason, also without a value. The window never goes back to the center of mass on its own.
- Bodies without a known inertia are named and leave no value, as today.
- Escape ends the picking and keeps the window. The ✕ on the pick goes back to the center of mass, and so does opening the window again. While the window stays open, the pick stays, so you can click through several parts and compare them about the same shaft.

Picking uses the same selection field and the same picks in the view as every other tool. A flat face is not offered, as it has no axis. Texts are in the eight languages the interface needs.

Changes a default: no

## Validation

Run on 2cc83baedc.

The block of the issue: 40 × 20 × 10 mm, one corner at the origin, default material, 10.32 g.

| Picked in the window | Expected | Shown |
|---|---|---|
| bottom edge along X, clicked in the view | 1720 g·mm², radius √(500/3) = 12.91 mm | the same |
| a construction axis along the diagonal of the bottom face | 894.4 g·mm², radius 9.309 mm | the same |
| the origin's Z axis | 1720 + 10.32 · (20² + 10²) = 6880 g·mm² | the same |
| corner at 40, 20, 10 | tensor about it, first value 1720 g·mm² | the same |
| an edge along Y of the second placement, 80 mm from the center of mass of the first and 5 mm below it | 1462 + 10.32 · (80² + 5²) = 67,768 g·mm² | the same |
| that placement moved on by 100 mm | 1462 + 10.32 · (180² + 5²) = 336,088 g·mm² | the same |

- `cargo test -p solidcraft-ui-egui --lib -- inertia_about_row design_properties::`: 31 passed. Eight are new. They open the real window; the bottom edge is clicked in the view, the other picks go through the same field:
  - the dropdown, a click on the edge in the view, the values, the marked line, the ✕, and Escape, which ends the picking and leaves the window open;
  - an axis and a vertex, each with its values and texts;
  - the pick follows its placement when it is moved and when the part changes size, and reports that it is gone when that placement is deleted;
  - an edge taken away by a fillet and an edge without an axis show the reason and no value, and undo brings the value back;
  - a round face is taken, a flat one is not;
  - a body with unknown inertia is named and leaves no value;
  - opening the window again starts with the center of mass, and picking does not start while a tool is open.
- `cargo test -p solidcraft-ui-egui --lib -- escape _esc_ i18n selection:: tool_definitions dialog_descriptor every_construct_command`: 316 passed. They cover the shared Escape handling, which has one more case, and the sweep that looks for English left in the other languages.
- `cargo test -p solidcraft-ui-egui --lib -- plugin_menu view_confirm context_menu`: 286 passed.
- `cargo xtask lists`, `ui-containers`, `app-geometry`, `layers`, `mesh-decisions` and `skills`: no findings.

The app crates were built without optimisation to fit the machine's memory; that changes speed, not results.

Not run here: clippy, the wasm build, `cargo xtask i18n` and the full test suites. CI runs them.

Test change: as in the pull request below this one, `tests/units/length_fields.txt` is the generated list of point and length fields, and `about` has longer paths there now. No expected value changed.

## Screenshots of the behavior (when observable)

To be added: the row at **Center of mass**, the picking, an edge's values with the marked line, the reason for a deleted edge, at 1280×720 and in a small window.

## Integration status

On top of `claude/inertia-about-axis` at 3e9317238b, which has to go in first. Built on upstream `main` at 0b976da3bc. A trial merge with `main` at df6894798a had no conflicts. No open pull request does the same (checked on 25 December 2026). Create Point and Create Axes for the same window ([#36623](https://github.com/tangency-labs/solidcraft/issues/36623)) are being worked on separately; this row lives in its own file, `inertia_about_row.rs`, to keep the two apart.
