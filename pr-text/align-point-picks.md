<!-- Branch: codex/align-point-picks -->
<!-- Title: Align: From and To take construction points, and for components sketch points too -->

## Change

Align puts a body or a component against another one. You pick a place to move from (From) and a place to move to (To). Those two fields left out some points of the model: a construction point could not be picked at all, and with components a sketch point could not be picked either. The only way was to switch on Match frames, or to model a vertex at that place.

Now both fields take every kind of point:

| | Before | Now |
|---|---|---|
| Bodies | vertices, sketch points and circles, snap points, the origin | also construction points |
| Components | vertices, snap points, the origin | also sketch points and construction points |

- A point of a component that is moved or turned counts where the view shows it.
- Bodies follow a construction point of their own component when it moves later, as they already follow a sketch point. Like a sketch point, it has a direction: the Z of its component. A picked face therefore turns to it.
- A point of another component, or of a component placed more than once, counts as a fixed place. For bodies such a sketch point was refused before.
- With no component picked, a From point moves the component it belongs to, as a From face does. A To point on that same component is refused with the existing message.
- In the Assemble tab the two fields still take no snap points, so a click on a face takes the face.

The command `solid.align` takes a construction point of the bodies' own component as `{"construct_point": "name or id"}` in `from_frame` and `to_frame`. A design stores that reference in the Align feature. Older designs open unchanged.

Builds on #40141, which builds on #39692 and #39683. Part of #39319.

Changes a default: no

Test change: only the comment on the exception list of `fields_of_one_purpose_take_the_same_picks`. It named the missing sketch points as a reason, which no longer holds. The list and the checks stay the same.

## Validation

Commit `3617ae7c78` (head):

- `cargo fmt --all -- --check` and `git diff --check`: clean.
- The engine crate's tests filtered to `features_more::tests::align`: 32 passed, 0 failed, including the new `align_follows_a_construction_point`.
- The app: the clicks in the pictures, and `solid.align` with an unknown point, an empty name, a number and the name of a sketch. Each is refused with a message, and the parts stay where they are.

Commit `d95c948399`, which differs from the head only in one line of that engine test:

- The app crate's tests filtered to `dialogs_align`, `align_components` and `fields_of_one_purpose`: 32 passed, 0 failed. This includes the new `bodies_align_onto_a_point_where_its_placed_part_shows_it` and `components_align_by_sketch_and_construction_points` and the table test.
- The app crate's tests filtered to `round_pick`, `selection`, `preselect`, `joint_origin` and `dialogs_move`: 536 passed, 0 failed.
- Integration tests filtered to `align`: 32 passed in the engine crate, including the schema tests of `solid.align`; 23 passed and 4 ignored in the app crate (they write pictures).
- `scripts/test-format-pending.sh`: ok.

The test programs were built without optimisation (`opt-level=0`).

Not run: the whole test suites, Clippy, the browser build and the other `cargo xtask` checks; CI does that.

## Screenshots of the behavior (when observable)

A design with two components, Plate and Clip. Plate has a construction point above it (orange), Clip a sketch point beside it (blue). Clip is selected and Align is opened. The sketch point is clicked for From, the construction point for To.

Before: neither click is taken. From and To stay empty and OK is off. Release 0.72.0 could not be downloaded where this was tested, so the picture is from a build whose Align code is that of `22ff61326b`, the commit this branch starts at.

![Before](images/align-before.png)

After: From holds the sketch point and To the construction point. The preview shows Clip with its sketch point on the construction point. The orange box at the corner of Plate is in both pictures; this change does not touch it.

![After](images/align-after.png)

## Integration status

Starts at `22ff61326b`, the head of #40141. Checked for text conflicts on `3617ae7c78`:

- None with `main` at `47d91ba1d8`, #37748 at `310324f5b9`, #39559 at `03ead275ff`, #37751 at `3921909c3f` and #40139 at `6a704ee69b`.
- #40162 at `05cec61328`: the comment above the exception list in `crates/ui-egui/src/dialogs_all_tests.rs`. Take #40162's list and drop "no sketch point for components" from its comment.
- #40221 at `95d0a75984`: `dialogs_all_tests.rs` and `selection.rs`, the same two files that already conflict between #40221 and #40141.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx4aQo5wbvMCJvRe5kK
