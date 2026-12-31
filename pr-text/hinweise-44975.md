# Bot-Hinweise zu 44975, Kopf 31ccd14fb385bb96d6a2d05ea77b2949e2724bac

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5105392305 crates/engine/src/cmd/component_extract.rs:2088

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Carry existing deferred measurements through parent extraction.**

First extract a child component while one measured body is suppressed. Then extract its parent while that measurement is still deferred.

`standing_for_link` excludes items that already have `deferred` (crates/engine/src/cmd/measurements.rs:280-285). `clear_history` then removes the child’s supplying Import and link (crates/engine/src/cmd/component_extract.rs:1640-1661). The item is absent from `waiting`, so the later `defer_link` call leaves its old supplier unchanged. The measurement becomes `lost` because that link no longer exists (crates/engine/src/cmd/measurements.rs:186-190).

Rebase pending references when their supplying link moves into the extracted design.

## 5105392312 crates/engine/src/cmd/component_extract.rs:2113

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Break Link can make a deferred measurement permanently lost.**

When Extract or Replace with Link runs while a kept measurement's source feature is suppressed, the measurement waits on the new Import. Break Link then deletes that Import without moving the waiting measurement to the copied source feature. The measurement stays Lost after the copied feature is unsuppressed. The user must measure it again.


Step by step
<dl>
<dd>
<br>

1. A kept measurement waits on a suppressed source feature. Extract stores it as deferred against the new Import. (crates/engine/src/cmd/measurements.rs:277-288, 323-337)
2. The user runs Break Link while the source feature is still suppressed. Break Link calls `measurements::standing(s)`, so the deferred item gets no standing entry. (crates/engine/src/cmd/component_extract.rs:2608; crates/engine/src/cmd/measurements.rs:290-303)
3. **Break Link deletes the Import and does not re-point the deferred item.** (crates/engine/src/cmd/component_extract.rs:2610-2613)
4. The follow step skips the item because it has no entry. (crates/engine/src/cmd/component_extract.rs:2700; crates/engine/src/cmd/measurements.rs:341-349)
5. The user unsuppresses the copied source feature. `find` still returns Lost for a deferred item whose link is absent, before it reads the model. (crates/engine/src/cmd/measurements.rs:189-191)

**Expected** — The measurement resumes when its source feature is unsuppressed, as it does after Extract, Replace with Link, and Update Links.

**From code** — The item keeps a reference to the deleted Import, and only link update can resume it. Break Link removes the link first, so the item stays Lost.

</dd>
</dl>


The new test covers extraction, replacement, reopening, and link update. It does not cover Break Link. Adding a Break Link case would show the gap.

The fix must move each deferred measurement to the feature that Break Link copies in, before it deletes the Import. The inspected code does not show the mapping from the source feature to the copied feature, so this comment gives no patch.

## 5105392320 crates/engine/src/cmd/component_link.rs:3880

** Minor** · **Data Integrity & Integration** · **Heavy lift**

**Retain recovery identities for structured links.**

Keep a measurement of `Extra` in a component that also contains a live child component. Suppress `Extra`, then extract with `structure: true`. The extraction defers the measurement before changing the link mode (crates/engine/src/cmd/component_extract.rs:2113, crates/engine/src/cmd/component_extract.rs:1950).

When `Extra` returns in the source, this condition leaves every structured source without an `origin`. The restoration helper therefore cannot clear `deferred` (crates/engine/src/cmd/component_link.rs:4653-4663). `measurement.list` continues to return `not_now`, although the body exists (crates/engine/src/cmd/measurements.rs:186-187).

Preserve source identity in both link modes and map the recorded placement through the structured link.

## 5105392327 crates/engine/src/cmd/measure_sel/drawing.rs:150

** Minor** · **Functional Correctness** · **Quick win**

**A kept angle on a wall with a split rim can have no arc.**

A cylindrical wall whose circular rim is made of several edges can have a measured angle with no drawn arc. Measure computes that angle from all of the face's points, but `sweep` accepts only one rim edge whose span matches it. A rim split into a 90° and a 180° edge, for example, gives a 270° angle that no single edge matches. `sweep` then returns `None`, so the angle has no arc drawn. The measured value stays available.

The arc drawing for this wall must cover the arc its points span, as it does for a wall with one rim edge.

## 5105392332 crates/engine/src/cmd/measure_sel/drawing.rs:150

** Trivial** · **Maintainability & Code Quality** · **Low value**

**Move the new geometric selection calculations into solidcore.**

The engine now computes distances to choose a rim, groups circles by centre distance, and calculates geometric reach. Keep these operations beside the existing measurement geometry helpers. Plain-point calculations belong in the open maths crate; operations that inspect body curves belong behind the kernel interface.

As per path instructions, “Flag any new geometric computation here,” including “a distance or area.”






Also applies to: 198-199, 309-309

## 5105392338 crates/engine/src/cmd/measured_body.rs:75

** Minor** · **Functional Correctness** · **Quick win**

