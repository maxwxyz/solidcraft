# Review notes on 46161

Commit: a5875e6e36bb65a0a6193690d3b2f66809c59646, directly on 10dde90e9f4222d5d25ce1fa15b25ae7a74282c2. All seven notes were right and are fixed.

## Replies

**5117022164** (viewport_ground_tests.rs): Fixed. With a GPU target the helper now compares the shadow with the receiver of the scene last handed to the renderer, after the frame's own overrides as before. Without a GPU nothing is handed over, and it builds one.

**5117022172** (viewport_joint_motions.rs): Fixed. The key now has the number of moving boxes that still wait for their mesh, so the ellipse is drawn again when a mesh arrives while the pose stays. The same was missing for bodies at rest and for parts drawn as a layer, and is fixed too. Both have a test that fails without it.

**5117022180** (viewport_navigation_cache_tests.rs): Fixed. The test now expects 720 corners for each of the two ellipses, before and in the preview, and allows 0.0001 mm instead of 0.05 mm.

**5117022187** (viewport.rs): Fixed. The ground holds its whole height, the gap included, and both are measured again when the motion ends. A new test drags a part 1 m along the ground, in both styles: the ground stays within 0.0001 mm and gets its new gap of more than 1 mm after letting go.

**5117022195** (ground_shadow.rs): Fixed. No ellipse is drawn as what another one left any more. Each draws its own part of the darkest depth at a place, and larger ones go before smaller ones in classes that blend into each other. The jump at your sizes was 0.048 here and is now below 0.0001; `max.z` is in the order too. The triangles still only approximate the darker of two ellipses: up to 0.06 in opacity off in the worst tested crossing.

**5117022202** (ground_shadow.rs): Fixed. An ellipse is left out only when it lies well within the larger one's ellipse, height included, besides its box lying within the larger box. Your point `[43.1, 0.123]` has 0.277 with both bodies now.

**5117022211** (ground_shadow.rs): Fixed, and it was worse than described: one box and 5000 faint ones took 20 s, now 0.3 ms. At most 72 ellipses are kept, whatever their shares, and a body is compared with the 72 largest at most. Overlapping pairs have a budget of 400 to 500. In each case the coarser shadow fades in before the limit. Equal bodies on top of each other draw one ellipse.

## Changed sentences for the PR text

**Change, "Height", replace the third and fourth sentence:**
It now stays where it was before the motion, together with the small gap below the bodies that grows with their size, for joint drags, dragging and turning a loose part, the Move triad, Move/Copy and Align previews, and a played motion. Both shadow styles and the ambient occlusion at the ground use this one height. When the motion ends, height and gap are measured again once.

**Change, "Bodies near each other", replace the last two sentences:**
The gap between two bodies stays light (#10442). A body has no ellipse of its own only when it lies well within a larger one, seen from above, and its ellipse does too. Above 64 ellipses, or 400 overlapping pairs, the shadow fades over to coarser ones instead of switching.

**Test change, add:**
`the_ground_shadow_follows_a_move_preview` and `the_ground_shadow_follows_a_joint_preview` expected OK to leave exactly the height the preview showed. The preview now holds the ground, and OK measures the gap under the new box round the bodies, so the tests check that height on its own and the rest of the shadow as before.

**Validation, replace the numbers:**
- New tests: add a part dragged 1 m along the ground, a mesh that arrives while a part is held or at rest, and in `cad-geom` two bodies that change places in size, a tall body on a low one, many faint ellipses, many overlapping ones, and a stack of equal bodies.
- Ground, shadow, drag layer and joint motions: 182 passed. The wider filters: 2581 passed, 12 ignored. `cad-geom`: 1571 passed.
- Clippy for `solidcraft-ui-egui` and `cad-geom`, fmt in both workspaces, app-geometry against origin/main, layers, lists, ui-containers, ui-modules, mesh-decisions, maths-copies, raw-files, `check_panic_sites.py`, and the wasm32 check of `solidcraft-web` and `solidcraft-ui-egui` ran again and pass. The other checks listed ran on the first commit only.

**Validation, replace the table:**

| Bodies | Moving | Before | After |
|---:|---:|---:|---:|
| 2 | 1 | 0.02 ms | 0.01 ms |
| 50 | 10 | 0.26 ms | 0.85 ms |
| 300 | 50 | 0.05 ms | 0.28 ms |
| 1000 | 200 | 0.17 ms | 0.85 ms |
| 5000 | 500 | 0.40 ms | 2.5 ms |
| 1000 | 1000 | 0.72 ms | 3.2 ms |

The row with 50 bodies was 0.27 ms on the first commit: ellipses that overlap now cost more, because each looks at all the others over it.

## Pictures

The four "after" pictures with the ellipse in `pr-text/46160-bilder/` are taken again with this commit and look the same as before. The two with the projected shadow are from the first commit.
