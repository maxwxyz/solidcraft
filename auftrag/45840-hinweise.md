# Review notes on 45840

## 5117111903 · assets/locales/pending/rebuild-as-steps.json:1

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Add attribution rows for both new locale files.**

This file and `assets/locales/pending/rebuild-as-timeline.json` have no attribution rows. As per coding guidelines, “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.” Add pending rows for both files.

## 5117111905 · assets/locales/pending/rebuild-straight-part.json:78

** Minor** · **Functional Correctness** · **Quick win**

**Limit the mesh claim to the measurements made.**

The section check samples endpoints and midpoints of intersected triangle segments; it does not bound the whole mesh (solidcore/crates/cad-geom/src/prism.rs:1106-1129). Its percentage is a section-length ratio, not proved profile coverage. Describe these as sampled section measurements, and update the translations too.

## 5117111909 · crates/engine/src/cmd/timeline_rebuild.rs:497

** Minor** · **Data Integrity & Integration** · **Quick win**

**Check the embedded plan digest even when `digest` is supplied.**

If the caller supplies the current top-level `digest` with a stale saved plan, `or` selects the top-level value. The stale `plan.source.digest` is never checked, and the plan reaches replay instead of receiving the required stale-plan refusal.

Check both supplied digests, or reject conflicting values. The later geometry comparison does not replace proposal invalidation.

## 5117111914 · crates/engine/src/cmd/timeline_rebuild.rs:892

** Minor** · **Functional Correctness** · **Quick win**

**Retain and use the generated parameter-name mapping.**

With `onto`, an existing parameter named `pocket_1_depth` makes `names_in` allocate `pocket_1_depth_2` for the inferred pocket (`crates/engine/src/cmd/timeline_rebuild.rs:1065-1067`). `build` uses that mapped name, but this trial changes the existing `pocket_1_depth` instead. The trial therefore edits the retained parameter in its scratch design, not the inferred pocket.

`rebuilt` also returns the unmapped IDs in `parameters` (`crates/engine/src/cmd/timeline_rebuild.rs:239`). Keep the mapping in `Made` and use it for trial changes and the returned parameter names.

## 5117111917 · crates/engine/src/cmd/timeline_rebuild/play.rs:358

** Trivial** · **Maintainability & Code Quality** · **Quick win**

**Move the sagitta-to-angle calculation into `cad-geom`.**

This computes a geometric angle in the application command layer. Add the calculation to `Region` or an open-maths helper, with its boundary tests. The engine can then associate the result with a dimension and convert it to display units.

As per path instructions, “SolidCraft is a consumer of solidcore” and “computes no geometry.”

## 5117111924 · crates/engine/src/cmd/timeline_rebuild/play.rs:420

** Minor** · **Functional Correctness** · **Quick win**

**Trial edits skip kept reference dimensions on feature-mode straight blanks.**

A feature-mode straight blank can have a non-driving dimension, such as `width_straight`. That dimension follows from the driving dimensions. `keep` accepts its id, but the trial checks only driving dimensions. If an edit to a driving dimension changes the kept reference dimension, its id is not added to `broken`. Its before and after values are not reported either. The straight-profile path applies the check to all kept dimensions, so the two paths behave differently.

For a feature-mode body, a non-driving id in `keep` must either be measured and named in `broken` when it changes, or be refused with an error when the trial is requested. Do not accept it silently.

Step by step
1. The user keeps `width_straight`, a non-driving dimension, and edits a driving dimension. (crates/engine/src/cmd/timeline_rebuild.rs:894-898)
2. The feature-step path passes the trial to `own.tried`. (crates/engine/src/cmd/timeline_rebuild.rs:911-912)
3. **The keep loop covers only driving dimensions.** (crates/engine/src/cmd/timeline_rebuild/play.rs:420-430)
4. Measured values come only from plan entries, and non-driving dimensions have none. (crates/engine/src/cmd/timeline_rebuild/play.rs:93; crates/engine/src/cmd/timeline_rebuild/play.rs:367-383)

**Expected** — A changed kept dimension is named in `broken`, or the request is refused.

**From code** — The changed value is neither checked nor reported.

## 5117111928 · crates/engine/src/cmd/timeline_rebuild/play.rs:428

** Minor** · **Functional Correctness** · **Quick win**

