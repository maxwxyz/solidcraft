# Report: eight review findings on pull request 44799 (Continuity Analysis, #44727)

Head of the work: `ba2af2545893113f8ab1ed9d428063539f7658f8`, nine commits on top of the pull request's head `25a61bee7a6e0e183430f6aad0e87f930f8d258e`. It is reachable only from `claude/epic-knuth-ltkfk1`. Nothing was pushed to the pull request's branch, `main` was not merged, and nothing was written on GitHub.

## Findings

All eight were right. "Without the fix" means that the fix was taken out again and the named test failed.

| | Finding | Result | Test |
|---|---|---|---|
| 1 | 5106480098, the gallery does not compile | Fixed in `e5bc003e69`. The page sets `tip` and `selected`. A click on a row picks it, and the page shows it picked. The other places that make a `DetailFinding` (`viewport_details.rs`, `viewport_status_fixture.rs`) set both already. This was missed because only the engine and the window were built after the fields were added. | `a_click_on_a_finding_of_the_details_card_picks_its_row`. The gallery compiles again. |
| 2 | 5106480076, a seam between two bodies that cannot be measured is also listed as open | Fixed in `177166c5cc`, from solidcore to the window. The two edges have a partner, so nothing of the part they run along is open. The reply names the pair in `unmeasured_seams`, the list shows it as "Not measured" with both bodies and without a warning, and a click selects the faces on both sides. | `a_seam_no_station_of_which_measures_is_not_open` (solidcore), `a_seam_between_two_bodies_not_measured_is_a_row_of_both` (engine), `a_seam_between_bodies_not_measured_is_listed_without_a_warning` (window): each fails without its part of the fix. `a_seam_between_two_bodies_without_derivatives_is_named_and_not_open` checks the adapter with a real edge of that kind. |
| 3 | 5106480083, `add` drops other pairs of edges of the same two bodies | Fixed in `ba2af25458`. Only what lies along the edges looked at now is replaced: seams, open pieces and pairs not measured. An added measurement of one body keeps the pairs between two bodies. The tool pins only the open pieces of its last measurement. | `continuity_between_other_edges_of_the_same_bodies_keeps_the_first_ones` and `only_the_last_measurements_open_pieces_are_pinned`, both fail without the fix |
| 4 | 5106480086, curves read for an edge picked by its index | Fixed in `81b496b192`. The curves are read for the first point pick only. | `an_edge_picked_by_its_index_reads_no_curve`, fails without the fix |
| 5 | 5106480091, two labels on each other | Fixed in `c0f1216765`. The label of the picked row stands for the one pinned at the same place. | `a_picked_seam_has_one_label_where_its_number_is_pinned`, fails without the fix |
| 6 | 5106480105, small gap limits read as zero in metres | Fixed in `6ed8163835`. The field goes to twelve places, then to a power of ten: `0.000000001 m`, `1.00e-13 m`. Other length fields are unchanged. | `a_small_gap_limit_is_shown_as_it_is`, fails without the fix |
| 7 | 5106480112, the query for shared edges refuses an edge a little longer than the shared one | Fixed in `1941a4ba69`. That query asks whether the whole edge lies within the reach, the seam between two bodies asks for a run along each other. Which one is meant is now an argument, and the query for shared edges behaves as before #40234. | `a_free_edge_a_little_longer_than_the_shared_one_lies_along_it_within_the_reach`, fails without the fix |
| 8 | 5106480118, the open length depends on the order of runs that end at one place | Fixed in `c585d3e26a`. The part that goes on farthest beside the edge counts. | `the_part_left_over_takes_the_farthest_of_the_parts_that_end_there`, fails without the fix, once for each end |

Findings 2, 3, 7 and 8 are about code that came with #40234. If #40234 is merged first, it has these faults until this pull request follows, unless the fixes go there too. Finding 4 came with the merge of #40234 into this branch and is not in #40234.

`7c2be8b96d` holds the test for finding 6. The commits were not compiled one by one; the head was.

## Lines to change in the text of the pull request

