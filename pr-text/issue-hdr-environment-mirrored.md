# Render: an HDR environment is shown mirrored left to right

An ordinary 360° picture used as an HDR environment lights the product from the wrong side: what is on the left in the picture as you stand inside it is on the right in the render.

**Why:** `crates/render/src/lighting/environment.rs` reads column `u` at the angle `2π·u` counted from +X towards +Y. Someone at the origin with +Z up, looking along +X, has +Y on the left, so columns that go right in the picture go left in the render. An OpenEXR latitude-longitude picture, and a photographed panorama, go the other way round.

**Steps**
1. Make a black 2:1 `.hdr` with one bright patch at half height, a quarter of the width from its left edge.
2. Use it as the environment of a render setup with no turn, and put a white matt box at the origin.
3. Render and see which side of the box is lit.

**Expected:** the left edge is at +X, and going right in the picture is going clockwise seen from above, as it is for someone inside it: the patch is at -Y and lights the -Y side.

**Actual:** the patch is at +Y and lights the +Y side. No rotation puts a picture with several things in it right.

**To decide:** saved designs rely on today's reading, so a change needs a saved choice (for example a `mirrored` flag that old designs keep) and not only another sign. The built-in library maps must keep their look too; `docs/render-built-in-library.md` describes their extra half turn.

Found while working on #45677, which exports maps both ways round and changes nothing here. This comes from reading the code and from that work's tests, not from a photographed panorama in the window.
