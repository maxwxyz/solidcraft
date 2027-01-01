# Review notes on 46161

## 5117022164 · crates/ui-egui/src/viewport_ground_tests.rs:232

** Minor** · **Functional Correctness** · **Quick win**

**Compare the shadow with the published AO receiver.**

When neither override exists, this helper builds a fresh scene. The renderer instead uses its cached receiver (`crates/viewport-gpu/src/view.rs:6122`). A regression that leaves the published receiver at its pre-release height can therefore pass this assertion.

Use the receiver handed to the renderer as the fallback. Assert that its height matches the shadow on the first settled frame. Keep the existing override precedence.

## 5117022172 · crates/ui-egui/src/viewport_joint_motions.rs:345

** Minor** · **Functional Correctness** · **Quick win**

**Invalidate the shadow when mesh bounds replace the fallback bounds.** If a cold body's mesh finishes while its joint is held at a rotated pose, `place_boxes` updates the moved box and AO uses it on the next paint. The shadow cache key still only sees the same carrier transforms and counts, so the ellipse keeps its fallback bounds until the pose changes or the drag ends. Include a moved-bounds revision in the shadow key and advance it when the boxes change, including when a mesh arrives without a transform change.

## 5117022180 · crates/ui-egui/src/viewport_navigation_cache_tests.rs:880

** Minor** · **Functional Correctness** · **Quick win**

**Reject missing or truncated preview shadows.** `zip` stops at the shorter sequence, so an empty preview produces a maximum difference of zero, and a matching prefix passes too. The height check after OK or Cancel cannot catch either failure during preview. Assert that the baseline has shadow vertices and that the preview has the same number of vertices before comparing coordinates.

## 5117022187 · crates/ui-egui/src/viewport.rs:6851

** Minor** · **Functional Correctness** · **Quick win**

**Hold the complete ground height during motion.**

This holds the base elevation but still recalculates the diagonal-dependent offset. For example, moving a part so the combined bounds grow from 200 × 100 × 100 mm to 1200 × 100 × 100 mm moves the ground by approximately 0.963 mm, even when `lowest` remains zero. The stationary body's shadow therefore still moves.

Store the offset with the held elevation, then update both when motion ends. This completes the fixed-ground behavior promised by this PR.

## 5117022195 · solidcore/crates/cad-geom/src/ground_shadow.rs:175

** Minor** · **Functional Correctness** · **Heavy lift**

**Make overlap composition independent of ellipse order.**

`there` measures analytic ellipse depth, but the preceding triangles render an interpolated depth. Subtracting the analytic value does not produce the same shadow in both draw orders.

A standalone probe using this production algorithm found an opacity jump of approximately 0.052 between centered boxes sized `[40,40,1]` and `[40±1e-7,40±1e-7,100]`. Crossing that size changes the sort order. Reversing equal-footprint inputs also changes the shadow because the comparator omits `max.z`.

Compose the rendered depth fields consistently. Adding the missing tie-breaker alone does not remove the size-crossing jump.

## 5117022202 · solidcore/crates/cad-geom/src/ground_shadow.rs:235

** Minor** · **Functional Correctness** · **Quick win**

**Check ellipse coverage before removing a body's shadow.**

`covered` considers only the boxes' XY extents. However, `radii` also uses their heights. A centered 20 × 20 × 300 mm body is fully suppressed by a 60 × 40 × 10 mm body, although its ellipse extends beyond the larger body's ellipse.

At ground point `[43.1,0.123]`, the standalone probe produced opacity approximately 0.277 for the tall body alone and zero for both bodies together. Adding a body must not remove this exposed shadow.

Base suppression on the generated ellipses, including their height-dependent radii.

## 5117022211 · solidcore/crates/cad-geom/src/ground_shadow.rs:240

** Minor** · **Performance & Scalability** · **Heavy lift**

**Bound work by the retained ellipse count as well as its shares.**

The budget adds `e.share`, but every retained ellipse participates in later coverage checks and overlap calculations. Small nonzero shares can therefore retain far more than `MOST` ellipses without entering the coarser path.

For example, one centered 100 × 100 mm box and 200 centered 81 × 81 mm boxes retain 201 ellipses with `crowd == 0`. Doubling the smaller-box count from 100 to 200 increases pair comparisons from 5,050 to 20,100. The triangle-generation overlap scans add further work.

Apply a work budget to retained candidates while preserving the continuous fade.

