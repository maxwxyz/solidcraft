## Change

Inspect > Clearance (`inspect.clearance`) says how far apart two bodies are, so you can check that a pin doesn't touch the hole it sits in. For a pin in a countersink it gave a gap larger than the real one, up to more than twice as large, and gave it as exact. A pin that nearly touched looked safe. Now it gives the real gap, for a tapered and for a straight pin, whichever way the pin stands off centre.

Fixes #40930

Also fixes the case of #40936: a round post beside a cone's rim had the right gap on one side of the rim's start and a gap up to 0.066 mm too large on the other. That had another cause in the same search, see below.

Changes a default: no

What was wrong:

- The search moves a point back and forth between two features until it rests, for at most 400 rounds. Between a rim and a countersink of nearly its radius each round turns the points only a little way, so the rounds ran out first, and what they had left was given as exact.
- The point of a closed edge nearest a point was looked for on both sides of the closest of 33 places along it, but not past the edge's start. Where the closest place was the start itself, only one side was searched.

What happens now:

- Where the rounds run out, the gap is also looked for along the edge, or along the axis of a cylinder or a cone, or round the ring of a torus. It is a function of one parameter there, so each place where it is least is closed in on from both sides. This also covers a pin that leans in the countersink, where starting again from the rim's centre was up to 0.1 mm off in a trial.
- The search along a closed edge goes on past its start.
- A distance is no longer given as exact while two features may still come nearer. For planes, cylinders, cones, spheres and tori, that is where no search found their least. For a spline, it is where the gap was still closing by more than the bodies' tolerance. This changes only `exact`, not the distance.

The new maths (the least of a function along a range, and the balls a turned face is the outside of) is in `cad-geom`. The golden-section search there was in `rolling_circle.rs` and has only moved.

What is left: a spline face or edge gets no such search, so its gap can still be a little too large. It is still given as exact where the rounds had it closing by less than the bodies' tolerance.

## Validation

Everything below ran at 880e39a0f2, which has the same code as the head of this branch. The engine tests ran with the engine's other tests switched off in the working copy, to build within the memory there was.

- Engine tests with clearance, interference or contact in their path or name: 327 passed and 9 skipped (marked ignored) in `--lib`, 45 passed in `--test integration`. `a_hinge_gap_is_measured_on_the_trimmed_faces_at_every_angle` is one of them and is unchanged.
- `solidcraft-kernel-solidcore`: all 11 distance tests passed, and the 121 tests whose names are about distance, nearest points, contact or clearance. The existing ones for balls, rings, rods side by side and a shaft in a bore are unchanged.
- `cad-geom`: 633 passed, 1 skipped.
- Clippy with `-D warnings` for `cad-geom`, `solidcraft-kernel-solidcore` and `solidcraft-kernel-api` with their tests, and for the `solidcraft-engine` library. `cargo fmt --all -- --check` in both workspaces, `git diff --check`, and `cargo xtask layers`, `app-geometry`, `mesh-decisions` and `lists`.
- Not run: `cargo xtask ci`, the wasm build, and a timing against the version before.

No line of an existing test was changed.

New tests, with values worked out by hand:

- Every row of the first table below, with a tapered and a straight pin, each row to another side, and each again with both bodies turned by 37° and moved in space.
- A straight pin that leans by up to 2°, set out from the wall so that its gap is known, and a pin with a rounded rim.
- Every row of the second table at y and at -y, for a cone from 5 to 10 mm and one from 9.9 to 10 mm, and a post that touches the rim on either side.
- In the kernel: rods leaning in a countersink, cones with crossed axes, and rods crossed by a small angle.

## Screenshots of the behavior (when observable)

Only numbers change, so here they are as tables. "Before" is from the issues.

A pin with a 6 mm rim in a 90° countersink (#40930, before: 0.72.0). By hand the gap is (z - 6 - o) / √2, with the rim at height z and the pin's axis o to one side:

| Rim at z | Axis to one side by | By hand | Before, tapered pin | Now, tapered and straight pin |
|---|---|---|---|---|
| 6.02 mm | 0.01 mm | 0.007071 mm | **0.016075 mm** | 0.007071 mm |
| 6.02 mm | 0.015 mm | 0.003536 mm | **0.004577 mm** | 0.003536 mm |
| 6.1 mm | 0.09 mm | 0.007071 mm | **0.007384 mm** | 0.007071 mm |
| 6.1 mm | 0.05 mm | 0.035355 mm | **0.035925 mm** | 0.035355 mm |
| 6.4 mm | 0.1 mm | 0.212132 mm | **0.212976 mm** | 0.212132 mm |
| 6.4 mm | 0.2 mm | 0.141421 mm | 0.141421 mm | 0.141421 mm |
| 6.4 mm | 0 | 0.282843 mm | 0.282843 mm | 0.282843 mm |

The straight pin read 0.016054 mm in the first row before.

A post of 5 mm radius at (15.2, y) beside a cone from 5 to 10 mm radius (#40936, before: 0.72.1). By hand the gap is √(15.2² + y²) - 15:

| y | By hand | Before | Now, at y and at -y |
|---|---|---|---|
| 0 | 0.200000 mm | 0.200000 mm | 0.200000 mm |
| 0.5 | 0.208221 mm | **0.223983 mm** | 0.208221 mm |
| 1 | 0.232859 mm | **0.295281 mm** | 0.232859 mm |
| 1.5 | 0.273834 mm | **0.299206 mm** | 0.273834 mm |
| 2 | 0.331014 mm | **0.366554 mm** | 0.331014 mm |
| 3 | 0.493224 mm | 0.493224 mm | 0.493224 mm |
| 1, touching (x = √224) | 0 | **0.066 mm** | 0 |

At y = -1 it was right before. The cone from 9.9 to 10 mm now gives the same values. With a limit of 0.25 mm the post at y = 1 is now listed.

## Integration status

Based on `main` at a72450a30b. `main` has not been merged in. It merges without conflicts into `main` at 625576a51a, and so does #33492 (87cb556445), which adds tests at the end of the same `clearance_tests.rs`. Nothing was built or run on a merged tree.