**Check that a trial produces the requested dimension value.**

A supplied plan can retain a measured `pocket_1_depth` dimension but replace its command’s distance expression with the original literal depth, such as `3`. The initial replay still matches. A trial setting that dimension to `5` then leaves the pocket at `3`, but this path reports the measurement without setting `why`.

The non-feature trial path rejects this discrepancy (`crates/engine/src/cmd/timeline_rebuild.rs:932-934`). Apply the same requested-versus-measured check here when the dimension has a measurement.

## 5117111932 · crates/engine/src/cmd/timeline_rebuild/play.rs:493

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Confine same-design replay to the reconstruction output.** When accepting a supplied plan into the current design, replay executes modeling commands against the destination session. Component creation alone does not constrain explicitly targeted operations to new bodies. Checking the rebuilt body and total body count cannot establish that existing bodies were left unchanged. Keep replay isolated and commit only the verified reconstruction, or enforce an output-only mutation scope transactionally. Verify that existing bodies and their history remain unchanged on both success and refusal.

## 5117111939 · crates/engine/src/cmd/timeline_rebuild/steps.rs:1233

** Trivial** · **Maintainability & Code Quality** · **Heavy lift**

**Move profile-side geometry into `cad-geom`.**

`low_side` computes coordinate extrema, distances, and geometric flatness thresholds in the application layer. `Writer::straight` also subtracts profile coordinates to classify sides (`crates/engine/src/cmd/timeline_rebuild/steps.rs:601-606`).

Put these geometric queries in the profile/open-maths layer and return the selected side or face. Keep the conversion to `PlanPlace` in the engine. This gives the geometric classifications one implementation and one test location.

As per path instructions, “SolidCraft is a consumer of solidcore” and “computes no geometry.”

## 5117111945 · crates/engine/src/cmd/timeline_rebuild/straight.rs:257

** Minor** · **Maintainability & Code Quality** · **Low value**

**Move coordinate calculations into `cad-geom`.**

Line 257 constructs the extrusion endpoint. Line 368 translates profile coordinates before sketch commands consume them. Add these operations to the profile or placement API in `solidcore/`. Keep command generation here.

As per path instructions, “Flag any new geometric computation here”.

Also applies to: 368-368

## 5117111951 · crates/engine/tests/unit/cmd/timeline_rebuild_steps_tests.rs:278

** Minor** · **Functional Correctness** · **Quick win**

**Require the trial to report the moved hole.**

The fixture places the hole at X = 12, and the trial requests X = 13. An empty `moved` array passes `all()`. The preceding volume and protected-dimension assertions also pass when only the hole position changes. Thus, omitting the hole from the change report would pass this test.

Assert that `moved` is nonempty before checking that every entry belongs to `hole_1`.

## 5117111957 · crates/engine/tests/unit/cmd/timeline_rebuild_tests.rs:712

** Minor** · **Functional Correctness** · **Quick win**

**Check the dimension count before using `zip`.**

If `tried["dimensions"]` is empty or truncated, this assertion still passes. `zip` stops at the shorter list, and `all` returns true for an empty iterator. The assertions for `moved` and `broken` do not check the dimension list. Assert that `after.len()` is five before comparing its values.

## 5117111961 · crates/ui-egui/src/dialogs.rs:1496

** Minor** · **Data Integrity & Integration** · **Quick win**

**"This design" can commit a result that was not checked at the shown placement.**

When a joint drag or play preview moves a body, the dialog reads and checks the body where it shows. On the desktop background path, OK for "This design" computes the command on a copy that drops `pending_poses` and `drag_preview`. The command does not receive a digest of the checked proposal. It re-plans against the stored pose, so the result can be refused or built at the stored pose rather than the checked pose. The synchronous path (`apply_off_thread` unset) keeps the preview and can produce a different result for the same dialog.

Make OK commit the result that the dialog checked. Either pass the checked placement into the computation, or refuse OK while a preview changes the placement, and keep the dialog's readiness gate consistent with what is committed.

## 5117111965 · solidcore/crates/cad-geom/src/blank.rs:122

** Minor** · **Functional Correctness** · **Quick win**

**Apply the documented angular bound when matching directions.**

`ONE_WAY` specifies a cross-product tolerance of `1e-9`, but this dot-product test accepts angles up to approximately `4.47e-5` radians.

