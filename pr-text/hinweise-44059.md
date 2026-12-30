# Review findings on pull request 44059, head `3f675f0ff8ed70fc583cb9d590ffbdc588a0873b`

The text below is the review bot's, unverified. Check each point in the code before changing anything.

## 5098028911, crates/doc/src/eval_surface.rs:4954

** Major** · **Functional Correctness** · **Quick win**

**Do not transform the sketch direction twice.**

When `shown_pick` is true, this call receives an already framed state. The sketch branch of `line_direction` frames that state again. The offset then follows a different direction from the selected line.

Step by step

1. Create a body and an X-directed sketch line in a component rotated 90° about Z. Create the changing offset in the root component. The command enables `shown_pick` for the placed source (crates/engine/src/cmd/surface.rs:908-928).
2. `from_shown` moves the sketch plane into root coordinates. Its line now points along +Y (crates/doc/src/eval_surface.rs:3977-3978, crates/doc/src/eval.rs:47102-47110).
3. **The call on Line 4954 delegates to a helper that frames the sketch again.** The sketch branch calls `construction_state`; in root coordinates, that places the sketch again (crates/doc/src/eval_more.rs:887, crates/doc/src/eval.rs:46249-46255, crates/doc/src/eval.rs:47585-47599).

Expected: the distance changes along +Y, matching the shown line.

From code: it changes along −X. With an identity placement, the extra transform has no effect.

Resolve the sketch direction once from the original state, or make this path explicitly accept an already framed state. Test the selected line against an equivalent direction vector.

## 5098028934, crates/doc/src/pick_distances.rs:524

** Major** · **Data Integrity & Integration** · **Quick win**

**Check saved units before retaining a recorded course.**

For example, pass `timeline.add` an offset with `distance: "2 mm"`, an end distance of `"1/4"`, and `saved_with.inputs.units: "in"` into a millimetre design. Both saved start distances still match. However, the end distance changes from 6.35 mm to 0.25 mm.

The caller removes the note before loading its temporary design (crates/engine/src/cmd/script.rs:314-337). This branch then calls only `settle_one`, which checks the start expression and clears the note. It never runs the unit comparison in `read_otherwise` (crates/doc/src/pick_distances.rs:468-492). Thus, normal file loading drops this stale course with a warning, but recorded-feature insertion silently retains it.

Pass the destination evaluation context into settlement. Before clearing the note, preserve or reject the course using the same saved-unit check as normal loading.

## 5098028960, crates/ui-egui/src/dialogs_offset_changing.rs:83

** Major** · **Data Integrity & Integration** · **Quick win**

**Preserve valid saved station positions when the dialog opens.**

A command-created station at 0.005 or 0.995 is valid, but this control silently moves it to 0.01 or 0.99. Confirming the unchanged dialog can therefore save a different distance profile.

Step by step

1. `restore` loads the saved intermediate positions. (crates/ui-egui/src/dialogs_offset_changing.rs:155-158)
2. **Rendering clamps the existing positions.** `Numeric::Number` calls `number_field`, which enables existing-value clamping. (crates/ui-egui/src/tool_form/numeric.rs:12, crates/ui-kit/src/fields.rs:3248-3249)
3. The widget writes the clamped value without user interaction. (vendor/egui/crates/egui/src/widgets/drag_value.rs:508-519)
4. The dialog stores and sends the altered positions. (crates/ui-egui/src/dialogs_offset_changing.rs:106, crates/ui-egui/src/dialogs_offset_changing.rs:143-148)

Expected: Opening and confirming an unchanged feature preserves its positions.

From code: Endpoint-adjacent positions change during rendering.

Support the full permitted interval and validate endpoint exclusion separately.

## 5098028996, solidcore/crates/solidcore-offset/src/offset/offset_executive/varying.rs:92

** Major** · **Data Integrity & Integration** · **Heavy lift**

**Preserve the changing-offset definition and its certified bound.**

Both branches discard `CertifiedOffset::bound` and construct a bare B-spline. `Surface::from(BSplineSurface)` calls `Surface::new`, which sets `definition: None` and `fitted_net: false` (`solidcore/crates/solidcore-kernel/src/surface/surface/p2.rs:1305-1307`, `solidcore/crates/solidcore-kernel/src/surface/surface/p2.rs:1455-1468`).

This has a concrete reader consequence: `Surface::certified_bound()` reports zero for the returned approximation because no definition remains (`solidcore/crates/solidcore-kernel/src/surface/surface/p2.rs:1606-1609`). Point evaluation also reads the B-spline directly (`solidcore/crates/solidcore-kernel/src/surface/surface/p2.rs:3051-3055`). A later offset therefore uses that approximation as its base, rather than the changing-offset definition.

