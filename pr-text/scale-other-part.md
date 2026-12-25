<!-- Branch: claude/scale-other-part -->
<!-- Title: Scale and Replace Face use a corner or face of another part where it is shown -->

## Change

Scale makes a body larger or smaller about a base point, the one place that stays where it is. Replace Face moves a face of a body onto another face. Both can take their reference from a body of another part, for example a corner of a post for scaling a plate.

When one of the two parts had been moved or turned, both used the wrong place, without a message. The field showed the corner at x = 160, and the plate was scaled about x = 60, where the corner would be if the post had never been moved. Replace Face took the plate's end to x = 60 in the same way.

Now both use the reference where it is shown:

- **Scale** is about the picked corner, flat or round face, round edge, middle of an edge or sketch point, and stays about it when either part is moved later.
- **Replace Face** takes the face onto the picked face's plane as it stands when the command runs. The target is saved as a fixed plane, as before, so it does not follow a later move of the target's part.

The cause was the same: the saved reference has the coordinates of its own part, and it was used as if they were those of the changed body's part.

Designs saved earlier keep their result. Scale saves `placed` with the reference, the value #40476 adds for construction points and the middle of an edge; a Scale without it is read as before, also when it is edited without picking another point (`crates/doc/src/format/pending/scale-about-other-part.rs`). Replace Face saves nothing new, as the plane it saves is now in the right coordinates.

Fixes #40625. Builds on #40476, which builds on #39692 and #39683.

Changes a default: no

## Validation

Head `7ebbda3346`. The table and the pictures are from `535db4fbf9`. After it, `9849451363` changes the text of two format notes, and the last two commits change how Replace Face finds the frame of its faces and of its target; the other commands look a pick up as on `main` again. Scale is untouched by them.

A plate of 40 x 30 x 10 mm at the origin and a post in another part, its corner made at (60, 0, 0) and the part moved by 100 mm along X. A scale by 2 about `b` puts a point `p` at `2p - b`, so the plate's lowest corner lands on `-b`. Measured in the app by command, with the same script on the nightly `0.72.0-nightly.20261225.242.1` (`main` at `26dd4cd048`) and on this branch:

| Reference | Stands at | Expected (x, y, z) | Before (nightly) | After |
|---|---|---|---|---|
| Scale, corner of the post | (160, 0, 0) | -160 to -80, 0 to 60, 0 to 20 | x -60 to 20 | as expected |
| Scale, top face of the post, its centre | (165, 5, 20) | -165 to -85, -5 to 55, -20 to 0 | x -65 to 15 | as expected |
| Scale, corner, the post's part turned by 90° about Z, then moved | (100, 60, 0) | -100 to -20, -60 to 0, 0 to 20 | -60 to 20, 0 to 60, 0 to 20 | as expected |
| Scale, round edge or round face of a pin in the post's part | (180, 5, 20) | -180 to -100, -5 to 55, -20 to 0 | x -80 to 0 | as expected |
| Scale, sketch point in the post's part | (190, 5, 0) | -190 to -110, -5 to 55, 0 to 20 | x -90 to -10 | as expected |
| Scale, corner, plate moved by 10 mm and the post not | (60, 0, 0) | -40 to 40, 0 to 60, 0 to 20 | x -50 to 30 | as expected |
| Replace Face, the plate's end onto the post's side | x = 160 | 0 to 160, 0 to 30, 0 to 10 | x 0 to 60 | as expected |

The volumes are 96000 mm³ for every Scale, and 48000 mm³ for Replace Face (18000 mm³ before).

On the head, the engine's tests filtered to `frames::`, `hole`, `replace_face` and `cmd::face`: 1002 passed, 0 failed.

On `535db4fbf9`:

