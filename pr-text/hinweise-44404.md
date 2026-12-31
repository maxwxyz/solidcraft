# Bot-Hinweise zu 44404, Kopf 416334593b15a10c56642302ae1ecc6e7c86c4ba

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106191912 assets/locales/pending/rib-along-edges.json:1

** Minor** · **Maintainability & Code Quality** · **Low value**

**Add the required asset attribution row.**

Neither `ATTRIBUTION.md` nor the pending attribution files contain this asset's path. Add `attribution/pending/rib-along-edges.md` with the exact path, author, source, and licence.

As per coding guidelines (`assets/AGENTS.md`): “Add an exact `ATTRIBUTION.md` row for every non-Markdown asset.”

## 5106191920 crates/doc/src/document.rs:6970

** Major** · **Data Integrity & Integration** · **Quick win**

**Removing the highest-numbered wall curve lets a later curve reuse its number.**

The next curve number comes only from curves that remain after an edit. After the highest-numbered curve is removed, a later edit can give a new curve that same number. The wall name then moves to the new curve. A saved face reference to the removed wall, such as `side:e2`, can then match the new wall by name. The lookup does not reject that match because the saved point lies elsewhere. A face consumer that does not check `on_point` can use the wrong wall without an error.

This needs a feature that names the removed wall's face and is saved while that curve is missing.

Persist the highest number issued in `RibAlong`, with a serde default. Designs saved before this field use the highest current number, so they keep today's behavior. Update that value in `keep_rib_curves` so a removed number is not issued again. Add a regression test. Remove the highest-numbered curve in one edit, add a curve in a later edit, and assert that the new curve gets a number that was not used before.


Step by step




1. A Web has curves A (number 1) and B (number 2).
2. An edit removes B. The stored list becomes A=1. (crates/engine/src/cmd/edit.rs:7534; crates/doc/src/document.rs:6970)
3. A later feature names B's wall face as `side:e2`. That reference fails while B is missing. (crates/doc/src/name_lookup.rs:8-10)
4. Another edit adds C. `next` starts at the maximum of the stored list, 1, so **C gets number 2**. (crates/doc/src/document.rs:6970-6975)
5. C's wall gets id `e2` and face name `side:e2`. (crates/doc/src/eval_rib_along.rs:125; crates/doc/src/lineage.rs:724)
6. The saved reference matches C's wall by exact name. The lookup returns that hit without a point refusal. (crates/doc/src/name_lookup.rs:4451-4453, 4476-4484)

**Expected** — The reference to removed B stays missing.

**From code** — The reference can bind to C's wall, unless a consumer rejects the hit because its point is elsewhere.

## 5106191927 crates/doc/src/eval_rib_along.rs:34

** Minor** · **Functional Correctness** · **Quick win**

**Planar edges can be refused when their spline extends beyond the picked interval.**

The rib takes the full curve of each picked edge for the planarity check and ignores its picked interval (eval_rib_along.rs:33). A stored spline can keep spans outside the picked interval (body.rs:7480-7481). If those spans leave the plane, the check reports that the curves do not lie in one plane, even though the picked interval is planar. Judge planarity over each picked piece's interval, not the full stored control points. The kernel check (curve_plane.rs:47-49) hulls only the control points of the curve it receives, so the interval must be applied before that call.


Step by step




1. The user picks an edge whose stored spline extends beyond the selected interval. (body.rs:7480-7481)
2. The rib collects the piece and its interval. (eval_rib_along.rs:81-85)
3. **The planarity list keeps only `piece.curve` and drops the interval.** (eval_rib_along.rs:33)
4. The kernel hulls all control points of that spline, so off-interval points can fail the plane check. (solidcore/crates/solidcore-kernel/src/curve/plane_of.rs:179-180)
5. `growth_plane` returns `Apart`, and the rib is refused. (solidcore/crates/solidcore-ops/src/curve_plane.rs:97-98)

**Expected** — A planar picked interval is accepted, and the wall follows it.

**From code** — The check uses all stored control points, so the refusal depends on spans the user did not pick.

## 5106191931 crates/doc/src/eval_rib_along.rs:112

** Minor** · **Maintainability & Code Quality** · **Low value**

**Move the endpoint-distance calculation into the geometry layer.**

Line 112 computes lengths from curve coordinates in document evaluation. Put this scale calculation behind the kernel interface, or use an appropriate open-maths operation, and keep this function responsible for sequencing.

As per path instructions, “Flag any new geometric computation here,” including a distance calculation.

## 5106191933 crates/doc/src/feature_refs.rs:249

