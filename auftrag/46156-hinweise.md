# Review notes on 46156

## 5118226911 assets/locales/pending/45677-lighting-map.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the attribution row for this file.**

There is no entry for this locale file in `ATTRIBUTION.md` or `attribution/pending/`. Add its provenance and license in `attribution/pending/45677-lighting-map.md`.

As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”

_Source: Coding guidelines_

## 5118226916 crates/engine/src/cmd/render/lighting_map.rs:57

** Minor** · **Functional Correctness** · **Quick win**

**Exclude non-rendered geometry from the default origin.**

`view::product_bounds` also includes visible sketches and point clouds (crates/engine/src/view.rs:337-338, crates/engine/src/view.rs:374-381). The render scene instead collects product bodies and weld beads (crates/engine/src/product_scene.rs:128-135, crates/engine/src/product_scene.rs:204-213).

With a small product near the origin and a distant visible sketch, this places the lighting-map origin between them. Nearby lights then have different directions and strengths from those at the product center. Derive the default origin from the render scene’s product bounds. Preserve the camera-target fallback when that product is empty.

## 5118226920 crates/engine/src/cmd/render/lighting_map.rs:263

** Major** · **Data Integrity & Integration** · **Quick win**

**Preserve existing files on document-portal write failures.** For a document-portal destination, `write_atomic` falls back to an in-place write that truncates the old file before writing and flushing (`crates/io/src/safe_write.rs:655-658`, `crates/io/src/safe_write.rs:478-485`). If either step fails, the export reports an error but leaves the old map empty or partial. Use a writer that guarantees atomic replacement, or refuse the overwrite before opening the existing file when that guarantee is unavailable.

---

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Make cancellation and file replacement agree.** If cancellation arrives after the writer's last check, replacement can still succeed without a backup, and the engine can then report `Cancelled` (`crates/io/src/safe_write.rs:723-727`, `crates/engine/src/lib.rs:8044-8045`). Windows rename retries widen this window (`crates/io/src/safe_write.rs:316-336`). Arbitrate cancellation against the irreversible write using the commit mechanism: if cancellation wins, leave the destination untouched; if commit wins, report the actual write result rather than converting success to cancellation. Add a regression at the commit boundary; another standalone cancellation check cannot close the race.

## 5118226925 crates/engine/src/cmd/render/settings_tests.rs:1307

** Minor** · ** Potential issue** · **Quick win**

Use `tempfile::TempDir` for this fixture. After an interrupted run and PID reuse, `create_dir_all` accepts the stale directory; a leftover `studio.HDR` then causes the no-overwrite test to fail before it can check the exported map.

## 5118226928 crates/render/src/lighting/panorama.rs:163

** Minor** · **Functional Correctness** · **Quick win**

**Check cancellation before returning success from both operations.**

With even surroundings and no fixtures, `render` never calls `stop`. An isolated source probe returned a complete map when `stop` always returned true.

The EXR loop has a related completion gap. It calls `stop` only after nonterminal steps. At 64 × 32, the probe recorded one call after the first 16 rows and none after the final 16 rows. Cancellation during the final batch can therefore return successful bytes.

Check `stop` before work and before each successful return. The command’s later check at `crates/engine/src/cmd/render/lighting_map.rs:243-245` protects the destination file, but does not correct these API results.

Also applies to: 236-241

## 5118226934 crates/render/src/lighting/panorama.rs:202

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Resample onto the OpenEXR environment-map grid.**

Reversing each row changes handedness, but retains the original texel-center grid. The EXR writer then declares `ENVMAP_LATLONG` at `crates/render/src/lighting/panorama.rs:235`.

OpenEXR’s *Reading and Writing Image Files*, “Environment Maps,” specifies constant pole rows and duplicated seam columns: “The pixels in the leftmost column are repeated in the rightmost column.” This output generally has neither property. Standard readers therefore assign the exported samples different directions, causing directional distortion and possible seam discontinuities.

Generate the OpenEXR samples on its endpoint-inclusive grid. Update `crates/render/src/lighting/panorama_tests.rs:280-282`, which currently requires only row reversal.

## 5118226940 crates/render/src/lighting/panorama.rs:343

** Minor** · **Functional Correctness** · **Heavy lift**

**Do not use solid angle alone to decide that a panel has negligible angular size.**

A valid panel at `[1000,0,0]`, with half-edges `[0,0,0.01]` and `[0,1000,0]`, spans 90° horizontally. Its small solid angle nevertheless sends it through the disc path. At width 64, an isolated source probe returned a disc only about 16.9° across. This removes most of the panel’s horizontal extent and adds light outside its very narrow vertical extent.

Check both angular extents before using a disc approximation. Preserve the coverage and energy of long, thin panels.

## 5118226947 crates/render/src/lighting/panorama.rs:347

** Minor** · **Functional Correctness** · **Heavy lift**

**Keep small panels in the occlusion data.**

When `small` is true, the panel never enters `panels`. The visibility test at `crates/render/src/lighting/panorama.rs:150` therefore cannot detect a punctual light behind that panel.

