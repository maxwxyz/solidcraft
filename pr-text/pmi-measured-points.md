## Change

A tolerance on the model says how flat a face must be, or how closely it must keep an angle to another face. After a part is made, someone measures points on that face and has to tell whether they are good enough. SolidCraft could show how far scanned points are from a face, but not whether they meet the tolerance.

The new command `annotation.zone.check` answers that for flatness, parallelism, perpendicularity and angularity of a flat face, the tolerances `annotation.zone` already describes. It takes the tolerance's frame, the measured points in mm in the design's frame and, if wanted, which placement of the part they were measured on and how far off a point can be. It only reads the design. It has no window of its own yet: scripts, the command line and agents call it.

The reply has:

- **The width the points need**: the least distance between two parallel planes with every point between them. The planes turn only as far as the datums leave them free: any way for flatness, about the datum's normal for perpendicularity or angularity to one datum, not at all once the datums hold the direction. A best-fit plane can give a larger width, so it isn't used. The width comes with a proof: no pair of planes that may face as asked is closer together.
- **The verdict**: `fits`, `does_not_fit` or `undecided`. The limit itself fits. Nothing is added to the tolerance, however small it is.
- **The worst points**, up to ten, with their place in the list and how far they are from the middle, positive out of the material.
- **The coverage**: which parts of the face have a point, and a place to measure in each part that has none. The box around the face is cut into 3 by 3 parts, and those the face reaches by more than a hundredth of a part count. A part counts as empty only when the exact distance between the face and the part shows it.

It says `undecided`, with the reason, rather than guess: fewer than 4 points or all on one line, a part of the face without a point, a point farther than 1 mm and ten times the tolerance from the face, points in too narrow a strip, a face or datum that is lost, a tolerance `annotation.zone` doesn't describe, an uncertainty that covers the limit, or coordinates with too few digits for the tolerance.

The points have to be aligned to the part's datums already. Not in this step: reading point files, aligning points, profile, size, roundness and run-out, and a window.

The width is worked out in `cad-geom` (`least_width`), next to the other open geometry. A few points are chosen and their least width is found over every way the planes may face, which bounds the answer from below. All points together, facing that way, bound it from above. The points that stick out farthest join the few until the two bounds meet. If they don't within 48 points, the reply gives both, and the verdict is `undecided` only when the tolerance lies between them. The lines between the few points are compared on whole numbers, so nearly parallel ones give their exact direction, and the width comes with what rounding can add to it.

This also contains two corrections from the review of #39513: `annotation.zone` gives no zone on a face its name doesn't find by exact history, or on a face of another component's body, and `annotation.zone.check` says the same for both.

Part of #36630.

Changes a default: no

## Validation

Expected widths are worked out by hand. An 80 × 40 mm face has one corner 0.08 mm up:

| Check | Expected | Measured |
|---|---|---|
| Parallelism to the bottom | 0.08 mm | 0.08 mm |
| Flatness | 0.04 mm / √(1 + 0.0005² + 0.001²) = 0.039999975 mm | 0.039999975 mm |

The two diagonals of the four corners pass each other 0.04 mm apart, and the planes along both lean by 0.04 mm along each side, which gives the root. The same holds for a face twisted between those corners, which is measured in every part.

Other expected widths the tests hold: a front that leans by 0.06 mm and is turned by 0.1 mm needs nothing for flatness, 0.06 mm (less than one part in a million under that, for the turn) for perpendicularity to the bottom alone, and 0.16 mm once the left side holds the turn too. A 45° slope and a chamfer keep their angle to the datum. The same points on a turned and moved copy give the same width, and are told to be off the face when they are checked on the other copy. 20,000 random directions for each of four random sets of points find no narrower zone. A 90 × 90 face whose opening leaves a tongue of 1 × 1 mm in the middle part asks for a point there. At a tolerance of 1e-9 mm, a width of 1.5e-9 mm doesn't fit. On a plate 100 m long that can't be told for a zone that may lean, and the verdict is `undecided`.

Run at d48408a509, with main at 76e0448e7f, on Linux:

- `cargo test -p solidcraft-engine --lib` with the filters `hostile_params_never_panic drawing_gdt schema contract command_ registry read_only undo_ params_ annotation`: 888 passed.
- `cargo test -p solidcraft-doc --lib` with the filters `dimension annotation measured flat`: 143 passed.
- `cargo test -p cad-geom`: 743 passed, 2 ignored as before.
- `cargo clippy -p solidcraft-doc -p solidcraft-engine --lib --tests -- -D warnings` and `cargo clippy -p cad-geom --all-targets -- -D warnings`: clean.
- `cargo fmt --all -- --check` in both workspaces: clean.
- `cargo xtask` `layers`, `app-geometry`, `mesh-decisions`, `lists`, `skills`, `assets` and `ui-containers`: pass.

16,000 random sets of points made to be hard (nearly flat, nearly in one line, far from the origin) were compared with exact arithmetic: no bound was wrong, and the largest error was 0.13 of the rounding the search allows for.

Faults put in on purpose are caught: always leaving the turn free, counting the uncertainty once instead of twice, a wider limit for points off the face, measuring on the wrong placement, trying only the middle of each part of the face, stopping the search at its first guess, and leaving out some of the turns it tries.

100,000 points on the box's front took 1.8 s on 4 cores, measured at 09e92586c4 with a temporary test in the test build. The search itself takes at most 48 chosen points whatever the input, and a stopped command ends with no answer.

## Screenshots of the behavior (when observable)

Nothing in the window changes. This is what the command line gives for the face above with 25 points and a tolerance of 0.05 mm (`solidcraft-cli run`, some fields left out):

```text
flatness 0.05          verdict fits          width_mm 0.03999997500002259   coverage 9 of 9
parallelism 0.05 to A  verdict does_not_fit  width_mm 0.0799999999999983    coverage 9 of 9
```

With the four corners alone, both are `undecided`, `missing_sector`: "no point in 5 of the 9 parts of the face, and it may be off there". The widths are the same.

## Integration status

#39513 (`annotation.zone`) has landed. This is on top of main at 76e0448e7f, with 0225752526, the two corrections to it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
