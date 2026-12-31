# Review hints on #44608

One commit on `eee922cbd8`: `40ef59df3ef169fed197d69b89923d7aac08d458`, held on the session branch and not pushed to the PR. All eleven hints were right and are fixed.

## One sentence per hint

1. **5101047274, standard views outside the drawing space:** a new drawing gets its design's standard before its standard views are laid out, so they fit the ASME border from the start.
2. **5101047284, back to Automatic with welds:** the welds that stay hand their symbol standard on to the next weld, so old and new welds match.
3. **5101047290, reading rewrites old section links:** `document.standards` settles old section links only when it switches the design, not when it lists or previews.
4. **5101047296, placeholder views:** a view of an exploded view that was deleted draws no part, so its parts are no longer compared with the drawing.
5. **5101047304, first sheet without sheet tabs:** the link opens the first sheet also when a view of another sheet was left open from the time there were tabs.
6. **5101047307, refused frames vanish:** a frame the design's standard has no form for stays on the model, drawn as the other standard has it and in the warning colour.
7. **5101047314, gallery filter:** Insert Part goes back to the design's own system when the units change in Automatic, also from mm to cm, and keeps a picked system while a chosen standard decides.
8. **5101047322, sheet metal library:** a design in `inch` or `ft` without a chosen standard opens on gauges again, as before.
9. **5101047332, saving with an area left out:** the standard in use can be saved when one area is unticked, and only a preview with every area left out has nothing to save.
10. **5101047345, Show opens the wrong sheet:** Show brings up the sheet that the frame is on before it opens the frame's editor.
11. **5101047354, guide:** the guide says that Insert Part follows the standard chosen for the design or, with Automatic, its units.

Hint 6 is a decision about what users see and should be confirmed by a maintainer: the frame is shown in the other standard's form instead of being hidden. The report line and the Show button stay as they were.

## Tests

New or extended, in the test files of the area:

- Hint 1: `a_new_drawings_standard_views_fit_its_designs_border`
- Hint 2: `new_welds_take_the_designs_standard`
- Hint 3: `listing_the_standards_leaves_open_sections_open`
- Hint 4: `a_view_of_a_deleted_exploded_view_is_not_compared`
- Hint 5: `the_paper_size_opens_on_the_first_sheet`
- Hint 6: `a_refused_frame_stays_on_the_model`
- Hint 7: `the_gallery_starts_again_when_the_design_does`
- Hint 8: `the_library_opens_on_the_series_of_the_design`
- Hint 9: `the_standard_in_use_can_be_saved_without_the_drawings`
- Hint 10: `show_opens_a_frame_on_its_own_sheet`
- Hint 11: text only

The tests of hints 1 to 4 were also run against the old code and failed there. Those of hints 5 to 10 were run only with the fix.

## Runs

On Linux with the `ci` profile, at the commit above:

- `solidcraft-ui-egui`, lib: `standards_window` 23, `sheet_rule_library` 8, `parts_gallery` 7, `model_annotations` 2, `model_gdt` 12, `drawing_workspace` 170, `dialogs_sheet` 102, `dialogs_weld` 51, `ui_kit_guard` 32, `copy_read_audit` 4, `i18n` 174: all passed.
- `solidcraft-engine`, lib: `cmd::standards` 17, `old_sections` 12, `control_pending` 6, `weld_standard` 3, `cmd::weld` 19, `annotation` 39, `schema::` 437: all passed. `cmd::drawing`: 1240 passed, 2 failed.
- `solidcraft-doc`, lib: `design_standard` 5, `annotations` 8, `format::` 232: all passed.
- `cargo xtask` `lists`, `layers`, `mesh-decisions`, `app-geometry`, `raw-files`, `skills`, `ui-containers`, `ui-text-ids`, `i18n --no-registry`, `scripts/test-format-pending.sh` and rustfmt: pass.
- `cargo clippy --all-targets -- -D warnings` for `solidcraft-doc`, `solidcraft-engine` and `solidcraft-ui-egui`: clean.

The two failures in `cmd::drawing` are the same with the old code:

- `a_failed_save_keeps_a_drawing_files_link_and_what_it_cannot_read` expects a save to be refused, and it is accepted here. Probably because this machine runs as root.
- `a_zh_cn_drawings_section_label_and_title_block_print_in_chinese` misses a Chinese note on the sheet. Probably because this machine has no complete font for it.

Not run: the whole `cargo xtask ci`, `cargo xtask features --check`, the wasm check, macOS and Windows. No new pictures were taken.
