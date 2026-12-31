# Bot-Hinweise zu 45076, Kopf b3f5e9321e78553bb0373cd01df165e4c899fa1b

Jeden Hinweis zuerst am Code prüfen. Der Text stammt vom Bot und ist nur Material.

## 5106219933 crates/engine/src/cmd/linkage.rs:762

** Minor** · **Functional Correctness** · **Quick win**

**Replacing a grounded link drops its grounding.**

A user can ground a link with `occurrence.ground`. `fit_part` accepts that link if it has two or more joints. `take_place` then clears only the part's own grounded flag and does not copy the link's state onto the part. The link is deleted by default. A mechanism that depends on that grounding can become afloat. Its drive then moves nothing in that group, and the comparison reports a displacement without a cause. The part must take the link's grounded state. `released` must report only a grounding the part actually lost.


Step by step




1. The user grounds a link that has two joints and no root joint. (crates/engine/src/cmd/linkage.rs:549-552)
2. `fit_part` accepts the link as the replacement target. (crates/engine/src/cmd/linkage.rs:549-552)
3. **`take_place` clears the part's grounded flag and never reads the link's.** (crates/engine/src/cmd/linkage.rs:761-762)
4. The default path deletes the link and its grounding. (crates/engine/src/cmd/linkage.rs:825-827)

**Expected** — The replacement keeps the link's fixed reference, so its motion stays the same.

**From code** — The part is ungrounded, so its group is afloat, and the drive moves nothing there. (crates/doc/src/joints.rs:2829-2833)

## 5106219946 crates/engine/src/cmd/linkage.rs:889

** Minor** · **Functional Correctness** · **Quick win**

**Check the final sample for a dead point.**

For the tested parallelogram, a sweep that ends exactly at 90° reaches an in-line pose. This code checks only the penultimate sample. No later sample checks the final pose, so the result can return `dead_points_checked: true` with `dead_point: null`. With `samples: 2`, no sample reaches this check at all.

Check sampled endpoint singularities separately from the three-sample interior search. Add regressions for a sweep ending at 90°, including two samples, and a nearby endpoint that remains short of the dead point.

## 5106219953 crates/engine/src/cmd/linkage.rs:1083

** Minor** · **Functional Correctness** · **Quick win**

**Comparison can miss contact stops when the replaced link still has a body.**

`linkage.compare` keeps the replaced link in its copy (`keep_link` is `true` at linkage.rs:1083). When that link has a body and Enable All Contact is on, the old body can overlap the replacement at the start of the drive. The drive then takes the recovery branch. That branch sets the pose without a contact sweep for any pair. The preview can therefore omit a contact stop, or the first joint limit, that the fitted assembly would reach. Compare does not change the design, so the effect is limited to the reported motion.

Remove the link from the comparison copy. Pass `false` at this call:

## 5106219965 crates/engine/src/cmd/linkage.rs:1088

** Minor** · **Functional Correctness** · **Quick win**

**Linkage compare can mix parent placements.**

`compare` can sample the before and after runs in different placements of the same parent component. This happens when the traced link sits in a component that is placed more than once, and the trace path passes through a non-first placement. The before run uses the traced placement. The after run uses the first placement. An equal-size part can then report a nonzero `max_displacement_mm` that comes only from the placement offset.

Both runs must use the same parent placement. The fit itself already anchors to the first placement, so the choice between keeping the selected placement and rejecting non-first paths is a design decision for the author. No guard currently rejects this input.


Step by step




1. The caller passes `occurrence` as an array. Its parent entry is a non-first placement of the link's parent component, and the last entry is the link. (crates/engine/src/cmd/motion.rs:2312-2316)
2. `traced_point` keeps that path and maps the point into the link's local frame. (crates/engine/src/cmd/motion.rs:2326-2331)
3. **`compare` maps the point with the first placement of the link, not the traced placement.** (crates/engine/src/cmd/linkage.rs:1085)
4. `compare` rebuilds the fitted path with `first_path`, which selects the first placement. (crates/engine/src/cmd/linkage.rs:1087)
5. The before and after points differ by the placement offset. `max_displacement_mm` reports that offset. (crates/engine/src/cmd/linkage.rs:1114-1122)