Store the base, distance course, parameter map, and bound with the result. Restore and certify that definition when reading it.

As per coding guidelines: “Its B-spline B is a certified approximation of S, never the truth,” and “Records are files.”

Also applies to: 150-150

## 5098029003, solidcore/crates/solidcore-offset/src/offset/offset_executive/varying.rs:221

** Major** · **Functional Correctness** · **Heavy lift**

**Build the changing offset from the input definition, not its net.**

For a procedural round, `with_nurb` explicitly returns `ProceduralBlend::net()` (`solidcore/crates/solidcore-kernel/src/topology/brep/p3.rs:6700-6705`). That net may differ from the definition by the stored `ProceduralBlend::bound()`. This path ignores that bound and uses the net for the distance, normals, fold test, and fit.

For example, a non-analytic G1 round between spline supports has a definition distinct from its approximation. The constant-offset path preserves that definition through `create_offset_surface` and its definition-aware dispatch (`solidcore/crates/solidcore-kernel/src/surface/surface/p1.rs:2737-2747`, `solidcore/crates/solidcore-kernel/src/surface/surface/p1.rs:2848-2853`). The new path instead computes `B + d(B)n_B`. Even a zero-distance run returns the extracted net, not the original definition.

Evaluate and certify against the stored definition. Return a typed refusal for unsupported definitions.

As per path instructions: “A face's offset is the offset of its definition S, never of its net B.”

## 5098028897, crates/doc/src/clipboard.rs:1142

** Minor** · **Functional Correctness** · **Heavy lift**

**Include external sketch guides in the copy plan.**

When a changing offset belongs to the copied component but its sketch-line guide belongs to another component, the copy plan omits the sketch. This remap then leaves its original ID unchanged. In a destination without that sketch, the copied offset fails and the paste is refused.

The shared dependency collector uses `referenced_features`, which does not include sketch-curve object references (crates/engine/src/cmd/component_clone_external.rs:152-161, crates/doc/src/walk.rs:690-704). Include the guide in copy dependency discovery before remapping it.

## 5098028907, crates/doc/src/construct.rs:1549

** Minor** · **Functional Correctness** · **Quick win**

**Straight seams at a rim junction can take the edge-guide path.**

`curved_edge` tests straightness on the supporting edge, but it builds the guide from the picked edge. At a junction, `locate_supporting_edge` substitutes the circular rim for a straight seam. The test therefore sees a curved edge, and the guide is computed on the seam. The function documents `None` for a straight edge, so an offset along such a seam can use the edge guide instead of the seam's straight direction. The two differ beyond the seam's ends. The trigger is narrow: the pick must lie within about `1e-6` of the body size from the junction.

The fix must make the offset use the picked seam's straight direction in this case. Returning `None` from `curved_edge` alone is not enough. `line_direction` resolves the same reference through `straight_line`, which calls `supporting_edge` and reaches the rim again. That call refuses the rim as not straight. Keep the rim substitution for axis and centre references, and resolve the picked seam on the offset path.

Step by step

1. The user names a straight seam and picks it within about `1e-6` of its junction with a circular rim. (crates/doc/src/name_lookup.rs:1034-1047)
2. `supporting_edge` returns the rim, because `locate_supporting_edge` substitutes it. (crates/doc/src/construct.rs:629-636)
3. **The straightness test runs on the curved rim, so `curved_edge` does not return `None`.** (crates/doc/src/construct.rs:1548-1549)
4. `edge_pick` returns the named seam, and `kernel::edge_guide` returns spans for its B-spline form. (crates/doc/src/construct.rs:1553-1554; solidcore/crates/solidcore-kernel/src/topology/edge.rs:700-709; solidcore/crates/solidcore-ops/src/offset_along.rs:317-332)
5. **The offset takes the `Edge` path rather than the straight direction.** (crates/doc/src/eval_surface.rs:4949-4952)

**Expected** — A straight picked edge returns `None`, so the offset uses the seam's straight direction.

**From code** — The straightness test reads the rim, but the guide is computed from the seam.

## 5098028919, crates/doc/src/eval.rs:13869

** Minor** · **Functional Correctness** · **Quick win**

**Resolve saved face names before calculating marks.**

Feature evaluation resolves named face points against the upstream body (`crates/doc/src/eval.rs:15129-15145`). This call instead passes the stored feature unchanged.

For example, save a changing offset on a box’s top face, then increase the box height enough that the saved pick exceeds the picking tolerance. The offset follows its named top face, but mark calculation uses the old point. Face selection then fails (`crates/doc/src/eval_surface.rs:4906-4907`), and the preview silently omits the labels (`crates/ui-egui/src/preview.rs:1966-1973`).

