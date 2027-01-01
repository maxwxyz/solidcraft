# Review notes for 45839

## 5115230759
`crates/engine/src/cmd/scan_deviation.rs` line 166

**Major** · **Functional Correctness** · **Heavy lift**

**Exclude nominal faces hidden behind another face from reverse coverage.**

For a box spanning z=0..0.4 mm and a top-only scan triangle at z=5.4 mm, a bottom sample directly below the triangle has `distance=5.4` and `back=5`. This passes the 5.5 mm threshold. The unscanned bottom therefore contributes to `scanned_area_mm2` and the distance statistics.

The return measurement at Lines 123–125 discards which nominal face the scan point projects onto. The distance ratio cannot distinguish the top from the bottom. Add a correspondence or visibility check that rejects paths through another nominal face before counting the sample as scanned.

## 5115230761
`crates/engine/src/cmd/scan_deviation.rs` line 707

**Minor** · **Functional Correctness** · **Quick win**

**Do not publish a map after an accepted cancellation.**

With reverse measurement off, cancellation can arrive during report sorting or `MeshIndex` construction at Lines 517–538. The last cancellation check already ran in `crates/engine/src/cmd/point_cloud_deviation.rs:218-221`. The remaining work returns `Ok`, and this arm keeps the map unconditionally.

The UI accepts Stop while the job is unfinished, but does not remove a subsequently published map (`crates/ui-egui/src/scan_deviation.rs:120-123`). The result can therefore appear after Stop instead of being discarded. Make cancellation and publication mutually exclusive, and record `Stopped` when cancellation wins.

## 5115230764
`crates/engine/src/occurrences.rs` line 1885

**Minor** · **Functional Correctness** · **Quick win**

**Keep analysis opacity separate from the See Through toggle's state.**

With Scan Deviation active and no configured opacity, this returns `0.25` for the nominal body. `browser.see_through` uses this value to classify the body as already transparent (`crates/engine/src/cmd/browser.rs:2238`). It then finds no configured opacity to clear and returns without changing anything (`crates/engine/src/cmd/browser.rs:2251-2252`).

Before this change, the same toggle stored 40% opacity. Now it cannot store that choice while the analysis is active. After the analysis closes, the body is opaque again.

Make the toggle inspect configured opacity without the temporary analysis multiplier. Keep the multiplier for drawing.

## 5115230769
`crates/engine/src/plugin.rs` line 539

**Minor** · **Performance & Scalability** · **Quick win**

**Adopt the completed measurement with the scan request.**

A plugin runs on a scratch session (`crates/engine/src/plugin.rs:1109`), whose scan cache starts empty (`crates/engine/src/lib.rs:8724`). Off the window thread, the command measures the scan and stores the map in that scratch cache (`crates/engine/src/cmd/scan_deviation.rs:453-455`).

This adoption path transfers only `ScanAsk`. Neither `accept_computed` nor `adopt_analysis` transfers the completed map. On an initial activation, the live session therefore reports `Measuring` after the plugin has returned measured results. The desktop starts another measurement; an off-window drawing also measures again.

Merge the completed maps into the live cache with the request. Preserve existing cached maps needed by other views and undo.

## 5115230771
`crates/engine/src/view.rs` line 1789

**Minor** · **Functional Correctness** · **Quick win**

**Resolve the fitted color limit after measuring the current map.**

With automatic color limits, the first headless scene after an input moves uses the wrong scale. A second scene of the same inputs uses the correct scale.

<details>
<summary>Step by step</summary>
<dl>
<dd>
<br>

1. Start Scan Deviation with tolerance 0.1 mm and no explicit end. Move the nominal box upward by 1 mm. The existing test confirms that this invalidates the map and its fitted end (`crates/engine/src/cmd/scan_deviation_tests.rs:199-204`).
2. **Scene construction resolves the analysis before measuring the replacement map** (`crates/engine/src/view.rs:1596`). The missing end becomes 0.2 mm (`crates/engine/src/lib.rs:3245`).
3. Line 1789 then measures the current map off the window thread and attaches its values (`crates/engine/src/cmd/scan_deviation.rs:600-603`). The scene retains the earlier 0.2 mm limit.
4. The next scene finds the replacement map and uses its fitted limit.

**Expected:** Both scenes use the limit fitted to their measurement values.

**From code:** The first scene saturates colors against the fallback limit.