With an identity blank and `out=(sin(1e-5), 0, cos(1e-5))`, `sheet` selects the +Z axes instead of preserving `out` (solidcore/crates/cad-geom/src/blank.rs:103-109). A Rust probe confirmed this result. The hole writer passes the bore direction into this operation (crates/engine/src/cmd/timeline_rebuild/steps.rs:910-920). Over a 2,000 mm bore, the direction error produces approximately 0.02 mm of lateral displacement. The later comparison can reject the replay rather than provide a matching timeline.

Require a positive dot product and the intended cross-product bound. Add a regression test for a slightly tilted direction.

## 5117111968 · solidcore/crates/cad-geom/src/blank.rs:154

** Minor** · ** Potential issue** · **Heavy lift**

**Derive the start plane from the trimmed bore mouth.** For an oblique blind bore opening on cylindrical stock, `steps.rs:913-920` uses `crest` to place the drilling plane. Moving the stored axis point along the cylinder changes that plane without changing the part. Even with a canonical axis point, adding the full radius is not the projected radial reach along an oblique direction. Use the actual mouth geometry to establish the start and measure depth from that same plane, or leave the bore unresolved if those measurements are unavailable. Test equivalent cylinders with different stored axis points.

## 5117111970 · solidcore/crates/cad-geom/src/circle_points.rs:556

** Minor** · **Functional Correctness** · **Quick win**

**Do not fix the fitted radius and phase to the first point.**

With `tol = 1e-6`, consider:
`[(10.00000075,0), (0,9.99999925), (-10,0), (0,-10)]`.

Each point is within `0.75 * tol` of an evenly spaced position on the radius-10 circle. The current calculation rejects this order, but accepts the cyclic order that starts at `(-10,0)`. An isolated extraction of this function reproduced both results.

Thus circular-pattern recognition can disappear solely because face enumeration changes. Estimate the ring from all points, then validate each point against the unchanged tolerance. Add this permutation regression.

## 5117111974 · solidcore/crates/cad-geom/src/peel.rs:563

** Minor** · **Functional Correctness** · **Quick win**

**Do not merge holes whose seat prevents one forward drilling interval.**

For a bracket with an upper bore at `z = 8..10` and a lower bore at `z = 0..2`, place the counterbore on the lower wall’s upper face. This guard merges both bores. The resulting hole starts at `z = 2` and points downward, while its `faces` also claim the upper bore behind that start plane.

An isolated module probe reproduced this result in both face orders. Correcting the depth calculation does not correct this direction mismatch. Keep these holes separate unless the selected mouth, seat, and direction can represent every merged stretch.

## 5117111976 · solidcore/crates/cad-geom/src/peel.rs:576

** Minor** · **Functional Correctness** · **Quick win**

**Preserve both stretches when the merged hole changes direction.**

Consider an upper bore from `z = 8` to `10` and a coaxial lower bore from `z = 0` to `2`, with its counterbore opening at `z = 0`. When the upper bore is processed first, replacing it with the upward-facing lower hole produces `depth = 8`, not `10`. Reversing the face order produces `depth = 10`.

The flipped branch loses the original stretch’s extent. Project both stretches’ endpoints into the selected axis before calculating the merged depth. Otherwise, choosing the offered Distance end condition uses the short depth and fails replay verification.

## 5117111982 · solidcore/crates/cad-geom/src/prism_rules.rs:355

** Minor** · **Functional Correctness** · **Quick win**

**Select the actual outermost side for an overall dimension.**

For the outline `(0,0) → (999.9995,0) → (999.9995,10) → (1000,10) → (1000,20) → (0,20)`, the relative tie admits both right walls. It selects the earlier wall at `x = 999.9995`, but assigns the overall width of `1000` to it. The separate outer wall also receives `X = 1000`, which collapses the step during replay.

An isolated module probe reproduced this selection. Increasing the step from `0.0005` to `0.002` selects the correct wall. The smaller step remains larger than the supported explicit tolerance of `0.0001` mm.

Limit tie-breaking to sides that represent the measured extreme within the requested length tolerance.

## 5117111984 · solidcore/crates/cad-geom/src/prism.rs:83

** Minor** · **Functional Correctness** · **Quick win**

**Run ordering can become inconsistent near the area tolerance.**

