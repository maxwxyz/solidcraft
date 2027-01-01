# 45837: answers to the review findings

Fixed in `aa60b65e0f849482e6d5ea699668759cafe9f803`, one commit directly on `99d5e0517303b5a99f8bc8aec274b08d7b76d248`.

That commit also moves the paragraph on **Use shown points only** in `docs/point-clouds.md` to the section on stray points: `main` has gained a section in its old place, which was a conflict.

## Answers, one for each finding

- **5113736195** (`point_cloud_tracks.rs`, `answer`): Fixed: every answer now belongs to the data it was worked out on, so a file read again brings a new count even when the filters stay the same; the bars and the automatic range had the same fault and are fixed with it.
- **5113736188** (`point_clouds.rs`, `strays_offer`): Fixed: with four filters set the button is no longer offered, and the card says "The view applies at most 4 filters. Remove one to filter by Spacing."
- **5113736182** (`scan_align.rs`, `without_hidden`): Kept on purpose: `"origin"` names the design's origin and is never a pick, while picks arrive as coordinates, so `[0, 0, 0]` can be a hidden point of the cloud and is checked like any other; the parameter help and the docs now say so, and a test holds both.
- **5113736179** (`point_cloud.rs`, `reload`): Fixed: when the file leaves too few points to work out the spacing, its filters and the colouring by it go too, so they cannot act on a property of the same name in the file.
- **5113736185** (`schema/point_cloud.rs`): Fixed: the help now tells the caller to filter on the returned `property`, which is `Spacing`, or `Spacing (2)` where the file has a `Spacing`; the command's parameter text and the docs say the same.
- **5113736174** (`point_cloud_spacing.rs`, `scale_spacing`): Fixed for a point exactly on the limit: the limit is now rounded to single precision as the spacings are, before and after scaling; two spacings that differ only in their last bit can still become the same number, which no limit can tell apart, and a comment says so.
- **5113736191** (`point_clouds.rs`, tooltip): Fixed: the tooltip uses `backing_on_hover_text`.

## Tests that fail without the fix

Each was run with its fix switched off (red) and on (green), in the same build:

| Finding | Test | Without the fix |
|---|---|---|
| 5113736195 | `browser::point_clouds::tests::the_count_of_hidden_points_follows_a_reload` | never says "3 of 4 points hidden" |
| 5113736188 | `browser::point_clouds::tests::stray_points_are_not_offered_a_filter_the_view_does_not_draw` | the button is offered |
| 5113736179 | `cmd::point_cloud::tests::a_reload_with_too_few_points_does_not_filter_the_files_own_spacing` | the filter on `Spacing` stays |
| 5113736174 | `point_cloud_spacing::tests::a_point_on_the_limit_stays_shown_in_another_unit` | 0.05 mm times 0.001: the point is hidden |

For 5113736182 the behaviour is unchanged; `cmd::scan_align::tests::shown_only_takes_the_designs_origin_by_name_and_refuses_a_hidden_pick_there` holds it. 5113736185 is text and 5113736191 only the look of a tooltip, so they have no test.

No line of an existing test changed.

## Checks

The code checks ran at `e468b001c578e4fd114304cdcbcb9eb2a8ac338f`. `aa60b65e0f849482e6d5ea699668759cafe9f803` replaces it and differs in `docs/point-clouds.md` only, which no code reads.

- `doc`: 284 tests passed (point clouds, saved format).
- `engine`: 538 tests passed (point clouds, Align Scan, schemas, hostile parameters), and 903 integration tests (point clouds, scans, schemas).
- `ui-egui`: 494 tests passed (point clouds, range tracks, file loading, Align Scan, UI kit rules, texts).
- Clippy with all targets and `-D warnings` for `doc`, `engine` and `ui-egui`; `cargo fmt --all -- --check`.
- `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions`, `ui-containers`, `i18n --check` and `wasm` (64 crates).
- `aa60b65e0f849482e6d5ea699668759cafe9f803` merges without a conflict into `5415c4e86b6db23f05665442733b44258b204c6e`, the newest state of `main` that could be seen here. In that merged state `cargo check` passes for `doc`, `engine` and `ui-egui`; its tests were not run.

Not run: the whole test suite, the UI scenarios and `cargo xtask ci`. No new picture was taken; the new line on the card is checked by its test.
