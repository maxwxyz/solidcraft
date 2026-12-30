# PR 44443: review findings

Commit `39229712f0d61942a3108e8547291b0b462233bf`, directly on `4d252966e806a8dd1826ba65b84a6ae8a684463d`. It is on this session branch only and was not pushed to the PR branch.

All seven open findings applied.

- 5099655174: `inspect.propose_timeline` and `inspect.check_timeline` are now marked read-only, so a listening plugin may call them (`the_two_questions_only_read`).
- 5099655181: Without `overwrite`, the new design is saved only to a name nothing has at the moment it is written, so a file made during the rebuild stays (`a_file_made_meanwhile_is_not_replaced`).
- 5099655192: A rebuild to a file on a copy of the session now reads the part where it shows, during a drag or a pending move too, and so does the window (`a_part_moved_on_screen_only_is_read_where_it_shows`).
- 5099655199: The window's rows are renewed when the source changes, while typed values and Keep ticks stay with their dimension (`rebuild_as_timeline_measures_a_changed_body_again`).
- 5099655211: The window asks for a free tab before it takes the finished result, so the result is still there once a tab is closed (`rebuild_as_timeline_keeps_its_result_until_a_tab_is_free`).
- 5099655218: The host's command check now runs before the new design opens, from a script and from OK (`a_host_can_refuse_rebuild_as_timeline`).
- 5099655228: The mesh test now takes 24 cuts through the middles of the facets and expects the hand-derived 6·(1 − cos 7.5°) = 0.0513308 mm (`a_meshs_corners_and_cuts_show_how_well_it_holds_the_section`).
- 5099655237: A coordinate that is not finite refuses wherever it stands (`a_rim_with_no_number_in_it_is_refused`).
- 5099655163 (ATTRIBUTION) was already done.

## What ran

- cad-geom, all library tests: 1094 passed, 1 ignored. Clippy with `-D warnings` clean.
- solidcraft-engine, filters `timeline_rebuild compare length_field schema:: hostile control_pending plugin:: read_only file::`: 1359 passed, 5 ignored.
- solidcraft-ui-egui, filters `rebuild_timeline rebuild_as_timeline control_job copy_read_audit context_menu documents::`: 331 passed, 3 ignored, 1 failed. The failure is `break_link_runs_off_thread_with_relative_link_and_matches_window_run`, which also fails without this PR (reported as 44809).
- Clippy with `-D warnings` on solidcraft-engine and solidcraft-ui-egui, all targets: clean. `cargo fmt`: clean.
- `cargo xtask` lists, app-geometry, layers, mesh-decisions, ui-containers: clean.

## What did not run

- `cargo xtask ci` as a whole, the wasm build, and the app itself: this commit changes nothing visible.
