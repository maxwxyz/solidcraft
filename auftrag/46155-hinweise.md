# Review notes on 46155

## 5117145088 · crates/render/src/job/image.rs:1553

** Minor** · **Functional Correctness** · **Quick win**

**Use consistent blending precision in both passes.**

The initial glass pass uses `f64` color and opacity. The replay pass truncates both to `f32`. Body order can therefore change the final pixel even after both paths establish the same depth order.

Step by step
1. Use the existing crossing-triangle fixture with red opacity `0.1`, blue opacity `0.7`, and no background. At sample `(2, 2)`, red is nearer. Both triangle middles have depth 14. (crates/render/src/job/image_tests.rs:1086-1099)
2. Submitting blue first already gives the correct depth order. The sample keeps the initial `f64` blend. (crates/render/src/job/image/layers.rs:107-114)
3. **Submitting red first selects replay and reduces opacity precision.** In particular, `0.7` becomes approximately `0.699999988`, so its first alpha rounds to 178 instead of 179. (crates/render/src/job/image.rs:1553)
4. An isolated probe using the reviewed coverage, layer, and blending functions returned `[104, 0, 239, 186]` for red-first submission and `[103, 0, 239, 187]` for blue-first submission. The `0.5`/`0.5` control matched.

**Expected** — Reversing body order preserves the final RGBA value.

**Observed** — Red and alpha differ by one code.

Use the same color and opacity representation in both passes. Add this non-binary-opacity case to the order-independence test.



## CI: app-geometry is red (job "Format and repository checks")

The check judges what the branch adds to the merge base with main:

- NEW: crates/render/src/job/image.rs:admit_projected computes geometry (triangles=1): call solidcore for it instead; app crates hold state and compute no geometry
- NEW: crates/render/src/job/image.rs:hit computes geometry (components=1): call solidcore for it instead; app crates hold state and compute no geometry
- NEW: crates/render/src/job/image.rs:keep_layer computes geometry (components=1): call solidcore for it instead; app crates hold state and compute no geometry
- NEW: crates/render/src/job/image.rs:shaded computes geometry (normalized=1): call solidcore for it instead; app crates hold state and compute no geometry
- warning: STALE: crates/render/src/job/image.rs:projected_pixel_tests no longer computes geometry (or is gone): remove its line
- warning: STALE: crates/render/src/job/image.rs:raster_pixel no longer computes geometry (or is gone): remove its line
