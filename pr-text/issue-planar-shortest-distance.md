# Sketch: a distance at its shortest leaves the point up to 1e-4 mm off

**What happens**

In a flat sketch, a distance that is only just possible is met to the solver's tolerance, but the point it moves stops visibly short of the place the dimensions describe.

1. Draw a point at (0, 0) and fix it.
2. Draw a second point at (12, 15).
3. Give the two a horizontal distance of 12 mm.
4. Give the two an aligned distance of 12 mm. The second point can now only be at (12, 0).

The sketch solves and reports no freedom left, which is right. The second point ends at y = 1.40e-4 mm instead of 0.

**Expected**

The point ends at y = 0 within the precision other dimensions reach (about 1e-9 mm).

**Why**

The distance grows with the square of y there: 1.4e-4 mm of height is only 8e-10 mm of distance. Each solver step halves the height, and the solve ends once the distance is met, long before the height is.

**Where seen**

Solver test on main at 4ef038ed4f, `crates/sketch`, flat sketch solver. Not checked in the last release or in the window.

Related: #44708 is the same place in a 3D sketch, where the freedom left was also counted wrongly. The flat sketch counts it correctly.
