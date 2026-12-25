<!-- Branch: codex/scale-construction-point -->
<!-- Title: Scale takes a construction point or the middle of an edge as its base point -->

## Change

Scale makes a body larger or smaller about a base point, the one place that stays where it is. The Base point field took a corner, a face, a sketch point or the origin. A click on a construction point did nothing there, though a construction point is often made for exactly this, and neither did a click on the middle of an edge.

Now the field takes both, besides everything it took before:

- **A construction point.** The Scale saves the point itself, not where it was, so it follows when the point moves, also after saving and opening the design.
- **The middle of a straight edge.** It is saved as the middle of that edge and follows the edge.
- **A round edge** is saved as that edge, for its centre. Before, the click sent the place of the centre as if it were a corner.

A click on a face still takes the face.

The construction point or the edge can belong to another part. The Scale is then about the point where it is shown, and stays about it when either part is moved. For this the Scale saves one new value, `placed` (`crates/doc/src/format/pending/scale-about-placed-point.rs`). A design saved earlier does not have it and keeps its result, also when its Scale is edited without picking another point.

Not changed here: a corner or a face of another part that is placed apart is still read as if it were on the scaled part, so the Scale is about the wrong place. That was so before this change.

Commands can name the middle of an edge as `{"edge": [x, y, z], "snap": "middle"}` wherever they take a reference to the model.

Part of #39319. Builds on #39692, which builds on #39683.

Changes a default: no

## Validation

Commit `549c692fb5`. Formatting of the changed files, `git diff --check` and `scripts/test-format-pending.sh` are clean. **Not compiled and not tested yet**: the first build is still running. The results go here once they are in.

New or extended tests, in `dialogs_all_tests.rs`, `frames_tests.rs` and `schema/tests.rs`: Scale takes and follows a construction point, the middle of an edge and a round edge; a face stays a pick of its own; a construction point of another part is used where it is shown, also after either part moves and after saving and opening; and an older Scale keeps its result.

## Screenshots of the behavior (when observable)

A 40 x 30 x 20 mm box and a construction point named Pin, 15 mm to the left of its front corner. Scale with a factor of 0.5, and a click on Pin for the Base point. The ring marks the click.

Before (release 0.72.0): the click is ignored, and the box shrinks about its own centre.

![Before](images/scale-point-before.png)

After: Pin is the base point, and the box shrinks towards it.

(The picture follows once the build is done: `images/scale-point-after.png`.)

## Integration status

Starts at `6572c42758`, the head of #39692. Checked for text conflicts on `549c692fb5`: none with `main` at `47d91ba1d8`, with #40141 at `22ff61326b` or with #40221 at `95d0a75984`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