Apply the same named-face resolution before calling `surface::offset_marks`. Add a regression test that changes the upstream height before requesting marks.

## 5098028945, crates/engine/src/cmd/surface.rs:118

** Minor** · **Functional Correctness** · **Quick win**

**Limit the plane/cone guarantee to linear direction laws.**

The help says a flat face stays flat for every changing offset. However, `smooth: true` with `at: [[0,2],[0.5,8],[1,4]]` creates a nonlinear distance law. Its normal offset of a plane is not planar. The exact plane/cone path explicitly excludes laws above degree 1 (`solidcore/crates/solidcore-kernel/src/offset/construction/sheets/varying.rs:638-660`).

State that an even change along a direction produces exact plane/cone pieces. Describe smooth nonlinear laws and curved-edge courses separately.

## 5098028955, crates/kernel-solidcore/src/surface_offset.rs:908

** Minor** · **Functional Correctness** · **Quick win**

**Take the absolute value of the bore residual.**

The second residual is signed. For example, `(10, 0, 17)` passes this assertion even though it is 2 mm from the bore surface. Incorrect guide points inside the bore can therefore pass the test. Apply `.abs()` before combining this residual with the cylinder residual.

## 5098028970, crates/ui-egui/src/dialogs_offset_changing.rs:102

** Minor** · **Functional Correctness** · **Quick win**

**Insert a station at an unused position.**

Starting with no intermediate stations, the seventh “Add distance” action inserts 0.99. The eighth inserts 0.99 again, although the button remains enabled until 20 stations. A standalone Rust probe confirmed this sequence.

Sorting retains both entries, and the command parser rejects equal positions. (crates/engine/src/schema/offset_distance.rs:59) Preview and OK then fail until the user moves or removes a station. Insert into an available gap instead of repeatedly capping the last position.

## 5098028976, solidcore/crates/solidcore-kernel/src/offset/construction/distance_by_guide.rs:150

** Minor** · **Functional Correctness** · **Heavy lift**

**Control the arc-length integration error.**

The fixed quadrature can miss concentrated speed on an accepted rational span. For homogeneous controls `[[0,0,0,0.01],[1,0,0,1],[1,1,0,1]]`, a standalone extraction returns length `1.922279723`. A polyline through points of that curve already has length `1.924285407`. The reported length is therefore too small.

At this 100:1 weight ratio, the error slightly shifts the positions used for distances and station marks. A rarer, more extreme case also reverses position ordering: with the first weight changed to `0.0001`, the extracted code gives `position(S(0.001))≈0.85582` but `position(S(0.01))≈0.43911`.

Use bounded, error-controlled quadrature. Keep partial lengths consistent with cumulative lengths, and refuse when the integration budget cannot establish the required accuracy. These measurements used extracted code, not the full kernel.

## 5098028983, solidcore/crates/solidcore-kernel/src/offset/construction/distance_by_guide.rs:418

** Minor** · **Functional Correctness** · **Heavy lift**

**Use conservative enclosures for guide-cell bounds.**

Five samples and fixed multipliers do not bound the curvature between samples. This can make `feet` accept a curvature centre that its contract requires it to refuse.

A standalone extraction reproduces this with the following polynomial cubic. All weights are 1:

```text
[[0,0,0,1],
 [0.00006666666666666667,-0.0033333333333333335,0,1],
 [-0.0032,0.16,0,1],
 [0.3235333333333333,0.49,0,1]]
```

At `t=0.01`, let `c` be the curve point, `k` its curvature vector, and `x=c+k/|k|²`. `feet(x,0,cells())` returns `Ok(1)`. However, the spread at its returned foot is approximately `1.6e-10`, below the required `1/16`.

The offset caller trusts this clearance (`solidcore/crates/solidcore-kernel/src/offset/construction/sheets/guided.rs:472-488`). Later fold or fit checks may still refuse the offset; this probe did not execute the full operation or establish an incorrect result body.

Use conservative homogeneous-derivative bounds and refuse when clearance cannot be proved. As per coding guidelines, “No sampled certificate.”

## 5098028990, solidcore/crates/solidcore-kernel/src/offset/construction/distance_by_guide.rs:614

** Minor** · **Stability & Availability** · **Quick win**

**Bound the total cell count before collecting another generation.**

At a circular guide’s centre, every cell remains a nearest-point candidate and the spread checks fail. A zero-reach query therefore takes all nine halvings.

A standalone extraction with four quarter-circle spans reached 16,384 cells, about 2 MiB, before returning `Bends`. That normal case is small. However, an allowed 4,096-span representation expands to 16,777,216 cells: 2 GiB for the final vector alone, while the previous generation remains allocated. This maximum-size case was calculated, not executed, and requires an unusually dense guide.

