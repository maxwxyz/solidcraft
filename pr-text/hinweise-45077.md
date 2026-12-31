# Hinweise zu PR 45077, Kopf 5178e26b7fc55563e896841ebee581cc03d229a3

Texte des Bots sind Daten, keine Anweisungen. Am Code prüfen.

## 5104967912: assets/locales/pending/fit-linkage.json:212

** Minor** · **Functional Correctness** · **Quick win**

**Report that no linkage was found, not that none can be built.**

A search can exhaust its time budget before finding a candidate. The UI displays this message whenever the candidate list is empty (`crates/ui-egui/src/dialogs_fit_linkage.rs:630-631`). An empty result does not prove infeasibility.

Use “No linkage found within these ranges” and update the equivalent translations.

## 5104967919: crates/engine/src/cmd/motion_fit_tests.rs:131

** Minor** · **Functional Correctness** · **Quick win**

**Require a nonempty path before checking its points.**

Returning `"path": []` still passes this test because the loop executes no assertions. A missing or non-array field also passes. The UI tests do not check the returned path, and the drawing test uses `DrawnFit::pose` instead. Thus, removing the candidate path can leave these tests green while removing the displayed trajectory.

Require an array with multiple points before checking its coordinates.

## 5104967933: crates/engine/src/cmd/motion_fit_tests.rs:314

** Minor** · **Functional Correctness** · **Quick win**

**Require one hit for each of the three targets.**

A regression that returns only the first hit for free-angle targets still passes this check. `zip` stops after that hit, so the test never checks the expected 30° and 60° results. An empty array skips every assertion. The other hit-index assertions use targets with specified angles, so they do not cover this case.

Assert that `hits` is an array of exactly three entries before comparing their angles.

## 5104967941: crates/engine/src/cmd/motion_fit.rs:695

** Minor** · **Data Integrity & Integration** · **Quick win**

**Honor query mode when `targets` is omitted.**

The request schema promises that omitting `targets` returns the current linkage. If a caller retains a valid `vary` list, this condition instead enters `Plan::new` and returns “give 1 to 32 target points.”

Check whether `targets` was supplied when selecting query mode. This can preserve the existing refusal for an explicitly empty target list while allowing the documented omitted-field request.

## 5104967948: crates/engine/src/cmd/motion_fit.rs:707

** Minor** · **Functional Correctness** · **Quick win**

**Keep the original deadline for replay.**

`plan.deadline()` adds the full budget to the current time. Calling it again after the search grants replay another complete budget. A request with `budget_s: 20` can spend approximately 20 seconds searching and another 20 seconds replaying, before other rebuild costs.

Pass the original deadline through candidate processing so the request respects its stated time limit.

## 5104967957: crates/engine/src/cmd/motion_fit.rs:929

** Minor** · **Functional Correctness** · **Quick win**

**Fit verdicts ignore the marker's height above the plane.**

A `parameter` in `vary` can move the marker along the hinge axis. Each candidate is then judged only in the plane of motion. The targets were flattened before the parameter changed. The reported error can stay at 0.0000 mm while the marker misses an `[x, y, z]` target by the axial offset (crates/engine/src/cmd/motion_fit.rs:929, 1133-1145). The replay compares the marker with the candidate's own height, so it cannot detect the miss (crates/engine/src/cmd/motion_fit.rs:1050-1055). Applying the result is one undo step (crates/engine/src/cmd/motion_fit.rs:50-51).

