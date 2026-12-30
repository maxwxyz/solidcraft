# Review findings of 44886, for reading only

## 5100985262 crates/sketch/src/line_circle_tests.rs:361

** Minor** · **Functional Correctness** · **Quick win**

**Make this assertion reject a point placed at the foot.**

For `by = 5e-10`, the expected offset is approximately `0.000100000040` mm. The permitted error is approximately `0.000100000960` mm. A wrong result exactly at the foot therefore passes, although this test promises to reject that result.

Keep the position-error check, but also require a nonzero signed offset on the point’s original side. This must reject the foot for both signs of `start`.

## 5100985266 crates/sketch/src/reach.rs:63

** Minor** · **Performance & Scalability** · **Quick win**

**Charge the settling algorithm’s dense arithmetic to the work budget.**

This charge covers residual evaluations, but not the subsequent `Split::of` orthogonalization. That operation makes two passes over earlier basis rows and updates vectors of both unknowns and equation weights (solidcore/crates/cad-geom/src/turning_point.rs:152-178).

For 400 unknowns, 201 equations, and a basis of 200 rows, the split performs approximately 80 million arithmetic operations. Those operations receive no charge. A frame permits approximately 16 million dense operations (crates/sketch/src/decompose.rs:77-85). The cursor can therefore exceed its frame allowance while the budget still reports available work.

Reserve the split’s work before it starts, and include the remaining settling arithmetic in the budget.

## 5100985273 solidcore/crates/cad-geom/src/turning_point.rs:416

** Minor** · **Functional Correctness** · **Heavy lift**

**Dependent slacks that turn together overshoot the turning point.**

When two equations share a turning direction, `settle` adds a full correction for each slack along that direction (`turning_point.rs:393-417`). The step applies the correction twice. In the probe, a duplicated equation makes `settle` return the mirror of the start pose. For `x = [10, 1e-4]`, it returns `x₁ ≈ -1e-4`, which is still 1e-4 mm from the solution. Its residual (5e-10) is no larger than the start residual, so the final check accepts it.

A point on `x = 10` that is 10 mm from the origin and 5 mm from `(5, 0)` has the same problem. Its slacks share one turning direction. In the probe, `settle` returns no solution from `[10, 1.4e-4]`, so the 1.4e-4 mm error this change targets remains.

Account for the directions already corrected by another slack, or solve the coupled corrections together. Then add a regression test with two dependent equations that share a turning direction. The test should check that the solved point is within 1e-11 mm of the exact position.

## 5100985283 solidcore/crates/cad-geom/src/turning_point.rs:431

** Minor** · **Functional Correctness** · **Quick win**

**Reject a turning point when nearby feasible solutions exist.**

The residual comparison does not distinguish a solution from a minimum between two solutions.

A standalone distance probe used `x = [10, 1e-4]`, `tol = 1e-9`, and equations `x₀ = 10` and `sqrt(x₀² + x₁²) = 10 + 1e-11`. `settle` returned approximately `[10, 0]`. The actual solutions have `x₁ ≈ ±1.414e-5`. The minimum passes because its residual is smaller than the starting residual.

Check the remaining slack against its curvature before accepting. Preserve the documented allowance for an out-of-reach distance, but reject a minimum between feasible solutions.

