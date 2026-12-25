3D view: a flat face seen from the top is lit smoothly, with no point of light rays in the middle

## Change

Look straight down on a flat face in the 3D view and a point with light rays fanning out of it sits exactly in the middle of the view. It isn't part of the model: it stays in the middle when you pan or zoom. It came with the studio light in 0.71.0. With this change the face shows an even gradient there.

The 3D view lights faces from a picture of a small photo studio, stored like a world map, by longitude and latitude. Seen from the top, the middle of the view reflects exactly one pole of that map. The map's first row of pixels lies half a pixel away from the pole. Nearer than that the lookup kept using the first row, so the light depended only on the direction round the pole and no longer on the distance to it, which draws rays.

- Within that half pixel the light now carries on across the pole: the row is mixed with itself at the opposite longitude, half and half at the pole, and the row alone from half a pixel on. This is done for each of the two mip levels a lookup mixes, for reflections and for diffuse light, at the top and at the bottom pole. The code that builds the rougher levels of the map does the same.
- That alone leaves a weaker fan, because opposite pixels of the row don't all average to the same light (they differ by up to 5 %). So when the maps are built, the first and last row are shifted until every opposite pair gives the same light at the pole. No other pixel of the maps is touched by this.

Why the lookup and not only the rows: giving the first and last row one single colour would also be continuous, but would show a flat disc in the middle of the gradient. The mix keeps the gradient. It needs one more texture read, and only where the lookup is within half a pixel of a pole. For the diffuse light that includes every horizontal face, since it faces the pole.

What else changes: the tone of a horizontal face moves by at most 1 of 255, because its diffuse light is read at the pole. The "Classic" look is unchanged. There is no new texture and no new setting.

Fixes #40301

Changes a default: no

## Validation

On commit bc01337ef8, on Linux with Mesa's software Vulkan driver (lavapipe), as in CI:

- `cargo test -p solidcraft-viewport-gpu --profile ci`: 203 passed, 0 failed, 4 ignored (the ignored ones were ignored before).
- `cargo clippy -p solidcraft-viewport-gpu --all-targets -- -D warnings` and `cargo fmt -p solidcraft-viewport-gpu -- --check`: clean.

A plate of 160 × 100 × 10 mm seen from the top, drawn without a window at 900 × 700. The largest difference between two pixels on a circle round the middle of the view, of 255:

| Radius in pixels | 1 | 2 | 4 | 8 | 16 | 32 | 64 |
|---|---|---|---|---|---|---|---|
| Before, parallel view | 12 | 12 | 12 | 12 | 12 | 13 | 19 |
| After, parallel view | 0 | 1 | 1 | 2 | 5 | 10 | 19 |
| Before, perspective | 11 | 11 | 12 | 12 | 12 | 12 | 16 |
| After, perspective | 0 | 0 | 1 | 2 | 4 | 8 | 16 |
| "Classic", parallel view, before and after | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

The same plate and a ball, each from the top, from below and in the iso view, parallel and in perspective, compared with the pictures before the change:

- "Classic": all 12 pictures are the same in every pixel, and its light maps are the same bit for bit.
- Studio, plate: differences above 1 of 255 only within 55 pixels of the middle in the view from the top, and none in the other views.
- Studio, ball: up to 13 of 255, where its reflection or its surface points near a pole.

New tests, in the existing test modules of `environment.rs` and `capture.rs`:

- Beside both poles the light is compared from every longitude, on all six mip levels and the diffuse map, and across the edge of the half pixel.
- A flat face is drawn without a window from the top and from below, parallel and in perspective, without a material and with five roughnesses that read every mip level. The difference on circles round the middle has to shrink with the radius.

The tests fail when a part of the change is taken out: the shader's mix, the same mix in the code that builds the maps, the shifted rows, or the separate mix for each mip level. No existing test was changed.

Also run by hand, not as part of the tests: the circle test on an OpenGL device with WebGL2 limits (Mesa llvmpipe), which passes with the same numbers, and the fragment shaders written as WebGL2 GLSL, which `glslangValidator` accepts.

Not checked: a real graphics card, a browser, old Intel drivers and the drawing time. The shader change adds no array and no dynamic index.

## Screenshots of the behavior (when observable)

## Integration status

Branched from `main` at 07fbdf2ff0. On 25 December 2026 it merges with `main` at 47d91ba1d8 without conflicts; the commits in between change no file of this pull request. Nothing was built or run after that merge.

Two open pull requests touch the same code:

- [The light of a view from below is mirrored](https://github.com/tangency-labs/solidcraft/pull/36735) (at f47ceb4cb4) conflicts in the two lines that read the maps. Whichever lands second keeps the two `studio_turned` lines and lets `studio_turned` call `studio_light` for its two reads. Tried locally: the shader tests and the new circle test pass that way, and the circle test fails if the reads are left as they are.
- [Brighter surroundings for metal](https://github.com/tangency-labs/solidcraft/pull/37195) (at 5fb24d29b1) already conflicts with `main` in `environment.rs`, so the two were not tried together.