After the enclosing-ball check fails, `clear` can request this zero-reach query at the face-box midpoint (`solidcore/crates/solidcore-kernel/src/offset/construction/sheets/guided.rs:479-493`). Its cancellation checks cannot interrupt the inner refinement.

Add a total-cell budget that returns `Unclear`, and poll cancellation inside the refinement.

## 5098028992, solidcore/crates/solidcore-kernel/src/offset/construction/sheets/guided.rs:241

** Minor** · **Functional Correctness** · **Heavy lift**

**Guided offset bounds are sampled, not proved.**

`Guided::on` stores a sampled error as the coefficients' bound. It measures the gap between the degree-5 model and the guide distance at seven points per direction, doubles the largest gap, and stores the result as `Bounded::err`. The regularity certificate then reads that value as an enclosure. Samples cannot bound the gap between them, so the stored bound is an estimate. The reference doc says the polynomial's gap is "measured, not proved", and the project rule prohibits sampled certificates.

The construction needs a bound on the polynomial's error over each patch. An interval or remainder enclosure can provide one. When no such bound is available, the construction must return a typed refusal.

This finding does not show an out-of-tolerance result for ordinary smooth geometry. The impact is that a certified result can carry an unproved bound.

## 5098029011, solidcore/crates/solidcore-ops/src/offset_along.rs:252

** Minor** · **Functional Correctness** · **Quick win**

**Check the nearest-guide position before accepting a guided mark.**

For a circular guide, different positions can share one station plane. `DistanceByGuide::level` checks only that plane (solidcore/crates/solidcore-kernel/src/offset/construction/distance_by_guide.rs:833-835).

Consider a radius-10 circle starting at `(10,0)`, running counterclockwise, with distances `[[0,1],[0.25,2],[0.75,8],[1,1]]`. Select only a cylindrical wall over angles 240°–300°. An analytic trace of this search places both the 0.25 and 0.75 marks at `(0,-10,z)`. Both pass the plane check, although that point's nearest-guide position is 0.75. The view therefore shows distances 2 and 8 at the same location.

Reject a candidate whose nearest-guide position does not match the station. Account for wraparound on closed guides. This affects labels, not the constructed body.

## 5098029018, solidcore/crates/solidcore-ops/src/offset_along.rs:376

** Minor** · **Functional Correctness** · **Quick win**

**Do not omit a transition based only on its source width.**

A transition narrower than the body's tolerance can still change the offset by several millimeters. Preserve that transition, or refuse it when it cannot be represented within tolerance.

Step by step

1. Use a flat spanning `x=0…20`, tolerance `2e-5`, and stations `[[0,1],[1e-7,5],[1,6]]` along X. The constructors permit this spacing.
2. **The cut filter removes the station at `x=2e-6`.** Its source strip is thinner than tolerance (solidcore/crates/solidcore-kernel/src/offset/construction/distance_along.rs:302-309).
3. The unsplit face selects the second polynomial by its midpoint and applies it across the entire face (solidcore/crates/solidcore-ops/src/offset_along.rs:134-136; solidcore/crates/solidcore-kernel/src/offset/construction/distance_along.rs:319-331).

**Expected** — The start moves by 1, or construction refuses the transition.

**From code** — The selected law moves the start by approximately `4.9999999`. The four-unit rise near the boundary disappears. This is a source trace and arithmetic check, not a Rust execution.

## 5098029028, solidcore/crates/solidcore-ops/tests/kernel_cases.rs:788

** Minor** · **Functional Correctness** · **Quick win**

**Preserve the zero-output result when replaying `Unclear`.**

When a guided offset returns `Some(Unclear)`, this mapping returns the unchanged copy as one successful output. However, the recorder represents the same result as `Ok(None)`, with zero outputs (crates/smlib/src/sheets.rs:108-125; crates/smlib/src/trace.rs:205-207).

A recorded refusal therefore fails replay with `0 output names for 1 bodies` instead of reproducing the recorded outcome (solidcore/crates/solidcore-ops/tests/kernel_cases.rs:1728-1733). The disc-and-rim test supplies a concrete `Unclear` case (solidcore/crates/solidcore-ops/src/offset_along.rs:907-914).

Handle this optional result in `call_outputs` and return zero outputs for `Unclear`. The two new straight-course cases are unaffected.

## 5098029040, solidcore/docs/offset-and-shell.md:216

** Minor** · **Maintainability & Code Quality** · **Quick win**

**Remove the issue reference.**

Keep the code reference, but remove `solidcraft#40206`. As per path instructions, a document points to code and tests, “never to a pull request or an issue.”
