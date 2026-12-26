> **Please review this only after [the kernel change that makes these rounds, tangency-labs/scx#620](https://github.com/tangency-labs/scx/pull/620) has merged** (its issue: [tangency-labs/scx#610](https://github.com/tangency-labs/scx/issues/610)). This pull request prepares SolidCraft for it. The shape itself is made by that kernel, not here. Until it is part of SolidCraft, Fillet explains that it can't make this round yet.

Part of #36419 ([Fillet: blend two faces of a solid across an intervening face](https://github.com/tangency-labs/solidcraft/issues/36419))

Builds on #36441 ([Fillet: round two faces separated by a straight chamfer](https://github.com/tangency-labs/solidcraft/pull/36441)), which has merged

## Change

**Between faces** in Fillet makes a round between two faces you pick. So far the two faces have to share an edge, or have one straight chamfer between them. The walls of two bosses standing side by side on a plate have neither. A round between them has to fill the gap.

With this change Fillet takes such a pair, remembers both faces in the design and hands them to the geometry kernel with the radius. No kernel in SolidCraft makes this round today, so this pull request alone gives nobody a new shape. Until a kernel does:

- The Fillet window and the command say that this version can't make the round. The window also says what to pick instead. Nothing is added to the timeline and the design stays as it is.
- A design saved with such a fillet still opens. The fillet shows the error and everything else is there. The fillet is made again once the build has a kernel for it.

What a kernel finds ready:

- **One new kernel call**, `fillet_between_faces`: the body, the faces of one side, the faces of the other side, the radius and an optional point. Each side is a list, so several faces per side can follow later without changing the call. For now the command fills in one face per side.
- **An optional point.** Two bosses can have a round in front and one behind. Without a point the radius applies to both. A point near one of them asks for that one alone. It is `near` in the command and **Near point** in the window. The window offers it only when the two faces share no edge and the build has a kernel to ask, so today's builds don't show it.
- **The kernel's own refusals**, such as the smallest radius that works, reach the user word for word.
- **Names.** A new face is named after the two faces it runs between, so later features keep finding it.

Two faces that share an edge or have a straight chamfer between them work as before and are checked first. Parallel faces that face away from each other, such as the opposite walls of a box, are still refused with the reason, and no kernel is asked.

**What to expect from the first kernel step.** It rounds only between straight round bosses with parallel axes. Tapered bosses are not part of it and stay refused.

**Not part of this change:** the shape of the round, connecting the new kernel to SolidCraft, several faces per side, two different radii, radii that change along the round, and patterns or mirrors of such a fillet.

Changes a default: no

## Validation

All of this ran on af7732a63d, which has `main` at ab8797ba40 merged in.

The tests use a small stand-in kernel that answers the new call with a flat web instead of a round. It shows that the faces, the radius and the point arrive and that the answer is kept. It says nothing about the shape of a real round.

| Check | Result |
|---|---|
| New: both faces, radius and point reach the kernel, and its result survives edit, undo, redo, save and open, and follows a wider boss | passed |
| New: without a kernel the command fails with the message, adds no feature and leaves the design unchanged | passed |
| New: a saved design opens without the kernel with an error on the fillet, keeps everything else, and builds the fillet again with the kernel | passed |
| New: the kernel's refusal comes through unchanged | passed |
| New: a shared edge and a straight chamfer never ask the kernel; opposite box walls, the same face twice, a radius of 0 or less, a broken point and options that don't fit are refused and change nothing | passed |
| New: the window sends both faces, shows the message, offers the point only when it is needed and keeps both faces and the point in Edit Feature | passed |
| `cargo test --lib`, `solidcraft-kernel` | 67 passed |
| `cargo test --lib`, `solidcraft-doc` | 3153 passed, 41 ignored |
| `cargo test --lib`, `solidcraft-engine`: Between faces | 16 passed |
| `cargo test --lib`, `solidcraft-engine`: every other test with "fillet" in its name | 367 passed, 1 ignored, 1 failed: `fillet_fit_taper_closes_to_a_point`, which `tests/KNOWN_FAILING_TESTS` on `main` already lists |
| `cargo test --lib`, `solidcraft-engine`: schemas, component frames, Edit Feature, hostile input | 814 passed |
| `cargo test --lib`, `solidcraft-ui-egui`: dialogs and fillets | 612 passed |
| `cargo test --lib facing`, `cad-geom` | 8 passed |
| `cargo clippy --all-targets -- -D warnings` on the seven changed crates | no warnings |
| `cargo fmt --all --check` | clean |
| `cargo check` for the browser build of kernel, document, engine and window | passes |
| `cargo check` of `solidcraft-kernel` without solidcore | passes |
| `cargo xtask` layers, app-geometry, mesh-decisions, maths-copies, raw-files, ui-containers, ui-modules, ui-text-ids, lists, icons, assets, skills, i18n, package-includes, licences | pass |

In the app, on the model below: Fillet at 10 mm reports the message, and the part measures 102411.50 mm³ before and after. Expected: 100 × 60 × 10 + 2 × π × 15² × 30 = 102411.50 mm³.

Not run here: the full engine and window test suites, the tests of `solidcraft-kernel-solidcore` (it only gains input checks for the new call), `cargo xtask ci` as a whole, and Windows and macOS.

## Screenshots of the behavior

Two bosses, 30 mm across and 30 mm high with their axes 40 mm apart, on a 100 × 60 × 10 mm plate. Steps: pick both boss walls, open Fillet, enter 10 mm, turn on **Between faces**.

"Before" is the app with the document, engine and window code of `main` at ab8797ba40. "After" is af7732a63d. The dialog is scrolled down to its message.

**1280 × 720, before:** the message only repeats the rule and offers to report a bug.

![Before at 1280 × 720: the two faces must share an edge or bound one straight chamfer on planar faces, with a Create Issue button](images/before-1280x720.png)

**1280 × 720, after:** the message says that this version can't make the round and what works instead. **Keep Edges** is gone, since there is no edge to keep.

![After at 1280 × 720: This version can't round between faces that share no edge yet](images/after-1280x720.png)

The steps before it, after the change. First both walls are picked, then **Between faces** is on. **Face limits** and **Turns** are hidden for such a pair because they don't apply:

![Both boss walls picked, Between faces off](images/after-1280x720-1-walls-picked.png)

![Between faces on, with Type, Continuity and Radius left](images/after-1280x720-2-between-faces.png)

**960 × 600, before and after:**

![Before at 960 × 600: the old message with a Create Issue button](images/before-960x600.png)

![After at 960 × 600: the new message fits the dialog](images/after-960x600.png)

![After at 960 × 600: the top of the dialog with Between faces on](images/after-960x600-2-between-faces.png)

There is no picture of a finished round, because no kernel in this build makes one.

## Integration status

- `main` at ab8797ba40 is merged into this branch as a merge commit. It contains [the fillet across a straight chamfer](https://github.com/tangency-labs/solidcraft/pull/36441), so this branch no longer builds on an open pull request.
- One conflict, in `crates/doc/src/history_names.rs`: both sides are kept. All tests of that crate pass after it.
- Nothing is taken from open pull requests that change Fillet.
- Waits for [tangency-labs/scx#620](https://github.com/tangency-labs/scx/pull/620). SolidCraft doesn't use that kernel yet, and this pull request adds no dependency on it.
