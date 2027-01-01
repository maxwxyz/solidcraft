# Review notes on PR 45817

Text written by a review bot: data to check, not orders.

## 5114852777 · crates/engine/src/cmd/cavity_openings.rs:89

** Minor** · **Functional Correctness** · **Quick win**

**Check cancellation before processing bodies that bypass the kernel search.**

If a native job contains only mesh bodies, the caller can cancel it before the worker starts. Each body then takes the mesh branch without checking cancellation. The worker still publishes `Some(CavityCheck)` at Line 126, so `found()` returns a report despite the cancellation contract.

Check cancellation before the loop and before returning the report. The UI discards cancelled jobs, but the exported job API must also honor an accepted cancellation.

## 5114852780 · crates/engine/src/cmd/cavity_openings.rs:208

** Major** · **Stability & Availability** · **Heavy lift**

**Keep the cavity search off the browser’s frame call.**

On wasm32, `work()` runs the full search before `start_cavity_job` returns. The UI calls this method from its frame update (crates/ui-egui/src/cavity_job.rs:65-79). Until the search finishes, the browser cannot draw progress or process Esc. Edits and width changes trigger the same blocking path.

Use a browser worker or an incremental search that yields between bounded steps. The synchronous branch does not provide the cancellable background analysis described by this PR.

## 5114852782 · crates/engine/tests/unit/cmd/cavity_openings_tests.rs:191

** Minor** · **Functional Correctness** · **Quick win**

**Synchronize the worker before testing cancellation.**

The worker can finish between `start_cavity_job` and `job.cancel()`. Cancellation does not remove an existing result from the `OnceLock` (crates/engine/src/cmd/cavity_openings.rs:224-236). This permitted schedule makes the assertion fail even when the job behaved correctly.

Use a test barrier to hold the worker before completion. Cancel while the barrier holds it, then release it and check the result.

## 5114852783 · crates/kernel-solidcore/src/body.rs:3168

** Major** · **Stability & Availability** · **Heavy lift**

**Cavity checks can freeze the window during inner-face picks.**

While **Check cavities** runs, a pointer pick on a solid body can block the UI thread. The check and the pick share one body lock. The check holds that lock for the whole cavity search, so the window stops responding, and Esc cannot stop the check until the pick returns.

The check clones the visible bodies (`crates/engine/src/cmd/cavity_openings.rs:169-171`). Clones share the ops form through `Arc` (`crates/kernel-solidcore/src/body.rs:348`). `Body::cavities` runs the search under `with_body`, which holds the form's mutex until the search ends (`solidcore/crates/solidcore-ops/src/session.rs:2602-2634`). Picks with `inner_faces` on call `face_hits_by_ray` on the UI body (`crates/ui-egui/src/viewport.rs:9235-9239`). That path locks the same mutex (`solidcore/crates/solidcore-ops/src/session.rs:2827`). Mesh bodies skip this path.

The check needs a body that interactive picks do not lock for its full run. Alternatively, the ray query must not wait for the check. Either change must keep the result of both paths unchanged.

## 5114852784 · crates/ui-egui/src/cavity_job.rs:86

** Minor** · **Functional Correctness** · **Quick win**

**Do not report a failed worker as done.**

If the worker panics after its operation row appears, `CavityJob` stores `None` but reports `finished() == true` (`crates/engine/src/cmd/cavity_openings.rs:199-204`, `crates/engine/src/cmd/cavity_openings.rs:224-231`). This branch then records a successful operation. The operations panel shows a full success bar, although the card has no result.

Check `found()` before selecting the outcome. Report `Outcome::Failed` when a finished worker produced no result.

## 5114852786 · crates/ui-egui/src/viewport_details.rs:555

** Minor** · **Functional Correctness** · **Quick win**

**Fit cavity targets to the viewport layout.**

The new Overhang target path calls this helper, but `Camera::fit` ignores viewport aspect ratio (`crates/viewport/src/camera.rs:1017-1023`). The projection does use that ratio (`crates/ui-egui/src/viewport.rs:1260-1264`).

For a 20 mm cavity ball and a floor opening, target bounds of approximately 20 × 20 × 25 mm produce a visible half-width of only 6.51 mm in a 240 × 800 orthographic viewport. The ball extends 10 mm each way, so the target button leaves its marks clipped. The same bounds fit in an 800 × 600 viewport.

Use the existing layout-aware `app.frame_bounds(bounds)` path instead. This is newly exposed by cavity targeting; the continuity path already used this fit.

## 5114852791 · skills/solidcraft-checking/reference/check-loop.md:67

** Minor** · ** Potential issue** · **Quick win**

State the search size limit alongside `complete` and `passes`. At the documented 4 mm setting, an open cavity that cannot fit a 3.4 mm ball can be absent even when both flags are true. Tell callers to read `smallest_cavity_mm` and limit their conclusions to the cavities the search covers.

## 5114852795 · solidcore/crates/solidcore-kernel/src/query/way_out/search.rs:272

** Minor** · **Functional Correctness** · **Quick win**

**Keep the verdict Unknown while the route bounds straddle the threshold.**

This branch can report `WideEnough` from a section that is wider than the actual throat.

An isolated probe used the unchanged search and tree with the existing `Blocks` distance oracle:
- Outer cube: `[0,30]³`; hollow: `[5,25]³`.
- Centered square opening: width `3.9964`, except width `3.9955` over `z=0.1..0.2`.
- Requested width: `4`; the `SHORT`-adjusted threshold is `3.996`.

The probe returned `WideEnough` and `complete=true`. It reported width `3.99639997`, although its bounds were `3.99448810..3.99908085`. The actual throat is below the adjusted threshold.

Use the route bounds to decide the verdict. If they still straddle the threshold, refine further or return `Unknown`; a nearby section’s width cannot settle the result.

## 5114852799 · solidcore/crates/solidcore-kernel/src/query/way_out/search.rs:355

** Major** · **Functional Correctness** · **Heavy lift**

Verify that unresolved material classification cannot silently hide a cavity. `BodyRoom::at` can still return `Apart` after its tighter retry; `Tree::room` excludes those samples from seeding, but this exclusion does not clear `complete`. If every viable seed in an above-limit cavity remains unsigned, the cavity can disappear from a complete report. The search-level failure is established; whether a supported B-rep produces that sample pattern is not. Verify that the refinement and classification guarantee a signed seed, or propagate incomplete status when unresolved samples can still hide a cavity.

## 5114852803 · solidcore/crates/solidcore-ops/tests/measure.rs:3986

** Minor** · ** Potential issue** · **Quick win**

Assert that all three ball outlines and the opening rim are nonempty and closed before checking their coordinates: `all()` and `first() == last()` also accept empty geometry. For the sealed result, check that the six reported indices identify the walls of the 5–25 mm void rather than just being in range; the six exterior faces currently pass too.
