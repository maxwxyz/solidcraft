<!-- Branch: codex/move-point-browser-picks -->
<!-- Title: Move/Copy: From, To and Point take a component or a joint origin clicked in the Browser -->

## Change

Move/Copy has a move type Point to Point: what is selected moves from one point (From) to another (To). Components and named joint origins each have an origin, but the only way to use one as a point was to show it and hit it in the view. A click on its row in the Browser did not go into From or To. It changed the selection behind the window instead.

Now a click on a component or on a named joint origin in the Browser is a pick for the active From or To field. It stands for the origin of that component or joint origin, where the design shows it.

- The Selection field of the window keeps what it holds.
- Several rows picked into To make one copy at each, as several points in the view do. A second click on a row takes it out again.
- The Point field of Point to Position takes the same rows. It needed no code of its own.
- The origin of the component that is being moved goes with the move already made in the same window.
- Rotate, Free Move and Translate are unchanged.

The conversion from a row to its origin is the one Align already uses for its Match frames fields (`pick_frame`).

Builds on #40141, which builds on #39692 and #39683. Part of #39314.

Changes a default: no

## Validation

Commit `fab566f5c9`:

- `cargo fmt --all -- --check` and `git diff --check`: clean.
- The app crate's tests filtered to `dialogs_move` and `fields_of_one_purpose`: 173 passed, 0 failed. This includes the two new tests and the table test. The test program was built without optimisation (`opt-level=0`).
- New: `browser_rows_of_components_and_joint_origins_are_points_of_a_move` clicks the Browser rows for From, To and Point, runs the commands of OK and compares where the parts stand with values worked out by hand. It also checks that the selection stays as it was and that two To rows make two copies. `a_moved_components_row_goes_with_the_move_made_so_far` covers a second move in the same window.

Commit `4da212f7ef`, which differs from the head only in one of those tests: the same clicks in the running app, see the pictures.

Not run: the whole test suite, Clippy, the browser build and the other `cargo xtask` checks; CI does that.

## Screenshots of the behavior (when observable)

The same design, with a joint origin named Seat in the middle of Plate's top face. Clip is selected and Move/Copy is open with Point to Point. `Clip:1` is clicked in the Browser for From, `Seat` for To.

Before: From and To stay empty. The click on Seat selects it behind the window, as the marked row shows, and Done stays off. Release 0.72.0 could not be downloaded where this was tested, so the picture is from a build whose Move/Copy code is that of `22ff61326b`, the commit this branch starts at.

![Before](images/move-before.png)

After: Selection still holds Clip, From shows `Clip:1` and To holds Seat. The preview shows Clip with its origin on Seat, and its old place in red.

![After](images/move-after.png)

## Integration status

Starts at `22ff61326b`, the head of #40141. Checked for text conflicts on `fab566f5c9`:

- None with `main` at `47d91ba1d8`, #37748 at `310324f5b9`, #39559 at `03ead275ff` and #40139 at `6a704ee69b`.
- #37751 at `3921909c3f` and #40162 at `05cec61328`: one condition in `crates/ui-egui/src/dialogs.rs`, where each adds a line of its own next to `!inp.is_move_point()`. Keep all of them.
- #40162 also in `sel_point` in `crates/ui-egui/src/dialogs_move.rs`: keep the new case for components and joint origins, and use #40162's `goes_along` there in place of the check of its own.
- #40221 at `95d0a75984`: `dialogs_all_tests.rs` and `selection.rs`, the same two files that already conflict between #40221 and #40141.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx4aQo5wbvMCJvRe5kK