For example, use origin `[0,0,0]`, width 64, a panel centered at `[500,0,0]` with perpendicular half-edges of 0.1 mm, and a point light at `[1000,0,0]`. An isolated source probe with vector/math stand-ins returned `Disc` for the point light. Changing only the panel half-edges to 100 mm returned `LeftOut(Hidden)`.

Keep exact panel occluders separate from their radiance approximation. Exclude a light’s own panel from its visibility test.

## 5118226951 crates/render/src/lighting/panorama.rs:465

** Minor** · **Functional Correctness** · **Quick win**

**Check the resulting pixels before accepting a disc.**

This guard checks only the disc’s isolated radiance. Line 469 adds that radiance to existing panel, environment, and light values. Their sum can exceed `MAX_RADIANCE`, so the final check rejects the entire export instead of reporting the added light as `TooBright`.

An isolated source probe with vector/math stand-ins rendered a point-light peak of 98.5 million and a panel radiance of one million separately. Combining them returned `InvalidRequest`.

Check every proposed pixel sum before modifying any pixel. If the contribution exceeds the limit, leave that fixture out and return `LeftOut(TooBright)`.

## 5118226956 crates/render/src/lighting/rgbe.rs:16

** Minor** · **Functional Correctness** · **Quick win**

**Keep the documented error bound when a mantissa rounds up.**

For `[255.5, 1.0, 0.0]`, the standalone probe produced RGBE `[128, 1, 0, 137]`. The project’s decoder reconstructs `[256.0, 2.0, 0.0]`. The green-channel error is `1.0`, above the `255.5 / 256 = 0.998046875` bound documented by `Panorama::hdr` (crates/render/src/lighting/panorama.rs:223-224).

Keep the original exponent and use the existing mantissa clamp. This produces `[255, 1, 0, 136]` and satisfies the bound. Add this carry-boundary input to the round-trip test.

## 5118226962 crates/ui-egui/src/render_workspace_lighting_map.rs:133

** Minor** · **Functional Correctness** · **Quick win**

**A cancelled preview can stay as the error for the reselected source.**

If a preview is cancelled and the same source is selected again before the cancelled worker returns, `refresh` stores the cancelled result for that source. The early return for the matching `shown` source then prevents a new preview. The panel keeps the "render cancelled" error, and no map is available to export, until a source field changes. Discard a cancelled result so that the wanted source starts a fresh preview.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. A preview for source A starts on a worker with its own cancel token. (crates/ui-egui/src/render_workspace_lighting_map.rs:165)
2. The user selects source B. `refresh` cancels the A worker, and the cancel stays set. (crates/ui-egui/src/render_workspace_lighting_map.rs:118-119)
3. The user selects A again before the A worker returns. The pending source already matches A, so the cancelled token is not replaced. (crates/ui-egui/src/render_workspace_lighting_map.rs:117-120)
4. The A worker returns `Err` because its map generation saw the cancel flag. (crates/render/src/lighting/panorama.rs:262-264; crates/ui-egui/src/render_workspace_lighting_map.rs:109-111)
5. **`refresh` stores that cancelled error as `shown` for A.** It checks only that the pending source equals A and does not check the cancel token. (crates/ui-egui/src/render_workspace_lighting_map.rs:129-134)
6. The early return for the matching `shown` source stops a new A preview. (crates/ui-egui/src/render_workspace_lighting_map.rs:136-138)

**Expected** — A cancelled result is dropped, and the panel starts a new preview for A.

**From code** — The cancelled error remains as the preview for A until a source field changes.

</dd>
</dl>
</details>

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

```diff
--- "a/crates/ui-egui/src/render_workspace_lighting_map.rs"
+++ "b/crates/ui-egui/src/render_workspace_lighting_map.rs"
@@ -126,9 +126,10 @@
             }
             Err(TryRecvError::Disconnected) => Err(crate::tr!(app, "render.map_no_preview").to_string()),
         };
         if let Some(pending) = app.render_workspace.lighting_map.pending.take()
             && pending.source == *source
+            && !pending.cancel.is_cancelled()
         {
             let shown = made.map(|(image, info)| (ctx.load_texture("sc_lighting_map", image, egui::TextureOptions::LINEAR), info));
             app.render_workspace.lighting_map.shown = Some((pending.source, shown));
         }
```

</dd>
</dl>
</details>

## 5118226967 crates/ui-egui/src/render_workspace_lighting_map.rs:279

** Minor** · **Functional Correctness** · **Quick win**

**Enable Export only when the preview matches the current source.**

`preview()` returns true for any retained successful preview. It does not compare that preview's `Source` with the source passed to `export()`. The user can therefore export a map before seeing its lighting or omission report.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. Finish an environment-only preview.
2. Select With lights. `refresh()` starts its replacement and retains the old preview. (crates/ui-egui/src/render_workspace_lighting_map.rs:117-165)
3. **The old preview keeps Export enabled without a stale marker.** (crates/ui-egui/src/render_workspace_lighting_map.rs:336-356)
4. Click Export before the replacement arrives. The callback receives the new With lights source. (crates/ui-egui/src/render_workspace_lighting_map.rs:281-282)

Expected: The preview and omission report describe the source being exported.

From code: The file can include lights that the displayed preview does not show.

</dd>
</dl>
</details>

Keep the old image if useful, but mark it stale and disable Export until `shown` matches the current source.

