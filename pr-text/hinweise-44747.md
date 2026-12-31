# Bot-Hinweise zu 44747, Kopf 880afcdbff97ca8bc0731ae40f281ecf8b9ef61e

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105855868 solidcore/crates/cad-geom/src/isolated.rs:332

** Minor** · **Functional Correctness** · **Quick win**

**Choose the finite-difference step independently of the sketch’s translation.**

The new 3D path still rejects a valid minimum-distance dimension for small geometry far from the origin.

A probe of this implementation used fixed offsets X = 0.01171875 mm and Y = 0.015625 mm, with distance = 0.01953125 mm and Z = 0. All coordinates are exactly representable, and all residuals are zero. At the origin, `isolated` returns rank 1. After translating the same geometry 400,000 mm along X, it returns rank 0.

The translation increases `base_h` to about 0.063 mm. The half-step comparison then rejects the curvature at Lines 562–566. Consequently, `group_rank` reports one remaining freedom, and `dimension_3d` refuses the driving dimension as already determined.

Use a locally appropriate difference step that accounts for coordinate rounding without making translation determine the geometric sampling distance. Add the translated small-scale case to the regression tests.
