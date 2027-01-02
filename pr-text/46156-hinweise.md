# 46156 (#45677): answers to the twelve review notes

Fix commit: `bdeadebd2eb9721d828d42d52541229721b25a26`, one commit directly on 58bc2d4231d2b3fb2aebe00c7ec6b6e527578471. Branch for the pull request: not pushed there, the commit is on `claude/tender-lovelace-yp6yly`.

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

## Changed sentences for the PR text

Under "What is in the map", replace these three points:

- **Point, spot and directional lights:** they have no size, so each becomes an even disc, at least 1° across, that gives a surface facing it the same light. A panel or sun smaller than a pixel does too, and a panel much thinner than a pixel becomes a band of such discs along its length. The reply and the panel give the disc's size.
- **Panels and suns:** they cover what they are seen to cover from the point. Nearer panels hide farther ones and the environment behind them, as in the renderer. However small a panel is, it hides a point, spot or directional light behind it.
- **Axes:** up is +Z and the seam is at +X. "Made for SolidCraft" runs towards +Y, as SolidCraft reads maps. "Other programs" runs towards -Y, as seen from inside. An `.exr` for other programs is declared a latitude-longitude map and has that map's samples: the first and last rows are the poles, the first and last columns are both the seam.

Under "In the window", replace the sentence about the point and add one about the preview:

- The point is the product center (the middle of the visible bodies and weld beads), the selection center or typed coordinates, in the design's unit.
- While a new preview is being made the old one stays, faded, and the export button is off.

Replace "A cancelled or failed export leaves a file already at the path as it was." with:

> A cancelled or failed export leaves a file already at the path as it was. Only a file reached through a sandbox's file portal is written in place, as in every other save there (#23097), so a write that fails half way can leave it incomplete.

Validation, first paragraph, replace with:

> All runs are on Linux. The change is in three commits: f43101726633856d0f1f46c9dd360bb2919825b2 (the feature), 58bc2d4231d2b3fb2aebe00c7ec6b6e527578471 (the point in the design's unit) and bdeadebd2eb9721d828d42d52541229721b25a26 (the review notes). The runs below are on the code of the third, except `solidcore-faceted`, which ran on the first. Expected values come from closed forms, not from a run.

New rows for the table of checks:

| Check | Expected | Test |
|---|---|---|
| Panel 2 m long and 0.02 mm high, 1 m away | its light within 1 % of the closed form, lit to 40° on each side, at 64 to 2048 pixels | `a_long_thin_panel_keeps_its_length_and_its_light` |
| Panel of 0.2 mm in front of a point light | the light is hidden, one beside it is not | `a_panel_of_any_size_hides_the_lights_behind_it` |
| Two lights over the limit only together | the second is left out, the first unchanged | `a_light_that_makes_a_pixel_too_bright_together_with_others_is_left_out` |
| `[255.5, 1, 0]` through the `.hdr` | each channel within 1/256 of the largest | `a_file_keeps_the_small_channels_beside_a_large_one_just_below_a_power_of_two` |
| `.exr` for other programs | poles of one value, equal first and last column, the map's total light | `a_declared_map_has_the_formats_samples` |
| Design with a sketch beside the product | the point stays at the product's middle | `lighting_map_is_taken_at_the_middle_of_what_render_draws` |
| Cancel after the last check of the write | the reply, not `Cancelled` | `lighting_map_written_before_a_late_cancel_is_reported` |
| Window: size changed during a preview | no export until its preview is there | `the_lighting_maps_export_waits_for_the_preview_of_what_is_chosen` |

Runs, replace the lines on the tests with:

- `cad-geom` `lat_long`: 8 passed. `solidcore-faceted` `volume`: 9 passed.
- `solidcraft-render` `panorama`: 14 passed.
- `solidcraft-engine`, selected tests: 871 passed and 1 ignored in the library, 903 passed in `integration`. (The rest of the sentence stays.)
- `solidcraft-ui-egui`, selected tests: (the last run is not finished yet). (The rest of the sentence stays.)
- Clippy with `-D warnings`: clean for `cad-geom` with all targets, for `solidcraft-render` with its tests and for the libraries of `solidcraft-engine` and `solidcraft-ui-egui`. (The sentence on their test code stays.)
- Each new test was also run without its fix and failed there.

The lines on wasm, `xtask` and "Not run" stay as they are; both were run again on the third commit's code.

## Pictures

In `46156-bilder/`. Same model, shot and window code path as the earlier pictures.

1. `1-settings.png` and `2-settings-export.png` replace `45677-bilder/1-settings.png` and `2-settings-export.png`: the note under the preview has a new wording.
2. `3-preview-out-of-date.png`: the size was just changed to 2048. The old preview is faded and the export button is off. (The faint diagonal in the preview comes from the software drawing used for the picture.)
3. `4-thin-panel.png`: a panel 2 m long and 0.02 mm high, 1 m away, in a map 1024 pixels wide. Above the code before this commit, where it is one small disc, below after it.

`45677-bilder/3-exported-map.png` and the others stay.