**A suppressed return transfer can cause a valid measurement to show as lost.**

Keep a measurement on a root body. Transfer the body to component A, then transfer it back to root. Suppress only the return transfer. The measurement still records root, but the body is now only in A. The earlier root-to-A transfer makes `transferred_from` return true. That skips the placement fallback at `crates/engine/src/cmd/measurements.rs:136-140`, and the measurement is reported as lost at `crates/engine/src/cmd/measurements.rs:154-158`. Before this change, the fallback returned the A placement. The row stays `lost` until the return transfer is unsuppressed.

Track only the transfer that moved the recorded placement. Do not match any earlier transfer out of that component. Keep refusing sibling placements, which `crates/engine/src/cmd/markups_tests.rs:987-999` covers.


Step by step
<dl>
<dd>
<br>

1. The body is measured at root, so the item records root. (crates/engine/src/cmd/component_transfer.rs:138-146)
2. A transfer moves the body from root to A. The item follows to A. (crates/engine/src/cmd/component_transfer.rs:140-146)
3. A transfer moves the body from A back to root. The item follows back to root. (crates/engine/src/cmd/component_transfer.rs:140-146)
4. The return transfer is suppressed. The body is now only in A, and no placement matches the root path.
5. **The fallback guard sees the earlier root-to-A transfer and refuses.** `transferred_from` returns true for that transfer. (crates/engine/src/cmd/measured_body.rs:74-81; crates/engine/src/cmd/measurements.rs:138)
6. The measurement is reported as lost. (crates/engine/src/cmd/measurements.rs:154-158)

**Expected** — The unique A placement is found, as it was before this change.

**From code** — The guard at line 138 blocks that fallback because of the earlier transfer.

</dd>
</dl>

## 5105392340 crates/engine/src/cmd/measured_body.rs:79

** Minor** · **Functional Correctness** · **Quick win**

**Kept measurements can read a transferred copy after a sheet conversion.**

The sole-placement fallback is meant to refuse a sibling placement after its component's body was transferred. After a default sheet conversion, `transferred_from` checks the stale maker. It therefore misses that transfer. The measurement then reads the transferred copy instead of the placement it was picked on.

The check must use the body identity that the timeline has at the transfer step. A conversion earlier in the timeline changes that identity. Use the identity at that step, not the maker stored on the measurement. Then a sibling placement stays refused as it is today. Do not change the sibling-path behavior in `component_transfer.rs`.


Step by step
<dl>
<dd>
<br>

1. Component `C` has two placements, `P1` and `P2`. A distance is kept on `P1`. Its stored maker is the original `Pin` feature. (`crates/engine/src/cmd/measurements.rs:138`)
2. `Pin` is converted to sheet metal with the default `keep_body: false`. The sheet takes the convert feature as its maker. (`crates/engine/src/cmd/sheet.rs:1594-1601`; `crates/engine/src/cmd/measured_body.rs:134-138`)
3. `Pin` is transferred from `P2`, which is named by its placement. (`crates/engine/src/cmd/component_transfer.rs:94-95`)
4. `P2` is removed. `P1` is now the only placement of `C`. (`crates/engine/src/cmd/measurements.rs:164-172`)
5. **`transferred_from` receives the stored maker, which does not match the sheet's convert-feature maker. It returns false.** (`crates/engine/src/cmd/measured_body.rs:74-81`; `crates/engine/src/cmd/measurements.rs:138`)
6. The fallback returns the transferred body's placement, so the measurement reads that copy. (`crates/engine/src/cmd/measurements.rs:132-141`)

**Expected:** The measurement is marked `Lost`, because the picked placement no longer has the body. (`crates/engine/src/cmd/measurements.rs:142-159`)

**From code:** The fallback accepts the transferred body's placement and reads its geometry.

</dd>
</dl>

## 5105392343 crates/engine/src/cmd/measurements.rs:850

** Minor** · **Performance & Scalability** · **Quick win**

**Keep callout edits on the presentation-only refresh path.**

Changing visibility or label position modifies the document here. `doc_only()` prevents the pre-command model read, but it does not prevent the post-command refresh.

Measurement changes do not satisfy `render_only_change` (`crates/engine/src/lib.rs:6493-6507`). They therefore reach `refresh_from` at `crates/engine/src/lib.rs:7739`. In a jointed assembly, measurement inequality also invalidates the settled-joints check (`crates/engine/src/lib.rs:5634-5644`, `crates/engine/src/lib.rs:10810`), so moving a label runs the joint-placement path.

Add a measurement-only presentation comparison to the render-only path. Test that changing a callout preserves the evaluated model and does not run the joint solver.

## 5105392344 crates/ui-egui/src/canvas.rs:4259

** Minor** · **Functional Correctness** · **Quick win**

**Check each candidate against all panel rectangles.**

The fold can move a label back under a panel it already checked. In an 800×600 view, use these rectangles:

- Measure window: (270,100)–(570,450).
- Browser: (8,100)–(256,500).
- Label: (100,200)–(200,226).