- The engine's tests filtered to `scale`, `schema::tests`, `references_match`, `construct`, `frames::`, `perforat`, `timeline_edit`, `redefine`, `replace_face` and `cmd::face`: 646 passed, 0 failed.
- The app crate's tests filtered to `scale`, `only_scale`, `fields_of_one_purpose`, `round_pick_tests`, `snap_wake`, `clipboard`, `replace_face`, `dialogs_move` and `dialogs_align`: 356 passed, 0 failed. Both ran with a 32 MB thread stack.
- With the sources of `03532a00e9`, before this change, the five new tests fail. The one with the design saved by 0.72.0 passes there up to the edit that gives the Scale another corner, so the old result is the same with both.

On the head: `cargo fmt --all -- --check`, `git diff --check`, `scripts/test-format-pending.sh` and `cargo xtask lists`, `assets`, `layers`, `app-geometry` and `mesh-decisions`: clean.

Not run: the whole test suite, Clippy, the tests of the `doc` crate and the other tests; CI does that.

New, in `crates/engine/src/frames_tests.rs`:

- The first three rows of the table, undo and redo, saving and opening, the scaled part moved after, and the post moved again, also after opening.
- Every kind of reference with the plate or the post moved or turned, or both, and with the root, the plate's part and the post's part active: 84 cases.
- A design saved by 0.72.0 (`scale-about-a-moved-part-0.72.0.sc`) opens with its plate at x -60 to 20, computes to the same again and keeps it when its Scale is edited with the same corner; with another corner it is about where that is shown.
- Replace Face onto the post's side, moved, turned, with the plate moved, with the face given by its name, and with the plate named as the body.
- The right one of two parts whose bodies are made alike, for both tools.
- Replace Face with the face given by its name and its part placed twice: the first placement goes to x = 160. With `535db4fbf9` it was refused, measured from the other placement.
- Replace Face with a face given as `{"point": …, "at": …}` where `at` lies on a third part made alike: the target is still the one picked, at x = 60. With `535db4fbf9` the end went to the third part's, at x = 160.

Release 0.72.0 opens a design saved with this change with a warning, builds the Scale as it always did, notices the other place and keeps the plate as it was saved (x -160 to -80).

Test change: `bodies_of_two_parts_scaled_about_a_point_are_scaled_where_they_stand`, which is new in #40476, has a corner as another base point. No existing expectation changes.

## Screenshots of the behavior (when observable)

A plate of 40 x 30 x 10 mm with its corner at the origin, and a post in a part that was moved by 100 mm along X. Same model and same view in all pictures.

Scale with a factor of 2, and a click on the upper corner of the post at (160, 0, 20) for the Base point. The field says 160 in both.

Before (nightly `0.72.0-nightly.20261225.242.1`, built from `main`): the plate is scaled about x = 60, from -60 to 20.

![Scale before](images/scale-other-part-before.png)

After: it is scaled about the corner, from -160 to -80.

![Scale after](images/scale-other-part-after.png)

Replace Face, the plate's end onto the near side of the post at x = 160.

Before: the end goes to x = 60.

![Replace Face before](images/replace-face-other-part-before.png)

After: it goes to x = 160.

![Replace Face after](images/replace-face-other-part-after.png)

## Integration status

Starts at `03532a00e9` and has #40476 merged in up to its head `f4d78dbf08`. Checked for text conflicts on `7ebbda3346`: none with `main` at `a72450a30b`, with #40141 at `22ff61326b`, with #40221 at `95d0a75984`, with #40475 at `3f0744c760` or with #40482 at `a727b92058`. These PRs change the same lines, and both sides stay:

- #39431 at `7c9caf9249`, in `replace_face` (`crates/engine/src/cmd/features_more.rs`): its `target_face_normal` finds the target's normal, and the plane is then taken into the replaced faces' part as here.
- #40468 at `55f533c9c0`, where Scale finds its base point (`crates/doc/src/eval.rs`): its check `placed_by_what_is_there` goes before that. #40476 has the same conflict.
- #40135 at `9f27e673b8` and #39755 at `2bd040c5a9`, in `crates/ui-egui/src/dialogs.rs` (#39755 also in `dialogs_auto.rs`), through #40476.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