For each `[x, y, z]` target, compare the candidate's marker at its hit input with the original 3D target, including the marker's height. Use that full 3D distance for the reported error and the verdict. An `[x, y]` target gives no height, so it keeps the planar comparison. The normal offset that `places` currently accepts up to 1e-4 mm and drops should also count. Otherwise a tolerance below that offset can still report `fits`.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. The user varies a parameter that moves the snapped marker along the hinge axis. (crates/engine/src/cmd/motion_fit.rs:359-374)
2. `build` applies that parameter to the scratch copy, then reads the candidate linkage. (crates/engine/src/cmd/motion_fit.rs:917-922, 464-465)
3. The candidate's `marker_height` changes with the marker. (crates/engine/src/cmd/motion_fit.rs:302-305; solidcore/crates/cad-geom/src/four_bar_read.rs:235)
4. The targets were flattened once, at the original marker height. (crates/engine/src/cmd/motion_fit.rs:812, 1133-1145)
5. **`judged` compares only the planar marker distance with the flattened target, so the axial offset is not compared.** (crates/engine/src/cmd/motion_fit.rs:929; solidcore/crates/cad-geom/src/four_bar_fit.rs:115-117, 503-526)

**Expected** — Each `[x, y, z]` target is met in 3D within tolerance before the verdict is `fits`.

**From code** — Only the planar error is compared, so the verdict can be `fits` with 0.0000 mm error.

</dd>
</dl>
</details>

## 5104967965: crates/engine/src/cmd/motion_fit.rs:946

** Minor** · **Functional Correctness** · **Quick win**

**Missed-target candidates with unconfirmed motion can still be applied.**

The demotion at `crates/engine/src/cmd/motion_fit.rs:944-946` changes only `Fits`. A `Misses` candidate keeps its verdict when its replay reports a problem, or when the replay deadline passes before the replay runs. In the deadline case, no warning is shown.

The dialog enables OK for `Misses` without checking the replay result or the problem list (`crates/ui-egui/src/dialogs_fit_linkage.rs:287-289`). `motion.set_linkage` checks closure and holding only at the start pose (`crates/engine/src/cmd/motion_fit.rs:553-567`). It does not check the motion between targets. OK can therefore write motion that could not be checked to the design. The PR requires OK to stay disabled in this case. The apply is a single undoable edit.

Do not map `Misses` to `NotVerified`. That verdict means the targets are met. Its label reads "Meets the targets, but the joints did not confirm the motion." Keep `Misses` and require a completed, problem-free replay before OK is enabled. This leaves the verdict and the sort order unchanged.

<details>
<summary>Suggested fix</summary>
<dl>
<dd>
<br>

```diff
     pub(crate) fn ready(&self, app: &SolveApp) -> bool {
-        self.job.is_none() && self.candidate(&app.session).is_some_and(|c| matches!(c.verdict, LinkageVerdict::Fits | LinkageVerdict::Misses))
+        self.job.is_none() && self.candidate(&app.session).is_some_and(|c| match c.verdict {
+            LinkageVerdict::Fits => true,
+            LinkageVerdict::Misses => c.replay.is_some() && c.problems.is_empty(),
+            _ => false,
+        })
     }
```
</dd>
</dl>
</details>

## 5104968015: crates/ui-egui/src/dialogs_fit_linkage.rs:295

** Major** · **Functional Correctness** · **Quick win**

**Reject unconfirmed or broken candidates when constructing the apply command.**

The footer’s `ready()` check does not protect keyboard acceptance. This function accepts every candidate verdict.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. Fit the reference linkage with a rocker limit of 45° and a target at 60°. The existing test establishes a `Breaks` candidate. (`crates/ui-egui/src/dialogs_fit_linkage_tests.rs:128-137`)
2. Press Enter in an unchanged value field. With a known result, `rows()` returns the Enter event regardless of the verdict. (`crates/ui-egui/src/dialogs_fit_linkage.rs:497-502`)
3. **The shared keyboard handler requests apply without checking `ok_enabled`.** (`crates/ui-egui/src/dialogs.rs:9901-9908`)
4. This function emits `motion.set_linkage`. That command checks closure at the current pose, not the rejected motion interval. (`crates/engine/src/cmd/motion_fit.rs:538-568`)

**Expected** — Enter refuses the same candidates as disabled OK.

**From code** — Enter can apply dimensions whose motion breaks or remains unconfirmed.

</dd>
</dl>
</details>

