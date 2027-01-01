# Answers to the review notes on PR 45817

Head before: `489ad2a55663b04eedc327c7271a3e126ea1ebce`. Head with the fixes: `4a8dbc726f37dd583f84b3f2e360a0289314a290`. `main` was not merged.

## Answers

**5114852799** (unresolved side hides a cavity): Fixed. A sample whose side the kernel does not tell now takes the side of a sample beside it, where one of the two balls that hold no face contains the other's centre. Where that settles nothing and a cavity of the reported size could still be there, the search is not `complete`. Tested with an oracle that leaves out the side, or everything, for all points in the cavity (not complete, was complete), and for every second point (found, complete). I know of no supported body that gives this pattern.

While checking this I also made three skips inside the search stricter. A place is now dropped as "no cavity of its own" only when the room between the samples is proved, not from the samples alone. One limit stays, and is now in the documentation: a space that counts as a cavity only because a ball of the asked width is held in it, by a place less than about 2 % narrower than that ball, can still be taken for an even passage. In a passage of 4.05 mm between walls with 3.99 mm holes it was found at 24 of 24 positions, at 4.02 mm at 8 of 24.

**5114852795** (verdict while the bounds straddle): Fixed. The verdict now comes from the bounds alone. Where they leave the threshold open, the opening is measured again up to two times, each time four times closer; if that does not settle it, the verdict is `Unknown`. The reported probe (3.9964 mm, 3.9955 mm over 0.1 mm, 4 mm asked) is now `TooNarrow`. Plain holes of 3.994, 3.9955, 3.9965, 3.998 and 4 mm are still decided; one of exactly 3.996 mm is `Unknown`. The upper bound for a chamber behind another one was also taken too low in one case, and is corrected.

**5114852783** (pick waits for the check): Confirmed and fixed. The search now runs on a copy of the body, as `surface_distances` does. Order of the faces and results are unchanged. The test fires a ray while a long search runs; without the fix it returns only after the search.

**5114852784** (failed worker shown as done): Fixed. A check that ended without a result is shown as failed, or as cancelled if it was.

**5114852777** (cancellation with mesh bodies only): Fixed. Cancellation is checked before each body and before the report is returned.

**5114852782** (race in the cancellation test): Fixed. The test holds the worker, cancels, then lets it go.

**5114852786** (target clipped in a narrow view): Fixed. The cavity target uses `frame_bounds`. The test checks that all marks are inside a view of 600×1366. The continuity target keeps its own path, which this PR does not change.

**5114852791** (size limit in the skill text): Done. The text names `smallest_cavity_mm` and says that smaller open cavities can be missing although `complete` and `passes` are true.

**5114852803** (weak assertions): Done. Outlines and rim must be closed circles of more than eight points, and the six reported faces must be the ones the middles of the six walls of the 5 to 25 mm void lie on.

**5114852780** (search on the page's own thread in the browser): Left as it is, because the other checks do the same in the web app. Interference runs its pairs on the calling thread there (`run_ordered` for wasm32 in `crates/engine/src/cmd/interference.rs`), Compare works without its timer thread (`within_time` in `crates/engine/src/cmd/compare.rs`), and the section box does its work at once (`Job::start` in `crates/ui-egui/src/dialogs/section_box.rs`). The worker of the web app evaluates edits ahead (`begin_deferred` in `crates/ui-egui/src/deferred.rs`), not checks. One difference: Interference stops after a time budget there, this search only after its limit of 3,000,000 points.

Sentence for the PR description (already in `pr-text/45016.md` under Limits):

> In the web app there is no thread to check on: as Interference and the other checks there, it runs on the page itself, which stands still until it is done.

## Changed expectations in kernel tests

None was loosened or given another value. `cavities_of_a_hollow_cube_have_the_width_of_its_hole` only asks for more (5114852803).

## Validation

Linux x86_64, at `4a8dbc726f37dd583f84b3f2e360a0289314a290`:

- `cargo test -p solidcore-kernel --lib query::`: 756 passed, four of them new: `the_bounds_decide_and_not_a_place_near_the_narrowest`, `points_without_a_side_hide_no_hollow`, `a_ball_held_between_thin_walls_is_listed`, `a_bound_past_a_second_place_holds_for_all_ways`.
- `cargo test -p solidcore-ops --test ops`, filters `cavit` and `surface_dist`: 7 passed.
- `cargo clippy --all-targets -- -D warnings` for `solidcore-kernel`, `solidcore-ops`, `solidcraft-kernel-solidcore`, `solidcraft-engine` and `solidcraft-ui-egui`: clean.
- `cargo check --target wasm32-unknown-unknown -p solidcraft-web`: builds.
- rustfmt, `check_panic_sites.py` against the old head, and `cargo xtask` `lists`, `layers`, `app-geometry`, `mesh-decisions`, `maths-copies`, `ui-containers`, `ui-modules` and `skills`: pass.

App tests, run just before one `clamp` in the search was written as `max` and `min` (same value, asked for by the panic-site check):

- `solidcraft-kernel-solidcore --lib`, filters `a_pick_does`, `material_at` and `surface_distances`: 3 passed.
- `solidcraft-engine`: `--test integration` 1211 passed, 9 failed (`sheet_3d_first::*`, listed in `tests/KNOWN_FAILING_TESTS`); `--lib` 1723 passed, 1 ignored.
- `solidcraft-ui-egui --lib`: 1414 passed, 3 ignored (cards, viewport, dialogs, menus, operations, tool register).

Tests shown to fail without their fix: the verdict and the missing side against the old search; the pick, the cancelled job, the outcome of a stopped check and the view of the target with each fix taken out. `a_ball_held_between_thin_walls_is_listed` also passes on the old search: it guards the skips. Not taken out: the corrected upper bound, whose test works from fixed numbers.

Run time of the search on a ball, a ring, a shell and a cone did not change noticeably.
