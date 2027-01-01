# Answers to the review notes on PR 45818

All twelve were checked against `f9002e98e4ae4959a59eca1bf4fe3a86a5bda75f`. All twelve were right and are fixed in `b410fd9d7dc9ae3951e054c3e38569a8eec9d0ca`.

**5114887233** Fixed. The axis of this command is now read where the shaft shows: in an exploded view, under a joint drag and under a motion preview, for an edge, a face and an origin axis. `about` of the properties commands keeps its placement. Test: `the_axis_is_found_where_the_shaft_shows`.

**5114887236** Fixed. The points along the axis, the arc and the cylinder round a slab are now in `cad-geom` (`about_line::place`, `about_line::slab`, `circle_points::arc_about`, `Groove::on_shoulder`). Cutting the slab out of the body and measuring it is one kernel call, `axis_reach`.

**5114887238** Fixed. The exclusion is gone. A batch's answer computed ahead is now kept with the moves it was computed for, and is dropped when those moves, a drag or a motion preview differ. This goes for all readings answered ahead. Test: `a_groove_check_ahead_is_taken_only_where_the_copy_read_it`.

**5114887240** Fixed. The dialog takes the point from `cad_geom::about_line::start_of`.

**5114887241** Fixed. Both copies keep the previewed poses and the drag, and a check is dropped when the parts show somewhere else. Test: `a_shaft_shown_elsewhere_is_checked_where_it_shows`, in the frame and off the window's thread.

**5114887243** Fixed. The whole check runs under its stop token, so the kernel ends it at its next look. Test: `a_check_no_longer_wanted_stops_in_the_kernel`.

**5114887247** Fixed by checking the whole way. The reply has a new `insert.travel_clearance` (`clear`, `blocked` or `unchecked`), measured on the exact solid over all of the floor the insert passes, and the same for the holder's shank. The dialog promises the whole floor only when both are clear. Otherwise it says that the insert fits here and that material in its way keeps it from covering the whole floor, or that this could not be checked. Tests: `the_whole_floor_is_promised_only_where_the_way_is_clear`, once for the command and once for the dialog, each with a block beside a clear middle and with a shank that meets the shoulders on the way.

**5114887251** Confirmed with a STEP file and fixed. An edge circle 0.00002 mm or more off its cylinder is imported with a tolerance of its own, and the valid groove was refused. The pieces now meet within the tolerance of the faces' edges. I did not use the body's tolerance: it stays at 0.00002 mm in such a file and does not cover the gap. Tests: `faces_that_meet_within_an_imported_edges_tolerance_are_one_groove` with a changed STEP file, and `faces_that_meet_within_their_slack_are_one_groove`.

**5114887254** Fixed. One visited flag for each piece; which piece wins is unchanged. The effect on run time was not measured.

**5114887256** Fixed. The corner's allowance now comes from everything of the corner that stands above the floor, so a dip below the floor no longer clears what follows it. Your numbers are the test: `a_dip_below_the_floor_does_not_clear_the_corner_past_it` gives 0.1 mm for the 2.8 mm insert.

**5114887259** Fixed. `only_face` copies only the vertices its triangles use. Test: `one_face_alone_keeps_its_triangles_and_corners`.

**5114887260** Fixed. `farthest_from_axis` uses `line_unit_direction`.

Found while fixing these: an insert as wide as the flat part of the floor, between root rounds, was told to move 0 mm to cover the floor. It now says that it covers it. Test: `an_insert_as_wide_as_the_flat_floor_covers_it`.

Changed test: `one_face_alone_keeps_its_triangles_and_corners`, which this pull request added, expected a copy with the whole body's corners. It now expects only those of the face, which is what 5114887259 asks for. No test from before this pull request was changed.

## Tests

- `cad-geom`: `turned_groove` 10 passed (3 new), `about_line` and `circle_points` passed (2 new). `cad-mesh`: `one_face` 1 passed. `solidcore-ops`: `farthest_from` 6 passed.
- `solidcraft-engine`, integration tests: `groove_insert` 15 passed (3 new), `machinability` 21, `unit::schema` 901, `coverage` 13, `hostile` 40.
- `solidcraft-ui-egui`, library tests: `groove` 12 passed (5 new), `dialogs_assembly` 354, `control_job` 44, `measure` 170, `i18n` 191, `locale` 6.

Also clean on that commit: `cargo clippy` with `-D warnings` (`--all-targets` for `cad-geom`, `cad-mesh`, `solidcore-ops`, the kernel crates, `solidcraft-feature-fabrication` and `solidcraft-ui-egui`; the library and the integration tests for `solidcraft-engine`, whose unit tests need more than 15 GB of memory), `cargo check` for wasm32, `cargo fmt`, and `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-containers`, `ui-modules`, `ui-text-ids`, `raw-files`, `skills` and `i18n --check`.

Not run: the unit tests of `solidcraft-engine` and the full test suite.

With each behaviour put back to what it was, and the rest left as it is, these fail: two of the new tests in `turned_groove`, the three in the engine and the five in the UI crate. Not tried that way: 5114887259, 5114887254 and 5114887260 (the last two change no result), and the moves of points into `cad-geom`.
