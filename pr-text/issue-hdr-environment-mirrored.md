# Render: an HDR environment is shown mirrored left to right

An ordinary 360° picture used as an HDR environment lights the product from the wrong side: what is on the left in the picture as you stand inside it is on the right in the render.

**Why:** `crates/render/src/lighting/environment.rs` reads column `u` at the angle `2π·u` counted from +X towards +Y. Someone at the origin with +Z up, looking along +X, has +Y on the left, so columns that go right in the picture go left in the render. An OpenEXR latitude-longitude picture, and a photographed panorama, go the other way round.

**Steps**
1. Make a black 2:1 `.hdr` with one bright patch at half height, a quarter of the width from its left edge.
2. Use it as the environment of a render setup with no turn, and put a white matt box at the origin.
3. Render and see which side of the box is lit.

**Expected:** the left edge is at +X, and going right in the picture is going clockwise seen from above, as it is for someone inside it: the patch is at -Y and lights the -Y side.

**Actual:** the patch lights the +Y side. No rotation puts a picture with several things in it right.

**Measured** with these steps on 2027-01-01, by the CPU renderer without a window: a 64 x 32 `.hdr`, black but for a patch of 4 x 4 pixels with the value 64 (columns 14 to 17, rows 14 to 17), a white matt box of 20 mm, 64 samples a pixel, no bounces. Linear values in the middle of each face:

| Face | As seen from inside the picture | Rendered |
|---|---|---|
| -Y | 3.0816 | 0 |
| +Y | 0 | 3.0817 |

3.0816 is the closed form for a white matt face looking straight at the patch. So the amount of light is right and the side is the other one.

Picture: `issue-hdr-environment-mirrored/1-lit-side.png`. The `.hdr` is beside it as `patch.hdr`.

**To decide:** saved designs rely on today's reading, so a change needs a saved choice (for example a `mirrored` flag that old designs keep) and not only another sign. The built-in library maps must keep their look too; `docs/render-built-in-library.md` describes their extra half turn.

Found while working on #45677, which exports maps both ways round and changes nothing here. Only the CPU renderer was measured, not the GPU path tracer or the live preview.