`suggest_runs` compares shares with `tol.area` and treats near-equal shares as equal. That test is not transitive. Three runs whose shares are each within `tol.area` of the next, but not of the first, form a cycle. Example: shares `0.800000`, `0.8000075`, and `0.800015` with end areas `300`, `200`, and `100`, at `tol.area = 1e-5`. The resulting order depends on the sort algorithm and the input order. The suggested default run can therefore change without a geometry change. On the pinned Rust toolchain, `sort_by` may also panic when the comparator is not a total order.

Make the run ordering a total order with a deterministic result for every input. Group near-equal shares in a way that does not depend on pairwise comparisons, or sort by a total key, and keep the tie-break by end area.

## 5117111987 · solidcore/crates/cad-geom/src/prism.rs:1073

** Minor** · ** Potential issue** · **Quick win**

**Require actual mesh support for every fitted arc.** With no matching corners, a short arc gets a gap equal to its sweep, so arcs of 30° or less can pass `Support::enough()` with zero evidence. Require a nonzero supporting corner count in addition to the gap check, and add a regression for a short arc with no matching corners. The independent replay comparison should remain in place.

## 5117111994 · solidcore/crates/cad-geom/src/repeats.rs:75

** Minor** · **Functional Correctness** · **Quick win**

**Use a reference point that does not depend on edge sampling.**

Adding a point on an existing edge changes this average without changing the piece. For three translated square rims, the averages can change from `(1,1), (11,1), (21,1)` to `(1,1), (10.8,1), (21,1)` when only the middle rim gains a sample. `in_rows` then rejects the row at `near = 0.02`.

The source reader appends samples separately for each edge (`crates/engine/src/cmd/timeline_rebuild.rs:406-413`), so different edge splits can cause this case. Identical repeated pockets can lose their pattern option. Use a geometric reference that remains stable when an edge gains samples.

## 5117111997 · solidcore/crates/cad-geom/src/shell.rs:459

** Minor** · **Functional Correctness** · **Heavy lift**

**Respect spherical face trims in `holds`.**

A sphere has no `axis()`, so this branch accepts every point on its support sphere.

An isolated probe of this source used a closed unit spherical cap at `z >= 0.8`. The south pole incorrectly passed `holds`. Consequently, `bounds()` returned `[-1,1]` on every axis instead of `x/y = [-0.6,0.6]` and `z = [0.8,1]`.

Trial edits report these bounds directly as the envelope (`crates/engine/src/cmd/timeline_rebuild/play.rs:442-448`). Check membership within the spherical face’s trims before accepting the point.

## 5117111999 · solidcore/crates/solidcore-blend/src/blend/fillet_removal/ring.rs:1268

** Minor** · **Maintainability & Code Quality** · **Poor tradeoff**

**Decide support continuation before running the intersection.**

The new tangent-ring path first attempts intersection on the original domains. After failure, it opens the supports and repeats the intersection. This makes solver failure select the construction instead of the geometry.

Determine whether continuation is required from the section and support domains first. Then run the selected intersection once.

As per coding guidelines, “Events, not try/catch trains” and “never attempt one construction, catch its failure and try the next.”

Also applies to: 1281-1281

## 5117112006 · solidcore/crates/solidcore-blend/src/blend/fillet_removal/ring.rs:1278

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve the support-opening error.**

If `continue_cylinder` returns `ExtensionDeviates`, this arm discards that cause and returns the earlier `TangentSurfacesDoNotMeet` refusal instead. Other non-cancellation failures also lose their cause and classification.

Separate `Ok(false)` from `Err(e)`. Propagate `e`, or chain it while preserving its class.

As per coding guidelines, “A site that catches another routine’s error chains that error as its cause,” and a catch-all must not merge an error with an empty result.

## 5117112013 · solidcore/crates/solidcore-ops/src/face_surface.rs:455

** Minor** · **Maintainability & Code Quality** · **Low value**

**Compute the cone’s half-angle in the kernel.**

This inverse trigonometric operation derives a geometric quantity from the recognised surface inside ops. Delegating `cone_apex` does not move this remaining calculation out of ops.

Have the kernel return the canonical cone parameters, including `half_angle`. Keep this layer responsible for conversion and sequencing.

As per path instructions, ops “never computes a geometric quantity itself”; the calculation must be provided through a kernel call.