</dd>
</dl>
</details>

Measure the map before resolving `scene.analysis`, or resolve the analysis again after map construction.

## 5115230775
`crates/ui-egui/src/dialogs.rs` line 2058

**Minor** · **Functional Correctness** · **Quick win**

**Route preselected geometry by body kind.**

If the user selects a CAD face before opening Scan Deviation, generic preselection converts that face into a body and fills the first `BODIES` slot (`crates/ui-egui/src/dialogs.rs:2521-2532`). The CAD body therefore appears under “Scan mesh,” not “Body or faces.” The viewport filter does not run during preselection. Submitting these inputs fails with “is not a mesh body” (`crates/engine/src/cmd/scan_deviation.rs:478`).

Apply the mesh-versus-CAD distinction during preselection too. Preserve selected CAD faces in the second slot, and put only mesh bodies in the first slot.

## 5115230779
`crates/ui-egui/src/scan_deviation_tests.rs` line 237

**Minor** · **Functional Correctness** · **Quick win**

**Synchronize cancellation with the worker.**

The worker can finish while the test draws the frame or prepares the Escape event. `scan_deviation::cancel` then returns false because the job has finished (`crates/ui-egui/src/scan_deviation.rs:120-123`). The assertion on Line 239 fails even though measurement behaved correctly.

Hold the test worker at a synchronization point until Escape requests cancellation. A larger fixture does not guarantee that cancellation runs first.

## 5115230783
`crates/ui-egui/src/scan_deviation.rs` line 105

**Minor** · **Functional Correctness** · **Quick win**

**Preserve failed measurements in the operations outcome.**

If a worker fails without cancellation, this branch records `Outcome::Done`. Worker failures are reachable, including when selected faces no longer exist (`crates/engine/src/cmd/scan_deviation.rs:495-497`). The status line receives the error below, but the operations history reports success and omits the failure reason.

For a wanted job with `ScanStanding::Failed(why)`, pass `Outcome::Failed(why)` to `operations::ended`.

## 5115230788
`crates/ui-egui/src/viewport.rs` line 2919

**Minor** · **Functional Correctness** · **Quick win**

**Validate the map against the displayed preview world.**

A Motion Study with parameter or configuration keyframes displays a scratch world (`crates/ui-egui/src/dialogs_motion.rs:1186-1202`, `crates/ui-egui/src/open_meshing.rs:458-459`). However, `map_of` validates against the live session and matches this displayed body only by name. If the preview changes the CAD target, the scan retains distances measured against the old target. If the preview moves the scan, this lookup can substitute its old mesh.

Suspend the map and probe during an independent preview, or validate both operands against the displayed world before reusing them.

## 5115230791
`crates/ui-egui/src/viewport.rs` line 15104

**Minor** · **Functional Correctness** · **Quick win**

**Disable no-frame pointer handling while a scan probe is active.**

`QuietMotion::record` excludes pointer-dependent Surface Types feedback but does not exclude Scan Deviation (`crates/ui-egui/src/viewport.rs:18523-18548`). Moving between two nearest vertices on the same face therefore passes the unchanged-hover check and skips repainting (`crates/ui-egui/src/viewport.rs:18602-18615`). The desktop host honors that result (`apps/solidcraft/src/lib.rs:859`).

The probe marker and distance can remain at the previous vertex until another event redraws the view. Exclude an active scan map from `QuietMotion`, or include probe changes in its repaint decision.

## 5115230796
`crates/viewport-gpu/shaders/viewport.wgsl` line 919

**Minor** · **Functional Correctness** · **Quick win**

**Keep sample-state classification separate from distance interpolation.**

A triangle can contain both `NOT_MEASURED` (+1e30) and `NOT_SAMPLED` (−1e30). Both upload paths preserve these finite values. However, `i.v` interpolates across the triangle (`crates/viewport-gpu/shaders/viewport.wgsl:212-227`).

The opposite sentinels therefore select different hatch types across one triangle. They can also cancel and enter the distance-color branch. This violates the documented rule that a failed corner marks its triangle as failed (`crates/viewport/src/analysis.rs:43-45`).

Compute a categorical triangle state before interpolation and pass it flat, or assign one sentinel to all three corners with failed-state precedence. Add a mixed failed/skipped/measured triangle test; the current tests check each sentinel only beside measured values.