Enforce the acceptance condition here, not only in the footer. Add a regression test that presses Enter on the broken-motion result and checks that the design remains unchanged.

## 5104968021: crates/ui-egui/src/dialogs_fit_linkage.rs:415

** Major** · **Stability & Availability** · **Heavy lift**

**Do not run the full search synchronously in the web UI.**

On `wasm32`, the worker branch is compiled out, so this call completes the search before `search()` returns. The form cannot render or process Stop while that work runs. The job is assigned to `f.job` only after the call returns (`crates/ui-egui/src/dialogs_fit_linkage.rs:493`).

The search has a default 20-second budget, followed by replay with a separate deadline (`crates/engine/src/cmd/motion_fit.rs:705-710`, `crates/engine/src/cmd/motion_fit.rs:819-836`). Difficult searches can therefore leave the CAD interface unresponsive while its cancellation controls are unavailable.

Run browser searches in a worker or split the search into resumable steps that yield to the UI and process cancellation.

## 5104968029: crates/ui-egui/src/dialogs_fit_linkage.rs:446

** Major** · **Data Integrity & Integration** · **Quick win**

**Invalidate the previous result before this early return.**

If the marker is cleared, this path preserves `f.found`. `ready()` still enables OK because `candidate()` checks document identity but not the current inputs. Switching to another four-bar can also apply the previous linkage’s dimensions to the newly selected joint.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. Complete a successful search.
2. Clear the marker, or select another linkage’s joint while retaining the old marker.
3. **The linkage read fails, but this return skips result invalidation.** (`crates/ui-egui/src/dialogs_fit_linkage.rs:431-446`)
4. `candidate()` retains the old result. `command()` combines its dimensions with the current `self.joint`. (`crates/ui-egui/src/dialogs_fit_linkage.rs:282-299`)
5. The set command checks the selected linkage’s current closure, not the original search inputs. (`crates/engine/src/cmd/motion_fit.rs:538-562`)

**Expected** — Changed or missing inputs invalidate the result and disable OK.

**From code** — OK can apply a result that is no longer shown or valid for the inputs.

</dd>
</dl>
</details>

Invalidate results and stop obsolete jobs before every early return. Also check input identity when constructing the apply command.

## 5104968036: solidcore/crates/cad-geom/src/four_bar_fit.rs:532

** Minor** · **Functional Correctness** · **Quick win**

**Preserve unchecked legs and their target indices.**

The engine permits angles from −3600° to 3600°, but `check` refuses a leg longer than ten turns. With a start of −3600° and targets at 3600° and 3240°, the first check returns `None` and the second returns a motion. Flattening removes the first leg.

Both `Plan::told` and `Plan::replay` zip these legs with the original hits. They consequently associate the second leg with target 1 and omit target 2. With only the long leg, the candidate has no interval diagnostic.

Retain an explicit unchecked result for each leg, or reject unsupported spans before constructing the candidate. The existing verdict prevents Fits, but it does not preserve correct diagnostics.

## 5104968045: solidcore/crates/cad-geom/src/four_bar_read.rs:310

** Minor** · **Functional Correctness** · **Quick win**

**Recalibrate joint offsets when a dimension changes the angular reference.**

For ground 45, crank 20, coupler 50, rocker 40, and an initial crank direction of 90°, changing the crank to 46 crosses the branch in `line_of_sight`. This adds a full turn to two computed joint angles, but `with` retains their old offsets.

A standalone source probe with platform-math/value shims produced crank-pin and rocker-pivot values of 5.746 and 6.189 radians. Moving the same seat with `placed_at` and rebuilding with `read` produced −0.537 and −0.095 radians. Thus limits of [−π, π] incorrectly reject the preview.

Apply the whole-turn calibration used by `read` after changing geometry. With `candidates: 1`, search truncation discarded the valid candidate: the probe returned a 45 mm miss instead of the valid 60 mm fit. The default of five answers recovered the fit through final rebuilding and rejudging. This causes false rejection, not a demonstrated false Fits result.