The label initially misses the Measure window. Clearing the Browser then moves the label to (260,200)–(360,226), under the Measure window. A clear placement at x=574 fits inside the view. A standalone Rust probe of this placement logic reproduced the overlap.

Reject candidates that intersect any panel, and continue searching when another panel blocks the candidate.

## 5105392350 crates/ui-egui/src/canvas.rs:4280

** Minor** · **Functional Correctness** · **Quick win**

**Do not restore spacing drawings after an explicit hide choice.**

With **Spacing of several holes** enabled, select three circular edges and click an item's diameter twice. The second click sets `Shown::Nothing` (`crates/ui-egui/src/dialogs_dense.rs:3299-3301`). `current_shown` then returns `None`, but this branch draws the spacing gaps again.

Distinguish an explicit hide choice from the default spacing display. Preserve the gap drawings for the default state, but skip them when `show == Some(Shown::Nothing)`.

## 5105392351 crates/ui-egui/src/dialogs_dense.rs:3565

** Minor** · **Functional Correctness** · **Quick win**

Changes a default: **Clicking an already-selected distance row now hides its drawing.**

Before this change, clicking the selected Centre, Min, or Max row left that distance shown. `choose_shown` now sets `Shown::Nothing` instead. No setting retains the previous interaction.

Keep existing distance-row clicks idempotent. Add a separate hide action or make the toggle opt-in. The supplied summary does not establish whether the PR’s `Changes a default:` declaration acknowledges this change.

As per path instructions, “don't change anyone's existing UX defaults unless the change is purely additive and belongs in the application.”

## 5105392355 crates/ui-egui/src/kept_measurements.rs:72

** Minor** · **Functional Correctness** · **Quick win**

**Untiled view windows share callout hit-test rectangles.**

Every untiled view window uses `tile == None`, and the callout cache is keyed only by that tile and the measurement ID. Each window renders into the same app-level `places` map, so a later render removes the other window's rectangles and stores its own. Hit testing then uses the rectangles from whichever untiled window drew last.

As a result, a label in one view window can be ignored for geometry hover in that window, while a label in another window can suppress geometry hover at the same screen position.

Key the cache by viewport ID as well as tile. Pass the current viewport ID to `label_at`. Remove only the current window's entries before inserting its rectangles. Each window must hit-test against the rectangles it drew last. `crates/ui-egui/src/dim_view.rs:1502-1505` already keys per-window draw state this way.

## 5105392358 crates/ui-egui/src/kept_measurements.rs:201

** Minor** · **Functional Correctness** · **Quick win**

**Changes a default: Keep now shows a callout for every user.**

Before this change, Keep saved a measurement without drawing it in the model view. Line 201 now sets `show_callout` to `true` for every Keep press, so the callout appears on the model right away. Existing users see this change on their next Keep. The PR description has no `Changes a default:` line for it.

Add that line to the PR description. Get maintainer agreement on the immediate display before merge. Issue `#44973` requests this display, but the author's open question shows that the decision is not recorded. If maintainers want the old result, they decide whether an opt-out is needed. Do not add a setting unless they ask for one.

The Show or Hide in view action already hides a callout after Keep. The measurement stays kept and keeps its label placement.

## 5105392362 crates/ui-egui/src/kept_measurements.rs:644

** Minor** · **Functional Correctness** · **Quick win**

**Repeated measurement IDs can show another measurement's reading on the model.**

When a design file lists two shown measurements with the same `id`, each callout takes its reading and drawing from the last row for that id. The first callout can therefore display the second measurement's value and drawing, with no duplicate warning. The Measure list already rejects repeated ids for this reason (`records`, `crates/ui-egui/src/kept_measurements.rs:363-375`). The callout loop reads the id map directly. Apply the same duplicate-id rule to callouts, so a repeated id never takes another record's reading or drawing.

## 5105392368 crates/ui-egui/src/kept_measurements.rs:690

** Minor** · **Functional Correctness** · **Quick win**

**Reserve displayed label rectangles before placing automatic labels.**

If a user moves label A into empty space, a later label B can appear over A. Line 693 uses A's saved position, but Line 696 reserves only A's automatic position. B therefore does not avoid the rectangle where A is displayed. A standalone `f32` probe reproduced this overlap; the same inputs without A's saved position did not overlap.

The fallback column at Lines 681–690 also bypasses `taken`. A volume label can therefore cover an earlier geometric label.

Pre-reserve saved label rectangles. Apply collision placement to both automatic geometric labels and fallback labels. Keep saved positions unchanged.






Also applies to: 696-696

## 5105392372 docs/kept-measurements.md:25

** Minor** · **Functional Correctness** · **Quick win**

**The both-lists-closed sentence is wrong when a callout is shown.**

With both lists closed, measurements keep updating while all three conditions hold: a kept measurement is shown in the view, the Measurements folder is shown, and no sketch is active. They stop when any condition fails. The selection and highlight clear in every case. A new Keep sets `show_callout`, so the default state after Keep keeps updating.
