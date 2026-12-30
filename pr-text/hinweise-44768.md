# Review findings of 44768, for reading only

## 5100949590 crates/io/src/native_cad/tests.rs:1957

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Use the existing point-to-line distance in `face_misses`.**

Line 1957 computes the distance from the cylinder origin to the listed axis by hand. Solidcore already provides this operation as `distance_to_line`. Call it through `solidcraft_kernel::distance_to_line`, the kernel interface this crate already uses. Do not name `solidcore_ops` here, because `solidcraft-io` does not depend on it.

Pass the listed axis point as `origin`, the listed axis as `dir`, and the face origin as `p`, each as `[f64; 3]`. Keep the `< 1e-6` comparison in this test. The `along` check on the line above already makes the listed axis a unit vector along the cylinder axis, so the call returns the same perpendicular distance.

This is test-only code, so `cargo xtask app-geometry` does not count it and CI does not fail. The layer rules still treat a second implementation of a solidcore operation as a defect.