**Change**, the bullet "What could not be measured is not a failure" gets a last sentence:

> Between two bodies too: edges that run along each other where a face has no derivatives are listed as "Not measured" with both bodies, and are no longer listed as open.

**Change**, the bullet "Gap" gets, after its first sentence:

> In a design in metres it goes to twelve decimal places, and below that it is written as a power of ten.

**Change**, two new bullets after "Changing the stations":

> - Adding a measurement between two bodies replaces only what was found along the same edges. Before, every seam between the same two bodies was dropped.
> - Where the picked seam is limited, its label stands for the number the tool pinned there.

**Change**, the paragraph on `inspect.continuity`: "for each body `unmeasured_edges`" becomes "for each body `unmeasured_edges`, and between two bodies `unmeasured_seams`". The sentence "Nothing it answered before changed." is no longer true and becomes:

> One answer changed: between two bodies, edges that run along each other but cannot be measured are no longer in `open`. `summary.unmeasured` still counts them, and `summary.worst` is still `open` while there is one.

**Validation**: replace the numbers and the commit by those below.

## What ran

The tests ran on the code of the head before it was split into commits. After them, only the help text of the command, a comment in solidcore and line breaks changed. Everything under Clippy and `xtask` ran at the head itself (Linux).

- `ui-kit-gallery`: 10 tests passed, one of them new.
- `solidcraft-ui-kit`: 872 passed, the whole library. `solidcraft-look`: 25 passed.
- `solidcraft-ui-egui`: 590 passed, 3 ignored by the project: the tests of Continuity Analysis, of the details cards, of the view's layout and overlays, and of the languages. A third new test was written after that run and passed with the 22 others of Continuity Analysis.
- `solidcraft-engine`: 581 passed, 0 failed: the tests of the analysis command, of the status items and their details, and of the command schemas. Two are new. One was extended after that run and passed with the 73 others of `surface_analysis`.
- `solidcraft-kernel-solidcore`, the tests that match continuity or curvature, and the new one for the index pick: 51 passed, 1 failed. The one that failed, `the_box_corner_g2_patch_is_a_closed_solid_curvature_continuous_to_its_neighbours`, is in `tests/KNOWN_FAILING_TESTS`. Two are new.
- solidcore: 18 tests of `solidcore-ops --test ops` and 2 of its library that match continuity, and 63 of `solidcore-kernel` that match proximity, shared edges or continuity: passed. Three are new.
- The fixes taken out again, one at a time, 15 times in all: a test named above failed every time.
- Clippy with `-D warnings` and all targets: `ui-kit-gallery`, `solidcraft-ui-kit`, `solidcraft-ui-kit-macros`, `solidcraft-look`, `solidcraft-kernel-api`, `solidcraft-kernel`, `solidcraft-kernel-solidcore` and the app `solidcraft`: clean. These are all the packages that name the UI kit in their manifest, except the two below, and the ones changed.
- `solidcraft-engine` and `solidcraft-ui-egui`: the libraries are clean with all lints. Every test file compiled, in three parts for each crate, because one pass needs more memory than this machine has: 885 files with 20717 tests, and 493 files with 13743 tests. The lints for unused code were off for these parts.
- solidcore: Clippy with `-D warnings` for `solidcore-ops` and `solidcore-kernel` with their tests: clean.
- `cargo xtask` `fmt --check`, `lists`, `app-geometry`, `mesh-decisions`, `ui-containers`, `ui-modules` and `assets`: no new findings. `layers` names one, `solidcraft-design-preview` depending on `solidcraft-format`. No manifest differs from the pull request's head, so it is not from here.

## What did not run

- The full test suites, `cargo xtask ci`, `cargo xtask wasm`, `cargo xtask kernel-cases`, Windows and macOS. `solidcraft-web` was not built.
- The app was not started again, and there are no new pictures. The pictures in the pull request still show what they showed: nothing in them changed.
- A design with an edge without derivatives between two bodies was not at hand, and SolidCraft's own commands make none. The tests of solidcore and of the adapter build such an edge. Those of the engine and the window make the row with the function the command uses.