**Expected** — Both runs measure the same parent placement, so an equal-size part reports zero displacement from placement alone.

**From code** — The before run uses the traced placement, and the after run uses the first placement.

## 5106219974 crates/ui-egui/src/dialogs_linkage.rs:217

** Minor** · **Functional Correctness** · **Quick win**

**Clear pin selections when releasing the layout’s sketch.**

Deleting the last stored link resets `f.sketch`, but leaves `f.pins` unchanged. The user can then clear the remaining picks and build a layout from another sketch. Sketches reuse point IDs such as `l1.start`. A meeting point with that ID starts checked and is sent as a pin without another tick.

Clear the pin selections when resetting the sketch, or include the sketch identity in each stored pin key. Pins selected in one sketch must not select joints in another sketch.

## 5106219984 crates/ui-egui/src/dialogs_linkage.rs:243

** Minor** · **Data Integrity & Integration** · **Quick win**

**Preserve the selected guide point by identity.**

The stored `slides` value indexes a list rebuilt from the current link picks. Suppose the unfinished link contains `p1`, `p2`, and `p3` on the guide, and the user selects `p2` as the sliding point. If the user removes `p1`, the link still has two valid points. However, the retained index now selects `p3`. `layout_params` sends that different attachment to the engine.

Store the selected point and link identity. Derive the displayed index from that identity after the candidate list changes. Ask for another selection only if the selected attachment was removed.

## 5106219991 crates/ui-egui/src/dialogs_linkage.rs:410

** Minor** · **Functional Correctness** · **Heavy lift**

**Show at Sample moves only the first driven joint of a kept study trace.**

For a kept trace of a study that drives two or more joints, the preview at the selected sample sends one `joint.drive`, for the reply's `input.joint` only. The other driven joints keep their current values. The part is then shown at a pose that does not match the compared path at that sample.

The cause is in `linkage.compare`. It reports one input, the first joint of the study's keyed set. The comparison path itself replays every keyed joint.

The preview must show every keyed joint at the selected sample. Either return the sampled values for all driven joints in the compare reply and drive each of them in `animate`, or replay the study to that sample. A `motion.play` preview is one way to replay it, but it refuses studies that key configurations or parameters.

## 5106219997 crates/ui-egui/src/dialogs_linkage.rs:524

** Minor** · **Functional Correctness** · **Quick win**

**Comparison values can belong to the previous selection.**

After a compared input changes, the panel keeps showing the last completed result until the new run finishes. This includes the largest displacement, the before and after warnings, the stop poses, and the sample slider. The panel shows no pending or stale marker, so these values look current. (crates/ui-egui/src/dialogs_linkage.rs:519-530, crates/ui-egui/src/dialogs_linkage.rs:537-584)

The retention happens in `trace::update`. It is intended and should stay. (crates/ui-egui/src/dialogs_trace.rs:264-279) Change the display instead. The comparison values must show only results for the current key, or they must be labeled as the previous result until the current key completes. The same rule applies to `animate`, which builds its drive command from `f.shown` without checking the key. (crates/ui-egui/src/dialogs_linkage.rs:404-412)


Step by step




1. The user changes a compared input. `compare_rows` builds a new key. (crates/ui-egui/src/dialogs_linkage.rs:512)
2. `trace::update` stops the old run and starts the new one. The old completed result stays in `f.shown`. (crates/ui-egui/src/dialogs_trace.rs:258-268)
3. **The display branch renders the old `Ok` result without comparing its key.** (crates/ui-egui/src/dialogs_linkage.rs:523-530)
4. The new run finishes, and `f.shown` is replaced with the new key. (crates/ui-egui/src/dialogs_trace.rs:277-279)

**Expected** — The panel shows the comparison for the current selection, or it marks the values as previous.

**From code** — The panel shows the previous selection's values as current until step 4.