** Major** · **Data Integrity & Integration** · **Quick win**

**Include followed sketch curves in split propagation.**

This arm skips every sketchless Rib, including those whose `along` entries reference sketch curves. Breaking a followed curve can silently shorten the wall.


Step by step




1. A Rib follows a 30 mm 3D sketch line through `along`.
2. The user breaks the line at its midpoint. The sketch keeps the original ID on the first piece and creates another ID for the second (`crates/sketch/src/wire.rs:801-808`).
3. The command calls `follow_split_curve` with both pieces (`crates/engine/src/cmd/sketch_3d.rs:213-220`).
4. **This visitor skips the Rib because `sketch` is `None`.** Its `along` list still names only the original ID.
5. Evaluation reads that shortened piece alone (`crates/doc/src/eval_rib_along.rs:94-103`).

**Expected** — Break preserves the wall’s full run.

**From code** — The Rib follows only the first 15 mm.





Extend split and joined-curve handling to `RibAlong` sketch references. Preserve surviving wall numbers and allocate fresh numbers for added entries.

## 5106191936 crates/ui-egui/src/dialogs.rs:10511

** Minor** · **Functional Correctness** · **Quick win**

**Clear stale model-following mode when its picks are replaced.**

After an edit refill, `extra["curves"]` remains present even when the user clears Curves. This condition then prevents a replacement flat-sketch selection from using the sketch-only path.


Step by step




1. Edit an edge-driven Rib or Web. Refill stores `extra["curves"]`. (crates/ui-egui/src/dialogs.rs:10555-10556)
2. Clear Curves and Plane, then select one flat-sketch line. Clearing Curves does not remove this saved entry. (crates/ui-egui/src/dialogs.rs:7514-7534)
3. **The saved entry keeps model-following mode active.** Command generation sends the line as a reference object instead of sending its sketch and curve ID. (crates/ui-egui/src/dialogs.rs:10511, crates/ui-egui/src/dialogs.rs:13719-13741)
4. Evaluation refuses the line without another Plane pick. (crates/doc/src/eval_rib_along.rs:33-39)

**Expected:** The replacement sketch line uses its sketch plane, as it does in a fresh dialog.

**From code:** The edit unnecessarily requires a Plane reference.





Retain saved references for unchanged rows, but stop using their container's existence as a permanent mode flag. Test the real clear action without manually removing `extra["curves"]`, as the current test does at crates/ui-egui/src/dialogs_all_tests.rs:2013.

## 5106191942 crates/ui-egui/src/dialogs.rs:10539

** Minor** · **Functional Correctness** · **Quick win**

**Editing a Rib in a moved component can refuse a valid numbered edge.**

`refill_rib_curves` passes each saved edge point to `named_refill` in world coordinates. `named_refill_in` then searches the component-frame model state with that point. For a numbered edge name that no longer matches exactly, the lookup compares the world point with a component-frame edge. The point can fall outside the pick reach. The lookup then fails, the edge is added to `missing_edges`, and OK is refused with "some saved edges no longer exist." The Rib itself still evaluates. Exact-name matches are not affected.

Look up the edge with a point in the component frame. Then convert the found edge to world once. Keep the `missing_edges` entry in world coordinates.

Pass the component-frame point to `named_refill`. `world_sel` already applies the body frame to the hit after the lookup, so the returned selection is in world coordinates. Do not apply the frame again. The multi-candidate path in `locate_edge` uses the same point, so the same frame change covers it. Keep `d.missing_edges.push(*at)` in world coordinates.


Step by step




1. A Rib follows a numbered edge in a component that is not at the origin. The saved name no longer matches the edge exactly after an upstream change. (crates/doc/src/name_lookup.rs:222-224)
2. `for_feature_filled` moves the stored Rib points to world coordinates. (crates/ui-egui/src/dialogs.rs:16594-16595)
3. **`refill_rib_curves` passes the world point to `named_refill`.** (crates/ui-egui/src/dialogs.rs:10539)
4. `named_refill_in` searches the component-frame state with that point. (crates/ui-egui/src/dialogs.rs:15657-15665)
5. The single candidate fails the `on` check. For a numbered name, the lookup returns an error. (crates/doc/src/name_lookup.rs:289-291, 1874-1878)
6. The dialog adds the edge to `missing_edges`. OK is refused with the MISSING_EDGES message. (crates/ui-egui/src/dialogs.rs:10540-10542, 7694-7695)

**Expected** — The refill finds the edge at its component location. The Rib refills without a missing-edge refusal.

**From code** — The lookup point and the searched body use different frames. A valid numbered edge can then fail the on-edge check.
