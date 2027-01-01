# 46156 (#45677): answers to the twelve review notes

Fix commit: `noch offen, Zwischenstand`, one commit directly on 58bc2d4231d2b3fb2aebe00c7ec6b6e527578471. Branch for the pull request: not pushed there, the commit is on `claude/tender-lovelace-yp6yly`.

Fixed: 5118226916, 5118226920 (second part), 5118226925, 5118226928, 5118226934, 5118226940, 5118226947, 5118226951, 5118226956, 5118226962, 5118226967.
Declined: 5118226911, 5118226920 (first part).

## Answers

**5118226911** (attribution row) Declined. `cargo xtask assets` leaves `assets/locales/pending/` out on purpose (`xtask/src/assets.rs`, `needs_attribution`): these files are folded into the locale catalogs, which have their own rows, and are then deleted. Of the 1274 pending files here, 474 have a row. A row for this one would name a file that is gone after the next release.

**5118226916** (default point) Fixed. The default point is now the middle of what Render draws: the visible bodies and the weld beads (`product_scene::bounds_with`). Sketches and point clouds no longer move it. The window uses the same bounds, and the camera target is still the fallback. Test: `lighting_map_is_taken_at_the_middle_of_what_render_draws`. The lights' own "product center" is unchanged.

**5118226920** (writing the file) Two parts.
Writing in place: declined. It happens only for a grant of the XDG document portal, which refuses a second file beside the target, so there is nothing to rename over it. That is the intended fallback from #23097 (`write_in_place` in `safe_write.rs`), and the picture export in `cmd/render/jobs.rs` uses the same `write_atomic` and `create_atomic`. The documentation said that a failed export always leaves the old file; it now names this exception.
Late Cancel: fixed. When Cancel came in after the writer's last check, the file was replaced but the command reported `Cancelled`. A written map now keeps its reply, by the same rule as Save As Mesh and Export Each Part. I did not use the commit mechanism: left set after the write it would keep a script's later commands from being cancelled, and reset there it would reopen the same gap. Test: `lighting_map_written_before_a_late_cancel_is_reported`.

**5118226925** (test folder) Fixed. The fixture is a `tempfile::TempDir` now.

**5118226928** (stop checks) Fixed. `render` and `exr` ask `stop` before the work, between rows and before they return; `hdr` also asks after its last row. Test: `stopping_and_bad_sizes_give_no_map`, extended.

**5118226934** (OpenEXR grid) Fixed. An `.exr` for other programs, the one that is declared `ENVMAP_LATLONG`, now has the format's samples: the first and last rows are the poles with one value each, and the first and last columns are both the seam. Each sample is the mean over the area nearest to it, so the total light is the same. An `.exr` for SolidCraft and every `.hdr` keep their pixels, because they declare no such grid. Test: `a_declared_map_has_the_formats_samples`.

**5118226940** (long thin panel) Fixed. A panel that is small or thinner than a quarter of a pixel is halved along its length until each part fits half a disc's radius. Each part becomes a disc with its exact solid angle, so a strip keeps its length and its light. The splitting is in `cad-geom` (`seen_parts`). Test: `a_long_thin_panel_keeps_its_length_and_its_light`, with your example.

**5118226947** (small panels hide nothing) Fixed. Every panel is now kept as an exact blocker, whatever its size, apart from how its own light is drawn. A light's own panel is left out of its test. Test: `a_panel_of_any_size_hides_the_lights_behind_it`, with your example and from both sides.

**5118226951** (pixel sum) Fixed. All discs of a light are added up first and checked against what is already in each pixel. If one would pass the limit, nothing of that light is added and it is reported as too bright. Test: `a_light_that_makes_a_pixel_too_bright_together_with_others_is_left_out`.

**5118226956** (RGBE rounding) Fixed. The exponent is no longer raised; a value just below a power of two stays at 255. `[255.5, 1.0, 0.0]` is now `[255, 1, 0, 136]`. Test: `a_file_keeps_the_small_channels_beside_a_large_one_just_below_a_power_of_two`.

**5118226962** (stopped preview) Fixed as suggested: the result of a stopped preview is dropped and the preview is made again. Test: `the_lighting_maps_export_waits_for_the_preview_of_what_is_chosen`.

**5118226967** (export with an old preview) Fixed. The export button is enabled only when the preview shown is of the current choice. Until then the old preview stays, faded. Same test.
