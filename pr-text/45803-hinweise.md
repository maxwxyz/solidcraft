# Review findings on PR 45803

Both were right and are fixed in `5f08eeef9a62674592a9bafa306fb126223f4779`, one commit on `2bab5deb9a5610ef695ac647ee4db65374823e68`.

## 5113538637 (`dim_view.rs`, `moved_away.rs`: one record for all waiting values)

Reply:

> Right: a second value entered while the first was still computing lost its label when the first one's outcome came in. Each waiting value now keeps its own record of where the points were, next to its operation number, so only its own outcome uses it; `a_value_that_waits_for_another_still_says_where_its_point_went` covers a first value that is applied and one that is refused.

## 5113538644 (`draw`: the label reaches over the free area)

Reply:

> Right: towards a corner the label reached up to 35 points over the edge of the free area. `Aabb2::label_towards` in `cad-geom` now places the label whole inside the area and the arrow clear of it, and leaves the arrow out where there is no room; `the_label_of_a_point_aslant_of_the_view_stays_beside_the_panels` covers lines that rise and fall.

## Evidence

- Before the fix both new window tests failed: the label was missing after the second value, and it ended at x = 1378 where the free area ends at 1343. With the fix both pass.
- The arrow did not need a new place after the label moves: the label only slides along the edge that the arrow points at, so the two stay apart. A `cad-geom` test checks this all the way round in steps of one degree.
- Picture: `44756-bilder/4-aslant.png`.
