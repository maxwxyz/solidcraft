<!-- Branch: claude/scale-parts-together -->
<!-- Title: Scale several parts at once as one, where they are shown -->

## Change

Scale can take bodies of several parts at once, about the design's origin, about the common centre of the bodies or about a typed point. The point was then read in each part's own coordinates, so with a part that had been moved every body was scaled about another place, and the parts moved apart or into each other. No message said so.

Now the bodies are scaled as one, where their parts are placed: one point for all of them, and each keeps its place to the others.

- **Origin**, also with no point given: the design's origin.
- **Centre**: the centre of the box round all the bodies as they are shown. With one factor for every direction the box is along the design's axes, so the centre is the same whichever body is selected first. With a factor per axis it is along the axes of the first body's part, as those factors are.
- **A typed point** (`origin`): the place as it is shown, in the design's coordinates. Before, it was that place only for the first body named. It is saved in the coordinates of that body's part and moves with it.

One body alone and bodies of one part give what they gave before.

A Scale that is given other bodies later, by an edit, is as a new one made of them: about the design's origin when no point is given and the bodies are of several parts. A Scale pasted without its bodies stays about the point it was about; pasted with them, the point goes with the copies.

Designs saved earlier keep their result. A new Scale saves `placed`, the mark #40476 and #40626 save with a picked point, now also for the bodies' centre and for a point given by numbers; without it a Scale is read as before, also when it is edited without choosing another point or other bodies (`crates/doc/src/format/pending/scale-parts-together.rs`).

Fixes #40872. Builds on #40626, which builds on #40476, #39692 and #39683.

Changes a default: no

## Validation

Head `f3c4de6e68`. The table was measured on `ce0b6d9ed6`; the parts in it are not turned, so the later changes do not touch it.

A plate of 40 x 30 x 10 mm at the origin and a post of 10 x 10 x 20 mm in another part, its corner made at (60, 0, 0) and the part moved by 100 mm along X, so that it is shown from x = 160 to 170. Both are scaled by 2 with one `solid.scale`. A scale by 2 about `b` puts a point `p` at `2p - b`. Along X, measured by command with the nightly `0.72.0-nightly.20261225.242.1` (`main` at `26dd4cd048`) and with the app of this branch:

| About | Expected: plate | Expected: post | Before (nightly): plate, post | After |
|---|---|---|---|---|
| no point given, or `origin: [0, 0, 0]` | 0 to 80 | 320 to 340 | 0 to 80, 220 to 240 | as expected |
| `about: "centre"`, the common centre at x = 85 | -85 to -5 | 235 to 255 | -35 to 45, 185 to 205 | as expected |
| `origin: [160, 0, 0]` | -160 to -80 | 160 to 180 | -160 to -80, 60 to 80 | as expected |

With the post named first, the nightly gives other values for the typed points (plate at 100 to 180 and at -60 to 20); on this branch they are the same as in the table.

The other axes and the volumes (96000 mm³ and 16000 mm³) are as expected too.

On `f3c4de6e68`, with a 32 MB thread stack:

- The engine's tests filtered to `scale`, `schema::tests`, `references_match`, `construct`, `perforat`, `timeline_edit`, `redefine`, `replace_face`, `cmd::face`, `clipboard`, `component_transfer`, `component_clone`, `hole` and `frames::`: 1549 passed, 0 failed.
- The app crate's tests filtered to `scale`, `only_scale`, `fields_of_one_purpose`, `round_pick_tests`, `snap_wake`, `clipboard`, `replace_face`, `dialogs_move` and `dialogs_align`: 376 passed, 0 failed.
- The `doc` crate's tests filtered to `scale`, `placement_reuse`, `construct`, `pending`, `cost_tests` and `clipboard`: 424 passed, 0 failed.
- Clippy with warnings as errors for the `doc` and the `engine` crate, all targets: clean.
- `cargo fmt --all -- --check`, `git diff --check`, the check of the pending format notes and `cargo xtask lists`, `layers`, `app-geometry` and `mesh-decisions`: clean.
- The four tests of the last commit against the code before it (`ca22575543`): all four fail.

Not run: the whole test suite, and Clippy for the other crates; CI does that.

New, in `crates/engine/src/frames_tests.rs`:

- The rows of the table with either body named first and with the root and the post's part active, undo and redo, saving and opening, and the post's part moved by 30 mm more after the Scale.
- A copy of both bodies and their Scale, pasted 500 mm further, is the original 500 mm further.
- Bodies of two parts, one of them turned by 45 degrees, have one centre whichever is named first, also after both parts are turned together, and so do two bodies of one part when one of them is kept turned in it.
- A Scale pasted without its bodies, or with one of the two, stays about the design's origin.
- A Scale of one body that is edited or redefined to bodies of two parts is about the origin a new one is about; a point given with the bodies counts.
- One body alone gives the values of 0.72.0, written into the test. Two bodies of one part, moved and turned, come out the same to the last bit with `placed` and without it.
- A design saved by 0.72.0 with the three cases (`scale-of-bodies-of-two-parts-0.72.0.sc`) opens with its bodies where they were, computes to the same again, and keeps them when a Scale is edited with the same point and bodies. With another point it is scaled as one.

And in `crates/ui-egui/src/dialogs_all_tests.rs`: the window's preview of such a Scale is what OK makes, about the centre and about the design's origin, and applying it again after opening it changes nothing.

Test change: none of the existing expectations changes.

Release 0.72.0 opens a design saved with this change with a warning, builds the Scale as it always did, says that the bodies came out differently and keeps them as they were saved. Its `solidcraft-cli run --in` gives the same warning and takes the bodies it built (post at 185 to 205 instead of 235 to 255 about the centre).

What stays as it is:

- An older Scale over several parts opened in the window keeps its old reading until its point or its bodies are changed.
- A typed `origin` moves with the part of the first body named. The design's origin does not depend on the order, and neither does the common centre with one factor for every direction.
- A corner picked on the second placement of a part is still read on the first one, as noted in #40626.

## Screenshots of the behavior (when observable)

The plate and the post, both selected, Scale factor 2 and no Base point, which means about their common centre. Same model and same view in all pictures.

The two bodies before the Scale, 120 mm between them:

![The two bodies](images/scale-parts-start.png)

Before (nightly `0.72.0-nightly.20261225.242.1`, built from `main`): each body grows about a point of its own part, and the gap grows from 120 to 140 mm only.

![Before](images/scale-parts-before.png)

After: both grow about their common centre, and the gap is 240 mm.

![After](images/scale-parts-after.png)

The preview, before OK, shows the same:

![Preview](images/scale-parts-preview.png)

## Integration status

Starts at #40626, has that PR merged in up to its head `7ebbda3346`, and `main` up to `a72450a30b`. That merge had two conflicts: `main` made the centre of a Scale's bodies a function that a Move uses too, so the box in the first body's frame is now a second function beside it, and in the paste of timeline features both changes stay.

Checked for text conflicts on `ce0b6d9ed6`: none with #40221 at `95d0a75984`, #40475 at `3f0744c760` or #40482 at `a727b92058`. The others:

- #39431 at `7c9caf9249` in `features_more.rs`, #40468 at `55f533c9c0` in `eval.rs`, and #40135 at `9f27e673b8` in `dialogs.rs`: the conflicts #40626 and #40476 have with them, none is new here.
- #40141 at `22ff61326b` in `crates/engine/src/tests/tube_under_a_fillet.rs`, and #39755 at `2bd040c5a9`: conflicts these PRs have with `main` itself, for #39755 also the ones it has with #40476.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx7NSJLfeic7SzgnRyX
